//! Accounts of a hosted server.

use std::sync::Arc;

use airquiz_core::protocol::{CreateUserRequest, ErrorCode, UpdateUserRequest, User, UserRole};
use airquiz_store::UserRecord;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use super::request::{Admin, Body};
use crate::app::App;
use crate::auth::{check_account, check_password_rule, new_user};
use crate::error::{Failure, Result};

pub(super) async fn list(State(app): State<Arc<App>>, _: Admin) -> Result<Json<Vec<User>>> {
    Ok(Json(app.store.read(|db| db.users()).await?))
}

pub(super) async fn create(
    State(app): State<Arc<App>>,
    _: Admin,
    Body(request): Body<CreateUserRequest>,
) -> Result<Json<User>> {
    check_account(&request.username, &request.display_name)?;
    check_password_rule(&request.password)?;
    let hash = app.passwords.hash(request.password).await?;
    let user = new_user(&request.username, request.display_name.trim(), request.role, app.clock.now());
    let stored = user.clone();
    match app.store.write(move |db| db.insert_user(&stored, &hash)).await {
        Ok(()) => Ok(Json(user)),
        Err(airquiz_store::Error::Conflict) => {
            Err(Failure::new(ErrorCode::NameTaken, "That username is taken."))
        }
        Err(error) => Err(error.into()),
    }
}

async fn find(app: &App, id: String) -> Result<UserRecord> {
    app.store.read(move |db| db.user(&id)).await?.ok_or_else(Failure::not_found)
}

async fn keeps_an_admin(app: &App, without: String) -> Result<()> {
    if app.store.read(move |db| db.other_admins(&without)).await? == 0 {
        return Err(Failure::conflict("The server needs at least one administrator."));
    }
    Ok(())
}

pub(super) async fn update(
    State(app): State<Arc<App>>,
    Admin(admin): Admin,
    Path(id): Path<String>,
    Body(request): Body<UpdateUserRequest>,
) -> Result<Json<User>> {
    let UserRecord { mut user, mut password_hash } = find(&app, id).await?;
    let disabling = request.disabled == Some(true);
    if disabling && user.id == admin.id {
        return Err(Failure::conflict("You cannot disable your own account."));
    }
    if disabling || request.role == Some(UserRole::Teacher) {
        keeps_an_admin(&app, user.id.clone()).await?;
    }
    if let Some(name) = request.display_name {
        check_account(&user.username, &name)?;
        user.display_name = name.trim().to_owned();
    }
    user.role = request.role.unwrap_or(user.role);
    user.disabled = request.disabled.unwrap_or(user.disabled);
    let new_password = match request.password {
        Some(password) => {
            check_password_rule(&password)?;
            password_hash = app.passwords.hash(password).await?;
            true
        }
        None => false,
    };
    let stored = user.clone();
    app.store
        .write(move |db| {
            db.update_user(&stored, &password_hash)?;
            if new_password || stored.disabled {
                db.delete_logins(&stored.id, None)?;
            }
            Ok(())
        })
        .await?;
    Ok(Json(user))
}

pub(super) async fn delete(
    State(app): State<Arc<App>>,
    Admin(admin): Admin,
    Path(id): Path<String>,
) -> Result<StatusCode> {
    if id == admin.id {
        return Err(Failure::conflict("You cannot delete your own account."));
    }
    let record = find(&app, id).await?;
    app.sessions.close_owned(&record.user.id).await;
    app.store.write(move |db| db.delete_user(&record.user.id)).await?;
    Ok(StatusCode::NO_CONTENT)
}
