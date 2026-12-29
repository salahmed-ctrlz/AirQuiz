use rusqlite::Connection;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::Result;

/// A handle to the database inside one `read` or `write` job. Its methods are
/// the only queries there are.
pub struct Db<'c> {
    pub(crate) conn: &'c Connection,
}

impl<'c> Db<'c> {
    pub(crate) fn new(conn: &'c Connection) -> Self {
        Self { conn }
    }

    /// For statements that must touch at least one row.
    pub(crate) fn expect_change(changed: usize) -> Result<()> {
        if changed == 0 { Err(crate::Error::NotFound) } else { Ok(()) }
    }
}

pub(crate) fn to_json<T: Serialize>(value: &T) -> Result<String> {
    Ok(serde_json::to_string(value)?)
}

pub(crate) fn from_json<T: DeserializeOwned>(text: &str) -> Result<T> {
    Ok(serde_json::from_str(text)?)
}

/// Reads a text column holding one of the unit enums of the protocol.
pub(crate) fn from_word<T: DeserializeOwned>(word: &str) -> Result<T> {
    Ok(serde_json::from_value(serde_json::Value::String(word.to_owned()))?)
}

pub(crate) fn to_word<T: Serialize>(value: &T) -> Result<String> {
    match serde_json::to_value(value)? {
        serde_json::Value::String(word) => Ok(word),
        other => Ok(other.to_string()),
    }
}
