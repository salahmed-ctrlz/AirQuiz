use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};

use crate::writer::Writer;
use crate::{Db, Error, MediaFiles, Pending, Result, schema};

const READERS: usize = 4;
const BUSY_TIMEOUT: Duration = Duration::from_secs(10);
/// v1 kept its data in `airquiz.db`. A different name means v2 can never open or
/// change it, even when both share a folder.
pub(crate) const DATABASE_FILE: &str = "airquiz-v2.db";

#[derive(Clone)]
pub struct Store {
    inner: Arc<Inner>,
}

struct Inner {
    data_dir: PathBuf,
    writer: Writer,
    readers: Vec<Mutex<Connection>>,
    next_reader: AtomicUsize,
    media: MediaFiles,
}

impl Store {
    /// Opens or creates the database and brings it to the current schema.
    /// Blocking.
    pub fn open(data_dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(data_dir)?;
        let path = data_dir.join(DATABASE_FILE);
        let mut connection = Connection::open(&path)?;
        configure(&connection)?;
        connection.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get::<_, String>(0))?;
        // FULL, not NORMAL: an acknowledged answer must survive a power cut.
        connection.pragma_update(None, "synchronous", "FULL")?;
        schema::migrate(&mut connection)?;

        let readers = (0..READERS)
            .map(|_| {
                let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
                let reader = Connection::open_with_flags(&path, flags)?;
                configure(&reader)?;
                Ok(Mutex::new(reader))
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(Self {
            inner: Arc::new(Inner {
                data_dir: data_dir.to_owned(),
                writer: Writer::start(connection)?,
                readers,
                next_reader: AtomicUsize::new(0),
                media: MediaFiles::open(data_dir)?,
            }),
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.inner.data_dir
    }

    pub fn media(&self) -> &MediaFiles {
        &self.inner.media
    }

    /// Queues a write without waiting. Writes are applied in submission order.
    pub fn submit<T, F>(&self, job: F) -> Pending<T>
    where
        T: Send + 'static,
        F: FnOnce(&Db) -> Result<T> + Send + 'static,
    {
        self.inner.writer.submit(job)
    }

    /// Returns once the write is durably committed.
    pub async fn write<T, F>(&self, job: F) -> Result<T>
    where
        T: Send + 'static,
        F: FnOnce(&Db) -> Result<T> + Send + 'static,
    {
        self.submit(job).await
    }

    /// Runs a query off the async threads.
    pub async fn read<T, F>(&self, job: F) -> Result<T>
    where
        T: Send + 'static,
        F: FnOnce(&Db) -> Result<T> + Send + 'static,
    {
        let store = self.clone();
        tokio::task::spawn_blocking(move || store.read_blocking(job)).await.map_err(|_| Error::Closed)?
    }

    pub fn read_blocking<T>(&self, job: impl FnOnce(&Db) -> Result<T>) -> Result<T> {
        let connection = self.reader();
        job(&Db::new(&connection))
    }

    fn reader(&self) -> MutexGuard<'_, Connection> {
        let readers = &self.inner.readers;
        for reader in readers {
            if let Ok(connection) = reader.try_lock() {
                return connection;
            }
        }
        let index = self.inner.next_reader.fetch_add(1, Ordering::Relaxed) % readers.len();
        // A read-only connection stays usable after a panic in another reader.
        readers[index].lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub(crate) fn configure(connection: &Connection) -> Result<()> {
    connection.busy_timeout(BUSY_TIMEOUT)?;
    connection.pragma_update(None, "foreign_keys", true)?;
    Ok(())
}
