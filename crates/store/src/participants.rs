use rusqlite::{Row, params};

use crate::db::{from_json, from_word, to_json, to_word};
use crate::{Db, DeviceRecord, DeviceState, ParticipantRecord, Result};

impl DeviceState {
    fn word(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Pending => "pending",
            Self::Denied => "denied",
        }
    }

    fn from_stored(word: &str) -> Self {
        match word {
            "active" => Self::Active,
            "pending" => Self::Pending,
            _ => Self::Denied,
        }
    }
}

struct RawParticipant {
    record: ParticipantRecord,
    fields: String,
    status: String,
    plan: Option<String>,
}

fn read_participant(row: &Row) -> rusqlite::Result<RawParticipant> {
    Ok(RawParticipant {
        record: ParticipantRecord {
            id: row.get("id")?,
            session_id: row.get("session_id")?,
            identity: row.get("identity")?,
            name: row.get("name")?,
            fields: Default::default(),
            status: airquiz_core::ParticipantStatus::Waiting,
            auto_submitted: row.get("auto_submitted")?,
            extra_minutes: row.get("extra_minutes")?,
            focus_losses: row.get("focus_losses")?,
            away_ms: row.get("away_ms")?,
            joined_at: row.get("joined_at")?,
            submitted_at: row.get("submitted_at")?,
            max_points: row.get("max_points")?,
            plan: None,
        },
        fields: row.get("fields")?,
        status: row.get("status")?,
        plan: row.get("plan")?,
    })
}

impl Db<'_> {
    /// Inserts or updates. `Conflict` when another participant of the session
    /// already has this identity.
    pub fn save_participant(&self, record: &ParticipantRecord) -> Result<()> {
        let plan = record.plan.as_ref().map(to_json).transpose()?;
        self.conn
            .prepare_cached(
                "INSERT INTO participants (id, session_id, identity, name, fields, status, auto_submitted,
                     extra_minutes, focus_losses, away_ms, joined_at, submitted_at, max_points, plan)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
                 ON CONFLICT (id) DO UPDATE SET identity = excluded.identity, name = excluded.name,
                     fields = excluded.fields, status = excluded.status,
                     auto_submitted = excluded.auto_submitted, extra_minutes = excluded.extra_minutes,
                     focus_losses = excluded.focus_losses, away_ms = excluded.away_ms,
                     submitted_at = excluded.submitted_at, max_points = excluded.max_points,
                     plan = excluded.plan",
            )?
            .execute(params![
                record.id,
                record.session_id,
                record.identity,
                record.name,
                to_json(&record.fields)?,
                to_word(&record.status)?,
                record.auto_submitted,
                record.extra_minutes,
                record.focus_losses,
                record.away_ms,
                record.joined_at,
                record.submitted_at,
                record.max_points,
                plan
            ])?;
        Ok(())
    }

    pub fn participants(&self, session_id: &str) -> Result<Vec<ParticipantRecord>> {
        let mut statement =
            self.conn.prepare("SELECT * FROM participants WHERE session_id = ?1 ORDER BY joined_at, id")?;
        let rows = statement.query_map([session_id], read_participant)?;
        rows.map(|row| {
            let raw = row?;
            let mut record = raw.record;
            record.fields = from_json(&raw.fields)?;
            record.status = from_word(&raw.status)?;
            record.plan = raw.plan.as_deref().map(from_json).transpose()?;
            Ok(record)
        })
        .collect()
    }

    pub fn delete_participants(&self, session_id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM participants WHERE session_id = ?1", [session_id])?;
        Ok(())
    }

    pub fn save_device(&self, device: &DeviceRecord) -> Result<()> {
        self.conn
            .prepare_cached(
                "INSERT INTO devices (token_hash, participant_id, state, requested_at)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (token_hash) DO UPDATE SET state = excluded.state",
            )?
            .execute(params![
                device.token_hash,
                device.participant_id,
                device.state.word(),
                device.requested_at
            ])?;
        Ok(())
    }

    pub fn delete_device(&self, token_hash: &[u8; 32]) -> Result<()> {
        self.conn.execute("DELETE FROM devices WHERE token_hash = ?1", [token_hash])?;
        Ok(())
    }

    pub fn delete_devices_of(&self, participant_id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM devices WHERE participant_id = ?1", [participant_id])?;
        Ok(())
    }

    pub fn devices(&self, session_id: &str) -> Result<Vec<DeviceRecord>> {
        let mut statement = self.conn.prepare(
            "SELECT d.token_hash, d.participant_id, d.state, d.requested_at
             FROM devices d JOIN participants p ON p.id = d.participant_id
             WHERE p.session_id = ?1",
        )?;
        let rows = statement.query_map([session_id], |row| {
            Ok(DeviceRecord {
                token_hash: row.get(0)?,
                participant_id: row.get(1)?,
                state: DeviceState::from_stored(&row.get::<_, String>(2)?),
                requested_at: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn session_id_by_token(&self, token_hash: &[u8; 32]) -> Result<Option<String>> {
        use rusqlite::OptionalExtension;
        Ok(self
            .conn
            .query_row(
                "SELECT p.session_id FROM devices d JOIN participants p ON p.id = d.participant_id
                 WHERE d.token_hash = ?1",
                [token_hash],
                |row| row.get(0),
            )
            .optional()?)
    }
}
