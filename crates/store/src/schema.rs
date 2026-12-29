use rusqlite::Connection;

use crate::{Error, Result};

/// One entry per schema version; `user_version` counts how many have run.
/// Never edit a released entry: add another.
const MIGRATIONS: &[&str] = &[r#"
CREATE TABLE users (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL UNIQUE COLLATE NOCASE,
    display_name TEXT NOT NULL,
    role TEXT NOT NULL,
    disabled INTEGER NOT NULL,
    password_hash TEXT NOT NULL,
    created_at INTEGER NOT NULL
) STRICT;

CREATE TABLE logins (
    token_hash BLOB PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users ON DELETE CASCADE,
    expires_at INTEGER NOT NULL
) STRICT;

CREATE TABLE settings (
    owner_id TEXT PRIMARY KEY REFERENCES users ON DELETE CASCADE,
    body TEXT NOT NULL
) STRICT;

CREATE TABLE meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT;

CREATE TABLE quizzes (
    id TEXT PRIMARY KEY,
    owner_id TEXT NOT NULL REFERENCES users ON DELETE CASCADE,
    updated_at INTEGER NOT NULL,
    body TEXT NOT NULL
) STRICT;
CREATE INDEX quizzes_by_owner ON quizzes (owner_id, updated_at DESC);

CREATE TABLE media (
    id TEXT NOT NULL,
    owner_id TEXT NOT NULL REFERENCES users ON DELETE CASCADE,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (owner_id, id)
) STRICT;

CREATE TABLE sessions (
    id TEXT PRIMARY KEY,
    owner_id TEXT NOT NULL REFERENCES users ON DELETE CASCADE,
    code TEXT NOT NULL UNIQUE,
    status TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    body TEXT NOT NULL,
    quiz TEXT NOT NULL
) STRICT;
CREATE INDEX sessions_by_owner ON sessions (owner_id, created_at DESC);

CREATE TABLE participants (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES sessions ON DELETE CASCADE,
    identity TEXT NOT NULL,
    name TEXT NOT NULL,
    fields TEXT NOT NULL,
    status TEXT NOT NULL,
    auto_submitted INTEGER NOT NULL,
    extra_minutes INTEGER NOT NULL,
    focus_losses INTEGER NOT NULL,
    away_ms INTEGER NOT NULL,
    joined_at INTEGER NOT NULL,
    submitted_at INTEGER,
    max_points REAL NOT NULL,
    plan TEXT,
    UNIQUE (session_id, identity)
) STRICT;

CREATE TABLE devices (
    token_hash BLOB PRIMARY KEY,
    participant_id TEXT NOT NULL REFERENCES participants ON DELETE CASCADE,
    state TEXT NOT NULL,
    requested_at INTEGER NOT NULL
) STRICT;
CREATE INDEX devices_by_participant ON devices (participant_id);

CREATE TABLE responses (
    participant_id TEXT NOT NULL REFERENCES participants ON DELETE CASCADE,
    question_id TEXT NOT NULL,
    answer TEXT,
    seq INTEGER NOT NULL,
    verdict TEXT NOT NULL,
    points REAL NOT NULL,
    max_points REAL NOT NULL,
    manual INTEGER NOT NULL,
    comment TEXT NOT NULL,
    answered_at INTEGER NOT NULL,
    elapsed_ms INTEGER NOT NULL,
    PRIMARY KEY (participant_id, question_id)
) STRICT;
"#];

pub(crate) const VERSION: i64 = MIGRATIONS.len() as i64;

pub(crate) fn version(connection: &Connection) -> Result<i64> {
    Ok(connection.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

pub(crate) fn migrate(connection: &mut Connection) -> Result<()> {
    let current = version(connection)?;
    if current > VERSION {
        return Err(Error::TooNew);
    }
    for (number, script) in (1..).zip(MIGRATIONS).skip(current.max(0) as usize) {
        let transaction = connection.transaction()?;
        transaction.execute_batch(script)?;
        transaction.pragma_update(None, "user_version", number)?;
        transaction.commit()?;
    }
    Ok(())
}
