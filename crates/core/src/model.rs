//! Domain types shared by every crate and, through `ts-rs`, by the web apps.
//!
//! Types that contain correct answers (`Quiz`, `Question`, `QuestionKind`) must
//! never be sent to a participant. Participants only receive the `Paper*` types.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Milliseconds since the Unix epoch, UTC.
pub type Millis = i64;

// ---------------------------------------------------------------- quizzes ---

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Quiz {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub questions: Vec<Question>,
    #[serde(default)]
    #[ts(type = "number")]
    pub created_at: Millis,
    #[serde(default)]
    #[ts(type = "number")]
    pub updated_at: Millis,
}

/// What the library list needs, without loading every question.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QuizSummary {
    pub id: String,
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub question_count: u32,
    pub total_points: f64,
    #[ts(type = "number")]
    pub updated_at: Millis,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Question {
    pub id: String,
    pub prompt: String,
    #[serde(default)]
    pub image: Option<ImageRef>,
    /// Points for a fully correct answer. Polls are always worth 0.
    pub points: f64,
    /// Shown with the results, when the teacher releases answers.
    #[serde(default)]
    pub explanation: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Seconds to answer in live mode. `None` uses the session default.
    #[serde(default)]
    pub time_limit_s: Option<u32>,
    #[serde(flatten)]
    pub kind: QuestionKind,
}

/// A stored image. `id` is the content hash plus extension, e.g. `3fa9...c1.webp`,
/// served from `/media/{id}` with an immutable cache lifetime.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImageRef {
    pub id: String,
    #[serde(default)]
    pub alt: String,
    pub width: u32,
    pub height: u32,
}

/// `id`s are random, so neither their value nor their order hints at the answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Choice {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub image: Option<ImageRef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatchPair {
    pub left: Choice,
    pub right: Choice,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum QuestionKind {
    SingleChoice {
        options: Vec<Choice>,
        correct: String,
    },
    MultipleChoice {
        options: Vec<Choice>,
        correct: Vec<String>,
        #[serde(default)]
        partial_credit: bool,
    },
    TrueFalse {
        correct: bool,
    },
    ShortAnswer {
        accepted: Vec<String>,
        #[serde(default)]
        case_sensitive: bool,
        /// When false, "ecole" matches "école" and Arabic diacritics are ignored.
        #[serde(default)]
        accent_sensitive: bool,
    },
    Numeric {
        value: f64,
        #[serde(default)]
        tolerance: f64,
        #[serde(default)]
        unit: String,
    },
    /// `items` is stored in the correct order.
    Ordering {
        items: Vec<Choice>,
        #[serde(default)]
        partial_credit: bool,
    },
    Matching {
        pairs: Vec<MatchPair>,
        #[serde(default)]
        partial_credit: bool,
    },
    /// Graded by the teacher.
    OpenText {
        max_chars: u32,
        #[serde(default)]
        guidance: String,
    },
    /// Not graded.
    Poll {
        options: Vec<Choice>,
        #[serde(default)]
        multiple: bool,
    },
}

// ---------------------------------------------------------------- answers ---

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Answer {
    Choice {
        id: String,
    },
    Choices {
        ids: Vec<String>,
    },
    Bool {
        value: bool,
    },
    Text {
        value: String,
    },
    Number {
        value: f64,
    },
    Order {
        ids: Vec<String>,
    },
    /// `(left id, right id)`
    Pairs {
        pairs: Vec<(String, String)>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Verdict {
    Correct,
    Partial,
    Incorrect,
    /// Open text waiting for the teacher.
    Pending,
    /// Polls.
    Ungraded,
    /// Assigned but left blank.
    Blank,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Grade {
    pub verdict: Verdict,
    pub points: f64,
    pub max_points: f64,
}

// ------------------------------------------------------- participant paper ---

/// A question as one participant sees it: their own order, no answers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PaperQuestion {
    pub id: String,
    pub prompt: String,
    pub image: Option<ImageRef>,
    pub points: f64,
    #[serde(flatten)]
    pub kind: PaperKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum PaperKind {
    SingleChoice { options: Vec<Choice> },
    MultipleChoice { options: Vec<Choice> },
    TrueFalse,
    ShortAnswer,
    Numeric { unit: String },
    Ordering { items: Vec<Choice> },
    Matching { left: Vec<Choice>, right: Vec<Choice> },
    OpenText { max_chars: u32 },
    Poll { options: Vec<Choice>, multiple: bool },
}

/// The compact, stored form of one participant's paper. Rebuilding the
/// `PaperQuestion`s from this and the session's quiz is deterministic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaperPlan {
    pub items: Vec<PaperPlanItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaperPlanItem {
    pub question_id: String,
    /// Display order of option / item / left ids. Empty when not applicable.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
    /// Display order of the right-hand ids of a matching question.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub right_order: Vec<String>,
}

// --------------------------------------------------------------- sessions ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SessionMode {
    /// Everyone works through their own shuffled paper against one clock.
    Exam,
    /// The teacher moves the whole class from question to question.
    Live,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SessionStatus {
    Lobby,
    Running,
    Paused,
    Ended,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RejoinPolicy {
    /// Same name and details from a new device is let straight back in.
    Automatic,
    /// The teacher confirms a new device. The original device always reconnects by itself.
    Approve,
}

/// An extra detail asked for when joining, e.g. "Class" or "Student number".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JoinField {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub required: bool,
    /// Empty means free text; otherwise the participant picks one.
    #[serde(default)]
    pub choices: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct SessionSettings {
    pub mode: SessionMode,
    /// `None` means no time limit. Exam mode only.
    pub duration_minutes: Option<u32>,
    /// `None` gives everyone every question. Exam mode only.
    pub questions_per_participant: Option<u32>,
    pub shuffle_questions: bool,
    pub shuffle_options: bool,
    pub capacity: u32,
    pub join_fields: Vec<JoinField>,
    pub allow_late_join: bool,
    pub allow_back: bool,
    pub rejoin: RejoinPolicy,
    /// Count how often a participant leaves the quiz page.
    pub track_focus: bool,
    /// Release results the moment the session ends.
    pub auto_release: bool,
    /// Released results include the correct answers and explanations.
    pub release_answers: bool,
    pub pass_percent: Option<u32>,
    /// Live mode: default seconds per question.
    pub live_seconds: u32,
    /// Live mode: faster correct answers earn up to 50% extra on the leaderboard.
    pub live_speed_bonus: bool,
}

impl Default for SessionSettings {
    fn default() -> Self {
        Self {
            mode: SessionMode::Exam,
            duration_minutes: Some(15),
            questions_per_participant: None,
            shuffle_questions: true,
            shuffle_options: true,
            capacity: 300,
            join_fields: Vec::new(),
            allow_late_join: true,
            allow_back: true,
            rejoin: RejoinPolicy::Approve,
            track_focus: true,
            auto_release: false,
            release_answers: true,
            pass_percent: None,
            live_seconds: 30,
            live_speed_bonus: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Session {
    pub id: String,
    pub quiz_id: Option<String>,
    pub title: String,
    /// Six digits.
    pub code: String,
    pub status: SessionStatus,
    pub settings: SessionSettings,
    pub question_count: u32,
    #[ts(type = "number")]
    pub created_at: Millis,
    #[ts(type = "number | null")]
    pub started_at: Option<Millis>,
    #[ts(type = "number | null")]
    pub ends_at: Option<Millis>,
    #[ts(type = "number | null")]
    pub ended_at: Option<Millis>,
    /// Time left when paused.
    #[ts(type = "number | null")]
    pub paused_remaining_ms: Option<Millis>,
    pub released: bool,
    pub live: Option<LiveState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LivePhase {
    /// Accepting answers.
    Open,
    /// Answers closed, correct answer and distribution shown.
    Revealed,
    Leaderboard,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LiveState {
    pub index: u32,
    pub phase: LivePhase,
    #[ts(type = "number")]
    pub opened_at: Millis,
    #[ts(type = "number | null")]
    pub closes_at: Option<Millis>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ParticipantStatus {
    Waiting,
    Working,
    Submitted,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Participant {
    pub id: String,
    pub name: String,
    /// Join field id to value.
    pub fields: BTreeMap<String, String>,
    pub status: ParticipantStatus,
    pub online: bool,
    pub assigned: u32,
    pub answered: u32,
    pub points: f64,
    pub max_points: f64,
    /// Open answers still waiting for the teacher.
    pub pending: u32,
    pub extra_minutes: u32,
    pub focus_losses: u32,
    #[ts(type = "number")]
    pub away_ms: Millis,
    #[ts(type = "number")]
    pub joined_at: Millis,
    #[ts(type = "number | null")]
    pub submitted_at: Option<Millis>,
}

/// One stored answer, as the teacher sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Response {
    pub participant_id: String,
    pub question_id: String,
    pub answer: Answer,
    pub grade: Grade,
    /// True once a teacher has set the points by hand.
    pub manual: bool,
    #[serde(default)]
    pub comment: String,
    #[ts(type = "number")]
    pub answered_at: Millis,
}
