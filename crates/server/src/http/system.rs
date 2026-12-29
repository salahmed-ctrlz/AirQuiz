//! The computer AirQuiz runs on: networks, settings, backups and quitting.

use std::sync::Arc;

use airquiz_core::protocol::{AppSettings, ErrorCode, NetworkStatus, ServerMode, ShareRequest, UserRole};
use airquiz_core::validate;
use airquiz_store::RestoreError;
use axum::Json;
use axum::body::Body as RequestBody;
use axum::extract::{Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;

use super::request::{Body, Client, Teacher};
use crate::app::App;
use crate::auth::LOCAL_USERNAME;
use crate::error::{Failure, Result};
use crate::ids;

const MAX_BACKUP_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MAX_QR_CHARS: usize = 512;
const MAX_ORGANISATION_CHARS: usize = 120;

#[derive(Serialize)]
pub(super) struct Health {
    status: &'static str,
    version: &'static str,
}

pub(super) async fn health() -> Json<Health> {
    Json(Health { status: "ok", version: env!("CARGO_PKG_VERSION") })
}

pub(super) async fn network(State(app): State<Arc<App>>, _: Teacher) -> Result<Json<NetworkStatus>> {
    Ok(Json(app.network_status().await?))
}

pub(super) async fn share(
    State(app): State<Arc<App>>,
    _: Teacher,
    Body(request): Body<ShareRequest>,
) -> Result<Json<NetworkStatus>> {
    Ok(Json(app.share(request.interface_id).await?))
}

pub(super) async fn stop_sharing(State(app): State<Arc<App>>, _: Teacher) -> Result<Json<NetworkStatus>> {
    Ok(Json(app.stop_sharing().await))
}

#[derive(Deserialize)]
pub(super) struct QrQuery {
    data: String,
}

pub(super) async fn qr(Query(query): Query<QrQuery>) -> Result<Response> {
    if query.data.chars().count() > MAX_QR_CHARS {
        return Err(Failure::new(ErrorCode::TooLarge, "That is too long for a QR code."));
    }
    let svg = airquiz_net::qr_svg(&query.data)
        .ok_or_else(|| Failure::new(ErrorCode::TooLarge, "That is too long for a QR code."))?;
    Ok(([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response())
}

pub(super) async fn settings(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
) -> Result<Json<AppSettings>> {
    Ok(Json(app.store.read(move |db| db.settings(&user.id)).await?))
}

pub(super) async fn save_settings(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    Body(mut settings): Body<AppSettings>,
) -> Result<Json<AppSettings>> {
    settings.organisation = settings.organisation.trim().chars().take(MAX_ORGANISATION_CHARS).collect();
    // Defaults are not tied to a quiz, so any number of questions is possible.
    validate::check_settings(&settings.session_defaults, u32::MAX as usize).map_err(Failure::invalid)?;
    let (owner, stored) = (user.id.clone(), settings.clone());
    app.store.write(move |db| db.save_settings(&owner, &stored)).await?;
    let organisation = settings.organisation.clone();
    app.sessions.set_organisation(&user.id, organisation).await;
    Ok(Json(settings))
}

/// A backup holds every account's data.
fn may_back_up(app: &App, role: UserRole) -> Result<()> {
    if app.config.mode == ServerMode::Hosted && role != UserRole::Admin {
        return Err(Failure::forbidden("Only an administrator can back up the server."));
    }
    Ok(())
}

pub(super) async fn backup(State(app): State<Arc<App>>, Teacher(user): Teacher) -> Result<Response> {
    may_back_up(&app, user.role)?;
    let _alone = app.maintenance.lock().await;
    let path = app.store.data_dir().join(format!(".download-{}.zip", ids::new_id()));
    let (store, target) = (app.store.clone(), path.clone());
    let made = tokio::task::spawn_blocking(move || store.backup(&target)).await.map_err(Failure::internal)?;
    let opened = match made {
        Ok(()) => tokio::fs::File::open(&path).await.map_err(Failure::internal),
        Err(error) => Err(error.into()),
    };
    // The open handle keeps the content readable after the name is gone.
    let _ = tokio::fs::remove_file(&path).await;
    let headers = [
        (header::CONTENT_TYPE, "application/zip"),
        (header::CONTENT_DISPOSITION, "attachment; filename=\"airquiz-backup.zip\""),
    ];
    Ok((headers, axum::body::Body::from_stream(ReaderStream::new(opened?))).into_response())
}

pub(super) async fn restore(
    State(app): State<Arc<App>>,
    Teacher(_): Teacher,
    body: RequestBody,
) -> Result<StatusCode> {
    if app.config.mode != ServerMode::Local {
        return Err(Failure::forbidden("Restore a hosted server from its command line."));
    }
    let _alone = app.maintenance.lock().await;
    let path = app.store.data_dir().join(format!(".upload-{}.zip", ids::new_id()));
    let restored = receive_and_restore(&app, body, &path).await;
    let _ = tokio::fs::remove_file(&path).await;
    restored.map(|()| StatusCode::NO_CONTENT)
}

async fn receive_and_restore(app: &Arc<App>, body: RequestBody, path: &std::path::Path) -> Result<()> {
    let mut file = tokio::fs::File::create(path).await.map_err(Failure::internal)?;
    let mut received = 0u64;
    let mut chunks = body.into_data_stream();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.map_err(|_| Failure::bad_request("The upload was interrupted."))?;
        received += chunk.len() as u64;
        if received > MAX_BACKUP_BYTES {
            return Err(Failure::new(ErrorCode::TooLarge, "That backup is too large."));
        }
        file.write_all(&chunk).await.map_err(Failure::internal)?;
    }
    file.flush().await.map_err(Failure::internal)?;
    drop(file);

    // Rooms in memory describe the data that is about to be replaced.
    app.sessions.close_all().await;
    let (store, source) = (app.store.clone(), path.to_owned());
    tokio::task::spawn_blocking(move || store.restore(&source))
        .await
        .map_err(Failure::internal)?
        .map_err(refused)?;
    app.sessions.close_all().await;
    crate::auth::bootstrap(&app.store, &app.passwords, ServerMode::Local, app.clock.now()).await?;
    app.store
        .write(|db| match db.user_by_name(LOCAL_USERNAME)? {
            Some(owner) => db.give_everything_to(&owner.user.id),
            None => Ok(()),
        })
        .await?;
    app.sessions.resume().await
}

fn refused(error: RestoreError) -> Failure {
    match error {
        RestoreError::Failed(cause) => Failure::internal(cause),
        other => Failure::new(ErrorCode::Invalid, &other.to_string()),
    }
}

pub(super) async fn quit(
    State(app): State<Arc<App>>,
    Teacher(_): Teacher,
    client: Client,
) -> Result<StatusCode> {
    if !client.at_this_computer {
        return Err(Failure::forbidden("Only the computer running AirQuiz can quit it."));
    }
    // Listeners finish the requests in flight, this one included.
    app.quit.cancel();
    Ok(StatusCode::NO_CONTENT)
}
