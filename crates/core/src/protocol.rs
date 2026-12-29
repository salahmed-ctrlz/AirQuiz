//! Everything that crosses the wire: REST bodies and WebSocket messages.
//! See `docs/PROTOCOL.md` for the endpoint list and message flow.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::model::*;

// ----------------------------------------------------------------- errors ---

/// Body of every non-2xx response. `code` is stable and translated by clients;
/// `message` is plain English for logs and API users.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub issues: Vec<Issue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ErrorCode {
    BadRequest,
    Invalid,
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    TooLarge,
    UnsupportedImage,
    TooManyAttempts,
    SessionFull,
    SessionLocked,
    SessionEnded,
    NameTaken,
    ApprovalNeeded,
    ApprovalDenied,
    NetworkUnavailable,
    Internal,
}

/// One validation problem. `path` looks like `questions.3.options.1.text`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Issue {
    pub path: String,
    pub code: IssueCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum IssueCode {
    Required,
    TooLong,
    TooFew,
    TooMany,
    Duplicate,
    NoCorrectAnswer,
    UnknownReference,
    OutOfRange,
}

// ------------------------------------------------------------------- auth ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ServerMode {
    /// Runs on the teacher's computer: one owner, no login on that computer.
    Local,
    /// Runs on a server: named teacher accounts.
    Hosted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum UserRole {
    Admin,
    Teacher,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct User {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub role: UserRole,
    pub disabled: bool,
    #[ts(type = "number")]
    pub created_at: Millis,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AuthStatus {
    pub mode: ServerMode,
    pub user: Option<User>,
    /// Hosted server with no accounts yet.
    pub needs_setup: bool,
    /// This request comes from the host computer and may use `/api/auth/local`.
    pub can_use_local: bool,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// `setup_token` is printed in the server log on first start.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SetupRequest {
    pub setup_token: String,
    pub username: String,
    pub display_name: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreateUserRequest {
    pub username: String,
    pub display_name: String,
    pub password: String,
    pub role: UserRole,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct UpdateUserRequest {
    pub display_name: Option<String>,
    pub password: Option<String>,
    pub role: Option<UserRole>,
    pub disabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChangePasswordRequest {
    /// Not needed when signed in on the host computer in local mode.
    pub current: Option<String>,
    pub new: String,
}

// --------------------------------------------------------------- settings ---

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct AppSettings {
    /// School, company or club. Printed on reports, shown on the join page.
    pub organisation: String,
    pub session_defaults: SessionSettings,
    /// Local mode: start sharing on the last used network at launch.
    pub share_on_launch: bool,
}

// ---------------------------------------------------------------- network ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum NetworkKind {
    Wifi,
    Ethernet,
    /// This computer's own hotspot.
    Hotspot,
    Vpn,
    /// Docker, WSL, Hyper-V, VirtualBox and similar.
    Virtual,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NetworkInterface {
    /// Stable across restarts while the adapter exists.
    pub id: String,
    /// Wi-Fi name when known, else the adapter name.
    pub label: String,
    pub adapter: String,
    pub kind: NetworkKind,
    pub address: String,
    /// Phones can plausibly reach this address.
    pub usable: bool,
    pub recommended: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SharingState {
    pub interface_id: String,
    pub label: String,
    pub address: String,
    pub port: u16,
    /// `http://192.168.1.20` or with `:port` when it is not 80.
    pub url: String,
    /// `http://airquiz.local`, when mDNS advertising works.
    pub friendly_url: Option<String>,
    /// Devices that reached this address since sharing began.
    pub devices_seen: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NetworkStatus {
    /// False on a hosted server, where `public_url` is used instead.
    pub can_share: bool,
    pub interfaces: Vec<NetworkInterface>,
    pub sharing: Option<SharingState>,
    pub public_url: Option<String>,
    /// The network being shared went away.
    pub lost: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShareRequest {
    pub interface_id: String,
}

// ---------------------------------------------------------- import/export ---

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportResult {
    pub format: String,
    /// Not saved yet: the teacher reviews these, then `POST /api/quizzes`.
    pub quizzes: Vec<Quiz>,
    pub warnings: Vec<ImportWarning>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportWarning {
    /// Line or question number in the source, from 1.
    pub at: Option<u32>,
    pub message: String,
}

// ------------------------------------------------------ sessions, teacher ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreateSessionRequest {
    pub quiz_id: String,
    /// Defaults to the quiz title.
    pub title: Option<String>,
    pub settings: SessionSettings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SessionListItem {
    #[serde(flatten)]
    pub session: Session,
    pub participants: u32,
    pub average_percent: Option<f64>,
    pub pending: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "action", rename_all = "snake_case")]
#[ts(export)]
pub enum SessionAction {
    Start,
    Pause,
    Resume,
    End,
    /// Reopen an ended session without clearing anything.
    Reopen {
        minutes: u32,
    },
    AddTime {
        minutes: u32,
    },
    Release,
    Unrelease,
    /// Remove every participant and answer, back to the lobby.
    Reset,
    LiveNext,
    LiveReveal,
    LiveLeaderboard,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "action", rename_all = "snake_case")]
#[ts(export)]
pub enum ParticipantAction {
    AddTime {
        minutes: u32,
    },
    Remove,
    Rename {
        name: String,
    },
    ForceSubmit,
    /// Let someone who submitted by mistake continue.
    Unsubmit,
    ApproveRejoin,
    DenyRejoin,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GradeRequest {
    pub participant_id: String,
    pub question_id: String,
    pub points: f64,
    #[serde(default)]
    pub comment: String,
}

/// One filled bubble on the teacher's answer sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetCell {
    pub question_id: String,
    pub verdict: Verdict,
}

/// A row of the teacher's live answer sheet. `cells` follows that
/// participant's own question order and has one entry per assigned question.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SheetRow {
    #[serde(flatten)]
    pub participant: Participant,
    pub cells: Vec<SheetCell>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RejoinRequest {
    pub participant_id: String,
    pub name: String,
    #[ts(type = "number")]
    pub at: Millis,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SessionDetail {
    pub session: Session,
    pub questions: Vec<Question>,
    pub rows: Vec<SheetRow>,
    pub rejoin_requests: Vec<RejoinRequest>,
}

// ---------------------------------------------------------------- reports ---

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SessionReport {
    pub session: Session,
    pub organisation: String,
    pub summary: ReportSummary,
    pub questions: Vec<QuestionStats>,
    pub rows: Vec<SheetRow>,
    pub responses: Vec<Response>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReportSummary {
    pub participants: u32,
    pub submitted: u32,
    pub mean_percent: Option<f64>,
    pub median_percent: Option<f64>,
    pub min_percent: Option<f64>,
    pub max_percent: Option<f64>,
    pub std_dev: Option<f64>,
    pub passed: Option<u32>,
    pub pending: u32,
    /// Ten bins: 0-9%, 10-19%, ... 90-100%.
    pub histogram: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QuestionStats {
    pub question: Question,
    pub assigned: u32,
    pub answered: u32,
    /// Mean share of the points earned, 0 to 1. `None` for polls or no data.
    pub facility: Option<f64>,
    /// Upper minus lower 27% facility, -1 to 1. `None` under 10 participants.
    pub discrimination: Option<f64>,
    pub distribution: Vec<AnswerCount>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerCount {
    /// Choice id, `true`/`false`, or the normalised text or number.
    pub key: String,
    pub label: String,
    pub count: u32,
    pub correct: bool,
}

// ---------------------------------------------------------- participation ---

/// `GET /api/join/{code}`: what the join form needs, before joining.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JoinInfo {
    pub code: String,
    pub title: String,
    pub organisation: String,
    pub mode: SessionMode,
    pub status: SessionStatus,
    pub fields: Vec<JoinField>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JoinRequest {
    pub name: String,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
}

/// `token` is this device's key to the participant. When `pending` is true the
/// teacher has to approve the device first; the socket reports the decision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JoinResponse {
    pub participant_id: String,
    pub token: String,
    pub pending: bool,
}

/// The session as a participant sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayState {
    pub title: String,
    pub organisation: String,
    pub code: String,
    pub mode: SessionMode,
    pub status: SessionStatus,
    /// Includes this participant's own extra time.
    #[ts(type = "number | null")]
    pub ends_at: Option<Millis>,
    #[ts(type = "number | null")]
    pub paused_remaining_ms: Option<Millis>,
    pub allow_back: bool,
    pub track_focus: bool,
    pub released: bool,
    pub submitted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LiveQuestionView {
    pub index: u32,
    pub total: u32,
    pub phase: LivePhase,
    #[ts(type = "number | null")]
    pub closes_at: Option<Millis>,
    pub question: PaperQuestion,
    /// Only once revealed.
    pub reveal: Option<LiveReveal>,
    pub leaderboard: Vec<LeaderboardEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LiveReveal {
    pub solution: Solution,
    pub distribution: Vec<AnswerCount>,
    pub answered: u32,
    pub your_grade: Option<Grade>,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderboardEntry {
    pub rank: u32,
    pub name: String,
    pub score: f64,
    pub you: bool,
}

/// The correct answer in the same shape as an `Answer`, plus readable text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Solution {
    pub answer: Option<Answer>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParticipantResult {
    pub points: f64,
    pub max_points: f64,
    pub percent: Option<f64>,
    pub passed: Option<bool>,
    pub pending: u32,
    /// Empty when the teacher releases scores without answers.
    pub items: Vec<ResultItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResultItem {
    pub question: PaperQuestion,
    pub answer: Option<Answer>,
    pub grade: Grade,
    pub solution: Solution,
    pub explanation: String,
    pub comment: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RejectReason {
    /// Not running, or past the deadline.
    Closed,
    /// Wrong shape, or an option that was not on this paper.
    Invalid,
    AlreadySubmitted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ByeReason {
    /// The token is unknown: forget it and show the join form.
    UnknownToken,
    Removed,
    /// The same participant opened the quiz elsewhere.
    Replaced,
    /// The session was reset or deleted.
    Reset,
    ApprovalDenied,
}

/// Participant to server, on `/ws/play`. `Hello` must be first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum PlayClientMessage {
    Hello {
        token: String,
    },
    /// `seq` grows with every change on this device. `answer: null` clears it.
    Answer {
        question_id: String,
        answer: Option<Answer>,
        seq: u32,
    },
    Submit,
    Focus {
        #[ts(type = "number")]
        away_ms: Millis,
    },
    Ping,
}

/// Server to participant, on `/ws/play`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum PlayServerMessage {
    Welcome {
        participant_id: String,
        name: String,
        state: PlayState,
        /// Answers the server already has, by question id.
        answers: BTreeMap<String, Answer>,
        #[ts(type = "number")]
        server_time: Millis,
    },
    /// Waiting for the teacher to approve this device.
    Pending,
    /// Exam mode: this participant's paper.
    Paper {
        questions: Vec<PaperQuestion>,
    },
    State {
        state: PlayState,
        #[ts(type = "number")]
        server_time: Millis,
    },
    Live {
        view: LiveQuestionView,
        #[ts(type = "number")]
        server_time: Millis,
    },
    Ack {
        question_id: String,
        seq: u32,
    },
    Reject {
        question_id: String,
        seq: u32,
        reason: RejectReason,
    },
    Results {
        result: ParticipantResult,
    },
    Bye {
        reason: ByeReason,
    },
    Pong {
        #[ts(type = "number")]
        server_time: Millis,
    },
}

/// Teacher to server, on `/ws/teach`. Authenticated by cookie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum TeachClientMessage {
    Watch { session_id: String },
    Unwatch,
    Ping,
}

/// Server to teacher, on `/ws/teach`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum TeachServerMessage {
    Snapshot {
        detail: SessionDetail,
        #[ts(type = "number")]
        server_time: Millis,
    },
    /// Only what changed since the last message, at most about twice a second.
    Delta {
        session: Session,
        rows: Vec<SheetRow>,
        removed: Vec<String>,
        rejoin_requests: Vec<RejoinRequest>,
        #[ts(type = "number")]
        server_time: Millis,
    },
    /// Live mode: what the projector shows.
    Live {
        view: LiveQuestionView,
        answered: u32,
        online: u32,
    },
    Network {
        status: NetworkStatus,
    },
    Gone,
    Pong {
        #[ts(type = "number")]
        server_time: Millis,
    },
}
