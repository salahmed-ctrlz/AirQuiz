use rusqlite::params;

use crate::db::{from_json, from_word, to_json, to_word};
use crate::{Db, ResponseRecord, Result};

impl Db<'_> {
    /// Stores an answer from a participant. An older `seq` is ignored, and so is
    /// a repeat of an answer the teacher has since marked by hand.
    pub fn save_answer(&self, response: &ResponseRecord) -> Result<()> {
        self.upsert_response(
            response,
            "WHERE excluded.seq > responses.seq OR (excluded.seq = responses.seq AND responses.manual = 0)",
        )
    }

    /// Stores a teacher's marking, whatever the sequence numbers say.
    pub fn save_grade(&self, response: &ResponseRecord) -> Result<()> {
        self.upsert_response(response, "")
    }

    fn upsert_response(&self, response: &ResponseRecord, condition: &str) -> Result<()> {
        let answer = response.answer.as_ref().map(to_json).transpose()?;
        let sql = format!(
            "INSERT INTO responses (participant_id, question_id, answer, seq, verdict, points,
                 max_points, manual, comment, answered_at, elapsed_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT (participant_id, question_id) DO UPDATE SET answer = excluded.answer,
                 seq = excluded.seq, verdict = excluded.verdict, points = excluded.points,
                 max_points = excluded.max_points, manual = excluded.manual, comment = excluded.comment,
                 answered_at = excluded.answered_at, elapsed_ms = excluded.elapsed_ms
             {condition}"
        );
        self.conn.prepare_cached(&sql)?.execute(params![
            response.participant_id,
            response.question_id,
            answer,
            response.seq,
            to_word(&response.grade.verdict)?,
            response.grade.points,
            response.grade.max_points,
            response.manual,
            response.comment,
            response.answered_at,
            response.elapsed_ms
        ])?;
        Ok(())
    }

    /// A new device counts its changes from the start again.
    pub fn reset_sequences(&self, participant_id: &str) -> Result<()> {
        self.conn.execute("UPDATE responses SET seq = 0 WHERE participant_id = ?1", [participant_id])?;
        Ok(())
    }

    pub fn responses(&self, session_id: &str) -> Result<Vec<ResponseRecord>> {
        let mut statement = self.conn.prepare(
            "SELECT r.participant_id, r.question_id, r.answer, r.seq, r.verdict, r.points,
                    r.max_points, r.manual, r.comment, r.answered_at, r.elapsed_ms
             FROM responses r JOIN participants p ON p.id = r.participant_id
             WHERE p.session_id = ?1",
        )?;
        let rows = statement.query_map([session_id], |row| {
            let record = ResponseRecord {
                participant_id: row.get(0)?,
                question_id: row.get(1)?,
                answer: None,
                seq: row.get(3)?,
                grade: airquiz_core::Grade {
                    verdict: airquiz_core::Verdict::Blank,
                    points: row.get(5)?,
                    max_points: row.get(6)?,
                },
                manual: row.get(7)?,
                comment: row.get(8)?,
                answered_at: row.get(9)?,
                elapsed_ms: row.get(10)?,
            };
            Ok((record, row.get::<_, Option<String>>(2)?, row.get::<_, String>(4)?))
        })?;
        rows.map(|row| {
            let (mut record, answer, verdict) = row?;
            record.answer = answer.as_deref().map(from_json).transpose()?;
            record.grade.verdict = from_word(&verdict)?;
            Ok(record)
        })
        .collect()
    }
}
