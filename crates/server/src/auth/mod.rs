//! Teacher sign-in: passwords, login cookies and throttling.

mod accounts;
mod password;
mod throttle;

pub(crate) use accounts::{LOCAL_USERNAME, bootstrap, check_account, check_password_rule, new_user};
pub(crate) use password::Passwords;
pub(crate) use throttle::{Limit, Throttle};

use airquiz_core::Millis;
use airquiz_core::protocol::User;
use axum::http::{HeaderMap, header};

use crate::app::App;
use crate::error::Result;
use crate::ids;

pub(crate) const COOKIE: &str = "airquiz_session";
const LOGIN_DAYS: i64 = 30;
const LOGIN_MS: Millis = LOGIN_DAYS * 24 * 60 * 60 * 1_000;

/// The hash of the login token in the request's cookies.
pub(crate) fn login_hash(headers: &HeaderMap) -> Option<[u8; 32]> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|pair| {
            let (name, value) = pair.trim().split_once('=')?;
            (name == COOKIE).then(|| ids::token_hash(value))
        })
}

pub(crate) async fn signed_in(app: &App, headers: &HeaderMap) -> Result<Option<User>> {
    let Some(hash) = login_hash(headers) else { return Ok(None) };
    let now = app.clock.now();
    Ok(app.store.read(move |db| db.login_user(&hash, now)).await?)
}

/// Creates a login and returns its `Set-Cookie` value.
pub(crate) async fn issue_login(app: &App, user_id: String, secure: bool) -> Result<String> {
    let token = ids::new_token();
    let hash = ids::token_hash(&token);
    let now = app.clock.now();
    app.store
        .write(move |db| {
            db.delete_expired_logins(now)?;
            db.insert_login(&hash, &user_id, now + LOGIN_MS)
        })
        .await?;
    Ok(cookie(&token, LOGIN_MS / 1_000, secure))
}

pub(crate) fn cookie(token: &str, max_age_s: i64, secure: bool) -> String {
    let secure = if secure { "; Secure" } else { "" };
    format!("{COOKIE}={token}; Path=/; Max-Age={max_age_s}; HttpOnly; SameSite=Strict{secure}")
}
