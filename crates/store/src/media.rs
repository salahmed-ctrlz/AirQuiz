use std::collections::HashSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

use crate::{Result, Store};

const EXTENSIONS: [&str; 4] = ["png", "jpg", "webp", "gif"];
/// Young files may belong to a quiz that is being edited and not yet saved.
const KEEP_UNUSED_FOR: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Images on disk, named by the SHA-256 of their content.
pub struct MediaFiles {
    folder: PathBuf,
    next_temporary: AtomicU64,
}

/// True for `<64 hex digits>.<image extension>`, which is also what makes an id
/// safe to use as a file name.
pub fn is_media_id(id: &str) -> bool {
    id.split_once('.').is_some_and(|(hash, extension)| {
        hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            && EXTENSIONS.contains(&extension)
    })
}

pub(crate) fn media_id(content: &[u8], extension: &str) -> String {
    let hash: String = Sha256::digest(content).iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{hash}.{extension}")
}

impl MediaFiles {
    pub(crate) fn open(data_dir: &Path) -> Result<Self> {
        let folder = data_dir.join("media");
        fs::create_dir_all(&folder)?;
        Ok(Self { folder, next_temporary: AtomicU64::new(0) })
    }

    pub fn path(&self, id: &str) -> Option<PathBuf> {
        is_media_id(id).then(|| self.folder.join(id))
    }

    pub fn read(&self, id: &str) -> Option<Vec<u8>> {
        fs::read(self.path(id)?).ok()
    }

    pub fn exists(&self, id: &str) -> bool {
        self.path(id).is_some_and(|path| path.is_file())
    }

    /// Stores the bytes and returns their id. Blocking.
    pub fn save(&self, content: &[u8], extension: &str) -> Result<String> {
        let id = media_id(content, extension);
        let path = self.path(&id).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
        if path.is_file() {
            // Counts as fresh again for the unused-file clean-up.
            let file = fs::File::options().write(true).open(&path)?;
            file.set_modified(SystemTime::now())?;
            return Ok(id);
        }
        // Write aside and rename, so a crash never leaves half an image.
        let number = self.next_temporary.fetch_add(1, Ordering::Relaxed);
        let temporary = self.folder.join(format!(".{}-{number}.tmp", std::process::id()));
        let written = (|| {
            let mut file = fs::File::create(&temporary)?;
            file.write_all(content)?;
            file.sync_all()?;
            fs::rename(&temporary, &path)
        })();
        if written.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        written?;
        Ok(id)
    }

    pub(crate) fn ids(&self) -> Result<Vec<String>> {
        let mut ids = Vec::new();
        for entry in fs::read_dir(&self.folder)? {
            if let Some(name) = entry?.file_name().to_str().filter(|name| is_media_id(name)) {
                ids.push(name.to_owned());
            }
        }
        Ok(ids)
    }

    /// Deletes files nothing refers to and leftovers of interrupted writes.
    fn remove_unused(&self, used: &HashSet<String>, now: SystemTime) -> Result<usize> {
        let mut removed = 0;
        for entry in fs::read_dir(&self.folder)? {
            let entry = entry?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let leftover = name.ends_with(".tmp");
            if !leftover && (!is_media_id(name) || used.contains(name)) {
                continue;
            }
            let age = now.duration_since(entry.metadata()?.modified()?).unwrap_or_default();
            if age > KEEP_UNUSED_FOR {
                fs::remove_file(entry.path())?;
                removed += 1;
            }
        }
        Ok(removed)
    }
}

impl Store {
    /// Removes images that no quiz or session uses and that are over a week old.
    /// Meant for start-up. Blocking.
    pub fn remove_unused_media(&self, now: SystemTime) -> Result<usize> {
        let used = self.read_blocking(|db| db.referenced_media())?;
        self.media().remove_unused(&used, now)
    }
}

impl crate::Db<'_> {
    /// Every media id mentioned by a quiz or by a session's frozen copy.
    fn referenced_media(&self) -> Result<HashSet<String>> {
        let mut used = HashSet::new();
        for sql in ["SELECT body FROM quizzes", "SELECT quiz FROM sessions"] {
            let mut statement = self.conn.prepare(sql)?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                let document: serde_json::Value = crate::db::from_json(&row.get::<_, String>(0)?)?;
                collect_media(&document, &mut used);
            }
        }
        Ok(used)
    }
}

fn collect_media(value: &serde_json::Value, found: &mut HashSet<String>) {
    use serde_json::Value;
    match value {
        Value::String(text) if is_media_id(text) => {
            found.insert(text.clone());
        }
        Value::Array(items) => items.iter().for_each(|item| collect_media(item, found)),
        Value::Object(map) => map.values().for_each(|item| collect_media(item, found)),
        _ => {}
    }
}
