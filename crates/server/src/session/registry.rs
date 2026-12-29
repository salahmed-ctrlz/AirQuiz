use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use airquiz_core::SessionStatus;
use airquiz_store::{Pending, Store};
use tokio::sync::{mpsc, oneshot};

use super::room::{Loaded, Outcome, Room};
use crate::activity::Activity;
use crate::clock::Clock;
use crate::error::{Failure, Result};

/// Senders wait when a room falls this far behind.
const INBOX: usize = 1_024;
/// A finished session nobody looks at is unloaded after this long.
const IDLE: Duration = Duration::from_secs(10 * 60);

type Job = Box<dyn FnOnce(&mut Room) + Send>;

#[derive(Clone)]
pub(crate) struct Handle {
    jobs: mpsc::Sender<Job>,
    owner_id: Arc<str>,
}

impl Handle {
    pub fn owner_id(&self) -> &str {
        &self.owner_id
    }

    /// Runs `job` on the room without waiting for a result.
    pub async fn tell(&self, job: impl FnOnce(&mut Room) + Send + 'static) {
        // Only fails when the room was closed, and then there is nothing to do.
        let _ = self.jobs.send(Box::new(job)).await;
    }

    /// Runs `job` on the room and returns once its writes are on disk.
    pub async fn call<T: Send + 'static>(
        &self,
        job: impl FnOnce(&mut Room) -> T + Send + 'static,
    ) -> Result<T> {
        let (reply, answer) = oneshot::channel();
        self.tell(move |room| {
            let value = job(room);
            let _ = reply.send((value, std::mem::take(&mut room.outcome.writes)));
        })
        .await;
        let (value, writes) = answer.await.map_err(|_| Failure::not_found())?;
        if committed(writes).await {
            Ok(value)
        } else {
            self.tell(Room::reload).await;
            Err(Failure::internal("a session change could not be saved"))
        }
    }
}

async fn committed(writes: Vec<Pending<()>>) -> bool {
    let mut saved = true;
    for write in writes {
        if let Err(error) = write.await {
            tracing::error!(%error, "a session write failed");
            saved = false;
        }
    }
    saved
}

/// Sends the replies of one step once its writes are committed.
fn settle(outcome: Outcome, jobs: &mpsc::WeakSender<Job>) {
    if outcome.writes.is_empty() && outcome.replies.is_empty() {
        return;
    }
    let jobs = jobs.clone();
    tokio::spawn(async move {
        if committed(outcome.writes).await {
            for (socket, message) in outcome.replies {
                if let Some(socket) = socket.upgrade() {
                    let _ = socket.try_send(message);
                }
            }
        } else if let Some(jobs) = jobs.upgrade() {
            let _ = jobs.send(Box::new(Room::reload)).await;
        }
    });
}

pub(crate) struct Sessions {
    store: Store,
    clock: Clock,
    activity: Arc<Activity>,
    rooms: Mutex<HashMap<String, Handle>>,
    /// Stops two requests from loading the same session twice.
    loading: tokio::sync::Mutex<()>,
}

impl Sessions {
    pub fn new(store: Store, clock: Clock, activity: Arc<Activity>) -> Arc<Self> {
        Arc::new(Self { store, clock, activity, rooms: Mutex::default(), loading: Default::default() })
    }

    fn rooms(&self) -> MutexGuard<'_, HashMap<String, Handle>> {
        // The map is valid after any panic: entries are inserted and removed whole.
        self.rooms.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn loaded(&self, id: &str) -> Option<Handle> {
        self.rooms().get(id).cloned()
    }

    /// The room for a session, loading it if needed. `None` if there is no such
    /// session.
    pub async fn get(self: &Arc<Self>, id: &str) -> Result<Option<Handle>> {
        if let Some(handle) = self.loaded(id) {
            return Ok(Some(handle));
        }
        let _loading = self.loading.lock().await;
        if let Some(handle) = self.loaded(id) {
            return Ok(Some(handle));
        }
        let wanted = id.to_owned();
        let Some(loaded) = self.store.read(move |db| Loaded::read(db, &wanted)).await? else {
            return Ok(None);
        };
        let room = Room::new(self.store.clone(), self.clock.clone(), self.activity.clone(), loaded);
        let (jobs, inbox) = mpsc::channel(INBOX);
        let handle = Handle { jobs, owner_id: room.owner_id().into() };
        self.rooms().insert(id.to_owned(), handle.clone());
        let actor = Actor {
            id: id.to_owned(),
            registry: Arc::downgrade(self),
            myself: handle.jobs.downgrade(),
            clock: self.clock.clone(),
        };
        tokio::spawn(actor.run(room, inbox));
        Ok(Some(handle))
    }

    /// Starts the clocks of sessions that were running when the server stopped.
    pub async fn resume(self: &Arc<Self>) -> Result<()> {
        for id in self.store.read(|db| db.unfinished_session_ids()).await? {
            self.get(&id).await?;
        }
        Ok(())
    }

    pub async fn set_organisation(&self, owner_id: &str, organisation: String) {
        for handle in self.owned_by(owner_id) {
            let organisation = organisation.clone();
            handle.tell(move |room| room.set_organisation(organisation)).await;
        }
    }

    /// Closes the rooms of an account that is being deleted.
    pub async fn close_owned(&self, owner_id: &str) {
        for handle in self.owned_by(owner_id) {
            if let Err(error) = handle.call(Room::close).await {
                tracing::warn!(message = error.0.message, "a session did not close cleanly");
            }
        }
        self.rooms().retain(|_, handle| handle.owner_id() != owner_id);
    }

    fn owned_by(&self, owner_id: &str) -> Vec<Handle> {
        self.rooms().values().filter(|handle| handle.owner_id() == owner_id).cloned().collect()
    }

    /// Disconnects everyone without telling them anything, so that they come
    /// back when the server does.
    pub async fn suspend_all(&self) {
        let handles: Vec<Handle> = self.rooms().drain().map(|(_, handle)| handle).collect();
        for handle in handles {
            if handle.call(Room::suspend).await.is_err() {
                tracing::warn!("a session did not stop cleanly");
            }
        }
    }

    pub fn forget(&self, id: &str) {
        self.rooms().remove(id);
    }

    /// Closes every room, waiting until their sockets have been told.
    pub async fn close_all(&self) {
        let handles: Vec<Handle> = self.rooms().drain().map(|(_, handle)| handle).collect();
        for handle in handles {
            if let Err(error) = handle.call(Room::close).await {
                tracing::warn!(message = error.0.message, "a session did not close cleanly");
            }
        }
    }

    fn evict(&self, id: &str, inbox: &mpsc::Receiver<Job>) -> bool {
        let mut rooms = self.rooms();
        // Holding the lock means nobody can take a new handle meanwhile.
        let unused = rooms.get(id).is_some_and(|handle| handle.jobs.strong_count() == 1 && inbox.is_empty());
        if unused {
            rooms.remove(id);
        }
        unused
    }
}

struct Actor {
    id: String,
    registry: Weak<Sessions>,
    myself: mpsc::WeakSender<Job>,
    clock: Clock,
}

impl Actor {
    async fn run(self, mut room: Room, mut inbox: mpsc::Receiver<Job>) {
        let mut time_moved = self.clock.watch();
        loop {
            room.tick();
            settle(std::mem::take(&mut room.outcome), &self.myself);

            let until_due =
                room.next_wake().map(|at| Duration::from_millis((at - self.clock.now()).max(0) as u64));
            tokio::select! {
                job = inbox.recv() => match job {
                    Some(job) => job(&mut room),
                    None => break,
                },
                () = tokio::time::sleep(until_due.unwrap_or(IDLE)) => {
                    let active = matches!(
                        room.session().status,
                        SessionStatus::Running | SessionStatus::Paused
                    );
                    let registry = self.registry.upgrade();
                    if until_due.is_none() && !active
                        && registry.is_none_or(|registry| registry.evict(&self.id, &inbox))
                    {
                        break;
                    }
                }
                Ok(()) = time_moved.changed() => {}
            }
        }
    }
}
