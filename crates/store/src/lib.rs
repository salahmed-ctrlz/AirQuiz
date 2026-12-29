//! SQLite storage for AirQuiz. All SQL lives in this crate.
//!
//! Writes go to one writer thread that commits whatever is queued in a single
//! transaction, so a burst of answers costs one fsync. A write is only reported
//! as done after that commit. Reads use a small pool of separate connections.

mod backup;
mod db;
mod error;
mod media;
mod participants;
mod quizzes;
mod records;
mod responses;
mod schema;
mod sessions;
mod store;
mod users;
mod writer;

pub use backup::RestoreError;
pub use db::Db;
pub use error::{Error, Result};
pub use media::{MediaFiles, is_media_id};
pub use records::*;
pub use store::Store;
pub use writer::Pending;
