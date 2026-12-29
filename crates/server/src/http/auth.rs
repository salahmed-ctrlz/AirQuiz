//! Sign-in, sign-out, first account and passwords.

use std::sync::Arc;

use airquiz_core::protocol::{
    AuthStatus, ChangePasswordRequest, LoginRequest, ServerMode, SetupRequest, User, UserRole,
};
use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};

use super::request::{Body, Client, Teacher};
use crate::app::App;
use crate::auth::{self, LOCAL_USERNAME, Limit, check_account, check_password_rule, issue_login, new_user};
use crate::error::{Failure, Result};
use crate::ids;

fn too_many() -> Failure {
    Failure::new(airquiz_core::protocol::ErrorCode::TooManyAttempts, "Too many attempts. Wait a few minutes.")
}

async fn signed_in_response(app: &App, user: User, secure: bool) -> Result<Response> {
    let cookie = issue_login(app, user.id.clone(), secure).await?;
    Ok(([(header::SET_COOKIE, cookie)], Json(user)).into_response())
}

pub(super) async fn status(
    State(app): State<Arc<App>>,
    client: Client,
    headers: HeaderMap,
) -> Result<Json<AuthStatus>> {
    let hosted = app.config.mode == ServerMode::Hosted;
    let needs_setup = hosted && !app.store.read(|db| db.has_users()).await?;
    Ok(Json(AuthStatus {
        mode: app.config.mode,
        user: auth::signed_in(&app, &headers).await?,
        needs_setup,
        can_use_local: client.at_this_computer,
        version: env!("CARGO_PKG_VERSION").to_owned(),
    }))
}

pub(super) async fn local(State(app): State<Arc<App>>, client: Client) -> Result<Response> {
    if !client.at_this_computer {
        return Err(Failure::forbidden("Only the computer running AirQuiz can sign in like this."));
    }
    let owner = app.store.read(|db| db.user_by_name(LOCAL_USERNAME)).await?.ok_or_else(Failure::not_found)?;
    signed_in_response(&app, owner.user, client.secure).await
}

pub(super) async fn login(
    State(app): State<Arc<App>>,
    client: Client,
    Body(request): Body<LoginRequest>,
) -> Result<Response> {
    let by_address = format!("login-address:{}", client.address);
    let by_name = format!("login-name:{}", request.username.to_lowercase());
    if !app.throttle.try_attempt(&by_address, Limit::LOGIN_PER_ADDRESS)
        || !app.throttle.try_attempt(&by_name, Limit::LOGIN_PER_NAME)
    {
        return Err(too_many());
    }
    let username = request.username.clone();
    let found = app.store.read(move |db| db.user_by_name(&username)).await?;
    let stored = found.as_ref().map(|record| record.password_hash.clone());
    let correct = app.passwords.verify(request.password, stored).await?;
    match found {
        Some(record) if correct && !record.user.disabled => {
            app.throttle.succeeded(&by_address);
            app.throttle.succeeded(&by_name);
            signed_in_response(&app, record.user, client.secure).await
        }
        _ => {
            Err(Failure::new(airquiz_core::protocol::ErrorCode::Unauthorized, "Wrong username or password."))
        }
    }
}

pub(super) async fn setup(
    State(app): State<Arc<App>>,
    client: Client,
    Body(request): Body<SetupRequest>,
) -> Result<Response> {
    let by_address = format!("login-address:{}", client.address);
    if !app.throttle.try_attempt(&by_address, Limit::LOGIN_PER_ADDRESS) {
        return Err(too_many());
    }
    let expected = *app.setup_token.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if expected != Some(ids::token_hash(request.setup_token.trim())) {
        return Err(Failure::forbidden("That setup token is not valid."));
    }
    check_account(&request.username, &request.display_name)?;
    check_password_rule(&request.password)?;
    let hash = app.passwords.hash(request.password).await?;
    let user = new_user(&request.username, request.display_name.trim(), UserRole::Admin, app.clock.now());
    let stored = user.clone();
    // Checked inside the write, so two setups cannot both succeed.
    app.store
        .write(move |db| {
            if db.has_users()? {
                return Err(airquiz_store::Error::Conflict);
            }
            db.insert_user(&stored, &hash)
        })
        .await?;
    app.setup_token.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
    app.throttle.succeeded(&by_address);
    signed_in_response(&app, user, client.secure).await
}

pub(super) async fn logout(
    State(app): State<Arc<App>>,
    client: Client,
    headers: HeaderMap,
) -> Result<Response> {
    if let Some(hash) = auth::login_hash(&headers) {
        app.store.write(move |db| db.delete_login(&hash)).await?;
    }
    let cookie = auth::cookie("", 0, client.secure);
    Ok((StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response())
}

pub(super) async fn change_password(
    State(app): State<Arc<App>>,
    Teacher(user): Teacher,
    client: Client,
    headers: HeaderMap,
    Body(request): Body<ChangePasswordRequest>,
) -> Result<StatusCode> {
    check_password_rule(&request.new)?;
    let id = user.id.clone();
    let record = app.store.read(move |db| db.user(&id)).await?.ok_or_else(Failure::unauthorized)?;
    if !client.at_this_computer {
        let key = format!("password:{}", user.id);
        if !app.throttle.try_attempt(&key, Limit::LOGIN_PER_ADDRESS) {
            return Err(too_many());
        }
        let current = request.current.unwrap_or_default();
        if !app.passwords.verify(current, Some(record.password_hash)).await? {
            return Err(Failure::forbidden("The current password is wrong."));
        }
        app.throttle.succeeded(&key);
    }
    let hash = app.passwords.hash(request.new).await?;
    let keep = auth::login_hash(&headers);
    let updated = record.user;
    app.store
        .write(move |db| {
            db.update_user(&updated, &hash)?;
            db.delete_logins(&updated.id, keep.as_ref())
        })
        .await?;
    if app.config.mode == ServerMode::Local {
        // The generated password no longer works, so do not leave it lying around.
        let _ = tokio::fs::remove_file(app.store.data_dir().join("teacher-password.txt")).await;
    }
    Ok(StatusCode::NO_CONTENT)
}
