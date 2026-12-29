//! What participants use: the join form and their socket.

use std::sync::Arc;

use airquiz_core::protocol::{ErrorCode, JoinInfo, JoinRequest, JoinResponse};
use axum::Json;
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::Response;

use super::request::{Body, Client};
use crate::app::App;
use crate::auth::Limit;
use crate::error::{Failure, Result};
use crate::session::Handle;
use crate::ws;

/// Open text answers are the longest thing a participant sends.
const PLAY_MESSAGE_LIMIT: usize = 128 * 1024;

/// Finds a session by its code. Wrong codes are counted, so that guessing is
/// hopeless while a whole class behind one address can still join at once.
async fn by_code(app: &Arc<App>, client: &Client, code: &str) -> Result<Handle> {
    let key = format!("code:{}", client.address);
    if app.throttle.is_blocked(&key, Limit::WRONG_CODES) {
        return Err(Failure::new(ErrorCode::TooManyAttempts, "Too many wrong codes. Wait a few minutes."));
    }
    let wanted = code.to_owned();
    let found = app.store.read(move |db| db.session_id_by_code(&wanted)).await?;
    let room = match found {
        Some(id) => app.sessions.get(&id).await?,
        None => None,
    };
    room.ok_or_else(|| {
        app.throttle.record(&key);
        Failure::new(ErrorCode::NotFound, "There is no session with that code.")
    })
}

pub(super) async fn info(
    State(app): State<Arc<App>>,
    client: Client,
    Path(code): Path<String>,
) -> Result<Json<JoinInfo>> {
    let room = by_code(&app, &client, &code).await?;
    Ok(Json(room.call(|room| room.join_info()).await??))
}

pub(super) async fn join(
    State(app): State<Arc<App>>,
    client: Client,
    Path(code): Path<String>,
    Body(request): Body<JoinRequest>,
) -> Result<Json<JoinResponse>> {
    let room = by_code(&app, &client, &code).await?;
    let joined = room.call(move |room| {
        room.tick();
        room.join(&request)
    });
    Ok(Json(joined.await??))
}

pub(super) async fn play_socket(
    State(app): State<Arc<App>>,
    client: Client,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> Result<Response> {
    ws::check_origin(&headers)?;
    Ok(upgrade
        .max_message_size(PLAY_MESSAGE_LIMIT)
        .on_upgrade(move |socket| ws::play(socket, app, client.closing)))
}
