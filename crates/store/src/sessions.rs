use airquiz_core::{Session, SessionStatus};
use rusqlite::{OptionalExtension, params};

use crate::db::{from_json, to_json, to_word};
use crate::{Db, Result, SessionRecord, SessionSummary};

impl Db<'_> {
    /// Fails with `Conflict` when the code is already taken.
    pub fn insert_session(&self, record: &SessionRecord) -> Result<()> {
        let session = &record.session;
        self.conn.execute(
            "INSERT INTO sessions (id, owner_id, code, status, created_at, body, quiz)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                session.id,
                record.owner_id,
                session.code,
                to_word(&session.status)?,
                session.created_at,
                to_json(session)?,
                to_json(&record.questions)?
            ],
        )?;
        Ok(())
    }

    pub fn save_session(&self, session: &Session) -> Result<()> {
        Self::expect_change(self.conn.execute(
            "UPDATE sessions SET status = ?2, body = ?3 WHERE id = ?1",
            params![session.id, to_word(&session.status)?, to_json(session)?],
        )?)
    }

    pub fn delete_session(&self, id: &str) -> Result<()> {
        Self::expect_change(self.conn.execute("DELETE FROM sessions WHERE id = ?1", [id])?)
    }

    pub fn session(&self, id: &str) -> Result<Option<SessionRecord>> {
        let found: Option<(String, String, String)> = self
            .conn
            .query_row("SELECT owner_id, body, quiz FROM sessions WHERE id = ?1", [id], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .optional()?;
        let Some((owner_id, body, quiz)) = found else { return Ok(None) };
        Ok(Some(SessionRecord { owner_id, session: from_json(&body)?, questions: from_json(&quiz)? }))
    }

    pub fn session_id_by_code(&self, code: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT id FROM sessions WHERE code = ?1", [code], |row| row.get(0))
            .optional()?)
    }

    /// Sessions whose timers must run again after a restart.
    pub fn unfinished_session_ids(&self) -> Result<Vec<String>> {
        let running = to_word(&SessionStatus::Running)?;
        let paused = to_word(&SessionStatus::Paused)?;
        let mut statement = self.conn.prepare("SELECT id FROM sessions WHERE status IN (?1, ?2)")?;
        let rows = statement.query_map([running, paused], |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Newest first, with the class figures aggregated in SQL so that listing
    /// never loads every answer.
    pub fn session_summaries(&self, owner_id: &str) -> Result<Vec<SessionSummary>> {
        let mut statement = self.conn.prepare(
            "WITH scored AS (
                 SELECT p.session_id, p.max_points,
                        coalesce(sum(r.points), 0) AS points,
                        coalesce(sum(r.verdict = 'pending'), 0) AS pending
                 FROM participants p LEFT JOIN responses r ON r.participant_id = p.id
                 WHERE p.status <> 'removed'
                   AND p.session_id IN (SELECT id FROM sessions WHERE owner_id = ?1)
                 GROUP BY p.id
             )
             SELECT s.body, count(scored.session_id),
                    avg(CASE WHEN scored.max_points > 0
                             THEN 100.0 * scored.points / scored.max_points END),
                    coalesce(sum(scored.pending), 0)
             FROM sessions s LEFT JOIN scored ON scored.session_id = s.id
             WHERE s.owner_id = ?1
             GROUP BY s.id
             ORDER BY s.created_at DESC, s.id",
        )?;
        let rows = statement.query_map([owner_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
        rows.map(|row| {
            let (body, participants, average_percent, pending) = row?;
            Ok(SessionSummary { session: from_json(&body)?, participants, average_percent, pending })
        })
        .collect()
    }
}
