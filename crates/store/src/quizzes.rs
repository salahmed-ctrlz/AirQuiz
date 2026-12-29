use airquiz_core::{Millis, Quiz};
use rusqlite::{OptionalExtension, params};

use crate::db::{from_json, to_json};
use crate::{Db, Error, Result};

impl Db<'_> {
    pub fn insert_quiz(&self, owner_id: &str, quiz: &Quiz) -> Result<()> {
        self.conn.execute(
            "INSERT INTO quizzes (id, owner_id, updated_at, body) VALUES (?1, ?2, ?3, ?4)",
            params![quiz.id, owner_id, quiz.updated_at, to_json(quiz)?],
        )?;
        Ok(())
    }

    /// Replaces a quiz only if nobody saved it since `expected_updated_at`.
    pub fn update_quiz(&self, owner_id: &str, quiz: &Quiz, expected_updated_at: Millis) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE quizzes SET updated_at = ?3, body = ?4
             WHERE id = ?1 AND owner_id = ?2 AND updated_at = ?5",
            params![quiz.id, owner_id, quiz.updated_at, to_json(quiz)?, expected_updated_at],
        )?;
        match changed {
            0 if self.quiz(owner_id, &quiz.id)?.is_some() => Err(Error::Conflict),
            changed => Self::expect_change(changed),
        }
    }

    pub fn quiz(&self, owner_id: &str, id: &str) -> Result<Option<Quiz>> {
        let body: Option<String> = self
            .conn
            .query_row("SELECT body FROM quizzes WHERE id = ?1 AND owner_id = ?2", [id, owner_id], |row| {
                row.get(0)
            })
            .optional()?;
        body.map(|body| from_json(&body)).transpose()
    }

    /// Newest first.
    pub fn quizzes(&self, owner_id: &str) -> Result<Vec<Quiz>> {
        let mut statement =
            self.conn.prepare("SELECT body FROM quizzes WHERE owner_id = ?1 ORDER BY updated_at DESC, id")?;
        let rows = statement.query_map([owner_id], |row| row.get::<_, String>(0))?;
        rows.map(|body| from_json(&body?)).collect()
    }

    pub fn delete_quiz(&self, owner_id: &str, id: &str) -> Result<()> {
        Self::expect_change(
            self.conn.execute("DELETE FROM quizzes WHERE id = ?1 AND owner_id = ?2", [id, owner_id])?,
        )
    }

    pub fn record_media(&self, owner_id: &str, media_id: &str, now: Millis) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO media (id, owner_id, created_at) VALUES (?1, ?2, ?3)",
            params![media_id, owner_id, now],
        )?;
        Ok(())
    }
}
