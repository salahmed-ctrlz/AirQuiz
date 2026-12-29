#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("not found")]
    NotFound,
    /// A unique value is already taken, or the row changed since it was read.
    #[error("conflict")]
    Conflict,
    #[error("the database was made by a newer version of AirQuiz")]
    TooNew,
    #[error("the change could not be saved: {0}")]
    Commit(String),
    #[error("database error: {0}")]
    Database(rusqlite::Error),
    #[error("stored data could not be read: {0}")]
    Corrupt(#[from] serde_json::Error),
    #[error("file error: {0}")]
    Io(#[from] std::io::Error),
    #[error("the storage thread has stopped")]
    Closed,
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        match error {
            rusqlite::Error::QueryReturnedNoRows => Self::NotFound,
            rusqlite::Error::SqliteFailure(failure, _)
                if matches!(
                    failure.extended_code.get(),
                    rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE | rusqlite::ffi::SQLITE_CONSTRAINT_PRIMARYKEY
                ) =>
            {
                Self::Conflict
            }
            other => Self::Database(other),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
