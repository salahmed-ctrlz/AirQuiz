//! Zip reading with limits, so a small upload cannot expand into gigabytes.
//! Nothing is ever written to disk: entry names are only looked up.

use std::io::{self, Cursor, Read, Write};

use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use super::FormatError;

const MAX_ENTRIES: usize = 3_000;
const MAX_EXPANDED_BYTES: u64 = 100 * 1024 * 1024;

pub(super) type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

fn malformed(error: impl std::fmt::Display) -> FormatError {
    FormatError::Malformed(error.to_string())
}

pub(super) fn open(bytes: &[u8]) -> Result<Archive<'_>, FormatError> {
    let archive = ZipArchive::new(Cursor::new(bytes)).map_err(malformed)?;
    if archive.len() > MAX_ENTRIES {
        return Err(FormatError::TooLarge);
    }
    Ok(archive)
}

/// Reads one entry, or `None` when it is absent. The limit applies to what comes
/// out of the decompressor, not to the size the file claims.
pub(super) fn read(archive: &mut Archive, name: &str, limit: u64) -> Result<Option<Vec<u8>>, FormatError> {
    let entry = match archive.by_name(name) {
        Ok(entry) => entry,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(malformed(error)),
    };
    let mut out = Vec::new();
    entry.take(limit + 1).read_to_end(&mut out).map_err(malformed)?;
    if out.len() as u64 > limit {
        return Err(FormatError::TooLarge);
    }
    Ok(Some(out))
}

/// Decompresses every entry once, for readers that do not take limits.
pub(super) fn check_expanded_size(bytes: &[u8]) -> Result<(), FormatError> {
    let mut archive = open(bytes)?;
    let mut total = 0;
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(malformed)?;
        let budget = MAX_EXPANDED_BYTES - total;
        total += io::copy(&mut entry.take(budget + 1), &mut io::sink()).map_err(malformed)?;
        if total > MAX_EXPANDED_BYTES {
            return Err(FormatError::TooLarge);
        }
    }
    Ok(())
}

pub(super) fn write(entries: &[(String, Vec<u8>)]) -> Result<Vec<u8>, FormatError> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        writer.start_file(name.as_str(), SimpleFileOptions::default()).map_err(malformed)?;
        writer.write_all(bytes).map_err(malformed)?;
    }
    Ok(writer.finish().map_err(malformed)?.into_inner())
}
