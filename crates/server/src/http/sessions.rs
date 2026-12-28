//! Sessions as the teacher drives them.

use std::sync::Arc;

use airquiz_core::protocol::{
    CreateSessionRequest, GradeRequest, ParticipantAction, SessionAction, SessionDetail, SessionListItem,
    SessionReport, User,
};
use airquiz_core::report::{self, ReportFormat};
use airquiz_core::{Response as Answered, Session, SessionSettings, SessionStatus, validate};
use airquiz_store::SessionRecord;
use axum::Json;
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use rand::RngExt;
use serde::Deserialize;

use super::quizzes::load;
use super::request::{Body, Client, Teacher};
use super::transfer::download;
use crate::app::App;
use crate::error::{Failure, Result};
use crate::session::{Handle, Room};
use crate::{auth, ids, ws};

/// Codes are retried this often before giving up; a million codes make even a
/// second attempt rare.
const CODE_ATTEMPTS: usize = 20;
const MAX_TITLE_CHARS: usize = 200;

/// The room, if the session exists and belongs to this teacher. Someone else's
/// session looks exactly like a missing one.
async fn owned(app: &Arc<App>, user: &User, id: &str) -> Result<Handle> {
    app.sessions.get(id).await?.filter(|room| room.owner_id() == user.id).ok_or_else(Failure::not_found)
}

pub(super) async fn list(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
) -> Result<Json<Vec<SessionListItem>>> {
    let summaries = app.store.read(move |db| db.session_summaries(&user.id)).await?;
    let items = summaries.into_iter().map(|summary| SessionListItem {
        session: summary.session,
        participants: summary.participants,
        average_percent: summary.average_percent,
        pending: summary.pending,
    });
    Ok(Json(items.collect()))
}

pub(super) async fn create(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Body(request): Body<CreateSessionRequest>,
) -> Result<Json<Session>> {
    let quiz = load(&app, &user, request.quiz_id).await?;
    validate::check_quiz(&quiz).map_err(Failure::invalid)?;
    validate::check_settings(&request.settings, quiz.questions.len()).map_err(Failure::invalid)?;
    let title = request.title.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
    let title: String = title.unwrap_or(quiz.title).chars().take(MAX_TITLE_CHARS).collect();
    let mut session = Session {
        id: ids::new_id(),
        quiz_id: Some(quiz.id),
        title,
        code: String::new(),
        status: SessionStatus::Lobby,
        settings: request.settings,
        question_count: quiz.questions.len() as u32,
        created_at: app.clock.now(),
        started_at: None,
        ends_at: None,
        ended_at: None,
        paused_remaining_ms: None,
        released: false,
        live: None,
    };
    for _ in 0..CODE_ATTEMPTS {
        session.code = format!("{:06}", rand::rng().random_range(0..1_000_000));
        let record = SessionRecord {
            owner_id: user.id.clone(),
            session: session.clone(),
            questions: quiz.questions.clone(),
        };
        match app.store.write(move |db| db.insert_session(&record)).await {
            Ok(()) => return Ok(Json(session)),
            Err(airquiz_store::Error::Conflict) => continue,
            Err(error) => return Err(error.into()),
        }
    }
    Err(Failure::internal("no free join code was found"))
}

pub(super) async fn read(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
) -> Result<Json<SessionDetail>> {
    let room = owned(&app, &user, &id).await?;
    let detail = room.call(|room| {
        room.tick();
        room.detail()
    });
    Ok(Json(detail.await?))
}

pub(super) async fn delete(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    owned(&app, &user, &id).await?.call(Room::delete).await?;
    app.sessions.forget(&id);
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn change_settings(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
    Body(settings): Body<SessionSettings>,
) -> Result<Json<Session>> {
    let room = owned(&app, &user, &id).await?;
    let changed = room.call(move |room| room.change_settings(settings).map(|()| room.session().clone()));
    Ok(Json(changed.await??))
}

pub(super) async fn action(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
    Body(action): Body<SessionAction>,
) -> Result<Json<Session>> {
    let room = owned(&app, &user, &id).await?;
    let changed = room.call(move |room| {
        room.tick();
        room.action(action).map(|()| room.session().clone())
    });
    Ok(Json(changed.await??))
}

pub(super) async fn participant_action(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path((id, participant)): Path<(String, String)>,
    Body(action): Body<ParticipantAction>,
) -> Result<StatusCode> {
    let room = owned(&app, &user, &id).await?;
    room.call(move |room| {
        room.tick();
        room.participant_action(&participant, action)
    })
    .await??;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn grade(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
    Body(request): Body<GradeRequest>,
) -> Result<Json<Answered>> {
    let room = owned(&app, &user, &id).await?;
    Ok(Json(room.call(move |room| room.grade(&request)).await??))
}

async fn build_report(app: &Arc<App>, user: &User, id: &str) -> Result<SessionReport> {
    let room = owned(app, user, id).await?;
    let report = room.call(|room| {
        room.tick();
        room.report()
    });
    report.await
}

pub(super) async fn report(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
) -> Result<Json<SessionReport>> {
    Ok(Json(build_report(&app, &user, &id).await?))
}

#[derive(Deserialize)]
pub(super) struct ExportQuery {
    format: String,
    /// The teacher's offset from UTC in minutes.
    #[serde(default)]
    tz: i32,
}

pub(super) async fn export(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Path(id): Path<String>,
    Query(query): Query<ExportQuery>,
) -> Result<Response> {
    let format = match query.format.as_str() {
        "csv" => ReportFormat::Csv,
        "xlsx" => ReportFormat::Xlsx,
        "html" => ReportFormat::Html,
        _ => return Err(Failure::bad_request("Unknown export format.")),
    };
    let report = build_report(&app, &user, &id).await?;
    // No place on earth is further than a day from UTC.
    let offset = query.tz.clamp(-24 * 60, 24 * 60);
    let file = tokio::task::spawn_blocking(move || report::export(&report, format, offset))
        .await
        .map_err(Failure::internal)?;
    if file.bytes.is_empty() {
        return Err(Failure::internal("the report export came out empty"));
    }
    Ok(download(file))
}

pub(super) async fn teach_socket(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    client: Client,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> Result<Response> {
    ws::check_origin(&headers)?;
    let login = auth::login_hash(&headers).ok_or_else(Failure::unauthorized)?;
    Ok(upgrade
        .max_message_size(4 * 1024)
        .on_upgrade(move |socket| ws::teach(socket, app, user, login, client.closing)))
}
