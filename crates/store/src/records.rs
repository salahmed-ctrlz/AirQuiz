//! Rows as the server sees them.

use std::collections::BTreeMap;

use airquiz_core::protocol::User;
use airquiz_core::{Answer, Grade, Millis, PaperPlan, ParticipantStatus, Question, Session};

#[derive(Debug, Clone)]
pub struct UserRecord {
    pub user: User,
    pub password_hash: String,
}

#[derive(Debug, Clone)]
pub struct SessionRecord {
    pub owner_id: String,
    pub session: Session,
    /// The quiz as it was when the session was created.
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone)]
pub struct ParticipantRecord {
    pub id: String,
    pub session_id: String,
    /// Two joins with the same identity are the same person.
    pub identity: String,
    pub name: String,
    pub fields: BTreeMap<String, String>,
    pub status: ParticipantStatus,
    /// Submitted by the clock or the end of the session, so reopening undoes it.
    pub auto_submitted: bool,
    pub extra_minutes: u32,
    pub focus_losses: u32,
    pub away_ms: Millis,
    pub joined_at: Millis,
    pub submitted_at: Option<Millis>,
    pub max_points: f64,
    pub plan: Option<PaperPlan>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceState {
    Active,
    /// Waiting for the teacher.
    Pending,
    Denied,
}

#[derive(Debug, Clone)]
pub struct DeviceRecord {
    pub token_hash: [u8; 32],
    pub participant_id: String,
    pub state: DeviceState,
    pub requested_at: Millis,
}

#[derive(Debug, Clone)]
pub struct ResponseRecord {
    pub participant_id: String,
    pub question_id: String,
    /// `None` when the participant cleared their answer.
    pub answer: Option<Answer>,
    pub seq: u32,
    pub grade: Grade,
    pub manual: bool,
    pub comment: String,
    pub answered_at: Millis,
    /// Live mode: time taken since the question opened.
    pub elapsed_ms: Millis,
}

/// A session with the figures the session list shows.
#[derive(Debug, Clone)]
pub struct SessionSummary {
    pub session: Session,
    pub participants: u32,
    pub average_percent: Option<f64>,
    pub pending: u32,
}
