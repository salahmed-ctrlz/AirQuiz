use std::future::Future;
use std::pin::Pin;
use std::sync::mpsc;
use std::task::{Context, Poll};
use std::thread;

use rusqlite::{Connection, TransactionBehavior};
use tokio::sync::oneshot;

use crate::{Db, Error, Result};

/// Upper bound on jobs sharing one commit, so no caller waits behind an
/// endless queue.
const MAX_BATCH: usize = 512;

/// Runs after the batch has committed (or failed) and reports the outcome.
type Finish = Box<dyn FnOnce(Option<&rusqlite::Error>) + Send>;
type Job = Box<dyn FnOnce(&Connection) -> Finish + Send>;

/// A write that is queued but maybe not yet on disk. Dropping it does not cancel
/// the write.
pub struct Pending<T>(oneshot::Receiver<Result<T>>);

impl<T> Pending<T> {
    /// For callers outside an async runtime.
    pub fn wait(self) -> Result<T> {
        self.0.blocking_recv().unwrap_or(Err(Error::Closed))
    }
}

impl<T> Future for Pending<T> {
    type Output = Result<T>;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.0).poll(context).map(|sent| sent.unwrap_or(Err(Error::Closed)))
    }
}

pub(crate) struct Writer {
    jobs: Option<mpsc::Sender<Job>>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Writer {
    pub fn start(connection: Connection) -> Result<Self> {
        let (jobs, queue) = mpsc::channel::<Job>();
        let thread =
            thread::Builder::new().name("airquiz-writer".into()).spawn(move || run(connection, queue))?;
        Ok(Self { jobs: Some(jobs), thread: Some(thread) })
    }

    /// Queues a job. Jobs run in the order they were submitted.
    pub fn submit<T, F>(&self, job: F) -> Pending<T>
    where
        T: Send + 'static,
        F: FnOnce(&Db) -> Result<T> + Send + 'static,
    {
        let (reply, pending) = oneshot::channel();
        let boxed: Job = Box::new(move |connection| {
            let outcome = in_savepoint(connection, job);
            Box::new(move |commit_error| {
                let outcome = match commit_error {
                    Some(error) => Err(Error::Commit(error.to_string())),
                    None => outcome,
                };
                // The caller may have gone away; the write still counts.
                let _ = reply.send(outcome);
            })
        });
        if let Some(jobs) = &self.jobs {
            // A failed send drops `reply`, which the caller sees as `Closed`.
            let _ = jobs.send(boxed);
        }
        Pending(pending)
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.jobs.take();
        if let Some(thread) = self.thread.take() {
            if thread.join().is_err() {
                tracing::error!("the storage thread panicked");
            }
        }
    }
}

/// A failing job must not take the rest of the batch with it.
fn in_savepoint<T>(connection: &Connection, job: impl FnOnce(&Db) -> Result<T>) -> Result<T> {
    connection.execute_batch("SAVEPOINT job")?;
    let outcome = job(&Db::new(connection));
    let end = if outcome.is_ok() { "RELEASE job" } else { "ROLLBACK TO job; RELEASE job" };
    connection.execute_batch(end)?;
    outcome
}

fn run(mut connection: Connection, queue: mpsc::Receiver<Job>) {
    while let Ok(first) = queue.recv() {
        let mut batch = vec![first];
        while batch.len() < MAX_BATCH {
            match queue.try_recv() {
                Ok(job) => batch.push(job),
                Err(_) => break,
            }
        }
        commit(&mut connection, batch);
    }
}

fn commit(connection: &mut Connection, batch: Vec<Job>) {
    let transaction = match connection.transaction_with_behavior(TransactionBehavior::Immediate) {
        Ok(transaction) => transaction,
        Err(error) => {
            tracing::error!(%error, "could not start a transaction");
            // Dropping the jobs tells every caller the write did not happen.
            return;
        }
    };
    let finishers: Vec<Finish> = batch.into_iter().map(|job| job(&transaction)).collect();
    let failure = transaction.commit().err();
    if let Some(error) = &failure {
        tracing::error!(%error, "commit failed");
    }
    for finish in finishers {
        finish(failure.as_ref());
    }
}
