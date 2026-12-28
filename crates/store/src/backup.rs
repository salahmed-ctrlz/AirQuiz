//! Backup and restore. A backup is a zip with a consistent copy of the database
//! and the images. Restoring checks everything first and then copies the data
//! into the live database in one transaction, so a bad file changes nothing.

use std::fs::{self, File};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::media::media_id;
use crate::store::{DATABASE_FILE, configure};
use crate::{Error, Result, Store, is_media_id, schema};

const MAX_DATABASE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;
const MAX_FILES: usize = 100_000;

#[derive(Debug, thiserror::Error)]
pub enum RestoreError {
    #[error("this is not an AirQuiz backup")]
    NotABackup,
    #[error("this backup was made by a newer version of AirQuiz")]
    TooNew,
    #[error(transparent)]
    Failed(#[from] Error),
}

impl From<io::Error> for RestoreError {
    fn from(error: io::Error) -> Self {
        Self::Failed(error.into())
    }
}

/// A scratch folder that is deleted when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(data_dir: &Path, name: &str) -> Result<Self> {
        let path = data_dir.join(format!(".{name}-{}", std::process::id()));
        if path.exists() {
            fs::remove_dir_all(&path)?;
        }
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            tracing::warn!(%error, "could not remove a temporary folder");
        }
    }
}

impl Store {
    /// Writes a backup zip to `target`. Blocking. Only one backup or restore may
    /// run at a time.
    pub fn backup(&self, target: &Path) -> Result<()> {
        let scratch = Scratch::new(self.data_dir(), "backup")?;
        let snapshot = scratch.0.join(DATABASE_FILE);
        self.read_blocking(|db| {
            let mut copy = Connection::open(&snapshot)?;
            let backup = rusqlite::backup::Backup::new(db.conn, &mut copy)?;
            // All pages at once: a busy writer would otherwise restart the copy forever.
            backup.run_to_completion(i32::MAX, Duration::from_millis(50), None)?;
            Ok(())
        })?;

        let mut zip = ZipWriter::new(File::create(target)?);
        let deflated = SimpleFileOptions::default().large_file(true);
        zip.start_file(DATABASE_FILE, deflated).map_err(io::Error::other)?;
        io::copy(&mut File::open(&snapshot)?, &mut zip)?;
        // Images are already compressed.
        let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        for id in self.media().ids()? {
            let Some(content) = self.media().read(&id) else { continue };
            zip.start_file(format!("media/{id}"), stored).map_err(io::Error::other)?;
            zip.write_all(&content)?;
        }
        zip.finish().map_err(io::Error::other)?.sync_all()?;
        Ok(())
    }

    /// Replaces all data with the content of a backup zip. Blocking.
    pub fn restore(&self, source: &Path) -> std::result::Result<(), RestoreError> {
        let scratch = Scratch::new(self.data_dir(), "restore")?;
        let mut zip = ZipArchive::new(File::open(source)?).map_err(|_| RestoreError::NotABackup)?;
        if zip.len() > MAX_FILES {
            return Err(RestoreError::NotABackup);
        }
        let database = scratch.0.join(DATABASE_FILE);
        extract_database(&mut zip, &database)?;
        check_database(&database)?;

        // Images are named by content, so adding them early cannot damage anything.
        for index in 0..zip.len() {
            let mut entry = zip.by_index(index).map_err(|_| RestoreError::NotABackup)?;
            let name = entry.name().map_err(|_| RestoreError::NotABackup)?;
            let Some(id) = name.strip_prefix("media/").map(str::to_owned) else { continue };
            if !is_media_id(&id) {
                return Err(RestoreError::NotABackup);
            }
            let content = read_limited(&mut entry, MAX_IMAGE_BYTES)?;
            let extension = id.split_once('.').map(|(_, extension)| extension).unwrap_or_default();
            if media_id(&content, extension) != id {
                return Err(RestoreError::NotABackup);
            }
            self.media().save(&content, extension)?;
        }
        self.copy_into_live(&database)?;
        Ok(())
    }

    /// SQLite's backup API replaces the live database atomically; readers see
    /// either the old data or the new.
    fn copy_into_live(&self, database: &Path) -> Result<()> {
        let source = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut live = Connection::open(self.data_dir().join(DATABASE_FILE))?;
        configure(&live)?;
        live.pragma_update(None, "synchronous", "FULL")?;
        {
            let backup = rusqlite::backup::Backup::new(&source, &mut live)?;
            backup.run_to_completion(i32::MAX, Duration::from_millis(50), None)?;
        }
        schema::migrate(&mut live)
    }
}

fn extract_database<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    target: &Path,
) -> std::result::Result<(), RestoreError> {
    let entry = zip.by_name(DATABASE_FILE).map_err(|_| RestoreError::NotABackup)?;
    let copied = io::copy(&mut entry.take(MAX_DATABASE_BYTES + 1), &mut File::create(target)?)?;
    if copied > MAX_DATABASE_BYTES {
        return Err(RestoreError::NotABackup);
    }
    Ok(())
}

fn read_limited(source: &mut impl Read, limit: u64) -> std::result::Result<Vec<u8>, RestoreError> {
    let mut content = Vec::new();
    source.take(limit + 1).read_to_end(&mut content)?;
    if content.len() as u64 > limit {
        return Err(RestoreError::NotABackup);
    }
    Ok(content)
}

fn check_database(path: &Path) -> std::result::Result<(), RestoreError> {
    let check = || -> Result<i64> {
        let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let verdict: String = connection.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
        let tables: u32 = connection.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table'
             AND name IN ('users', 'quizzes', 'sessions', 'participants', 'responses')",
            [],
            |row| row.get(0),
        )?;
        // A backup made by AirQuiz holds no triggers or views; refuse smuggled ones.
        let extras: u32 = connection.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type IN ('trigger', 'view')",
            [],
            |row| row.get(0),
        )?;
        if verdict != "ok" || tables != 5 || extras != 0 {
            return Err(Error::NotFound);
        }
        schema::version(&connection)
    };
    match check() {
        Ok(version) if version > schema::VERSION => Err(RestoreError::TooNew),
        Ok(version) if version >= 1 => Ok(()),
        _ => Err(RestoreError::NotABackup),
    }
}
