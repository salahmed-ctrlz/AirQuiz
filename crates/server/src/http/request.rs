//! What handlers take out of a request.

use std::net::IpAddr;
use std::sync::Arc;

use airquiz_core::protocol::{ServerMode, User, UserRole};
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, FromRequestParts, Request};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, header};
use serde::de::DeserializeOwned;
use tokio_util::sync::CancellationToken;

use crate::app::App;
use crate::error::{Failure, Result};
use crate::listener::{ConnInfo, Via};

/// A JSON body, with errors in the API's own shape.
pub(super) struct Body<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for Body<T> {
    type Rejection = Failure;

    async fn from_request(request: Request, state: &S) -> Result<Self> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(rejected(&rejection)),
        }
    }
}

fn rejected(rejection: &JsonRejection) -> Failure {
    if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
        Failure::new(airquiz_core::protocol::ErrorCode::TooLarge, "The request is too large.")
    } else {
        Failure::bad_request("The request body is not valid.")
    }
}

/// Who is on the other end of the connection.
pub(super) struct Client {
    pub address: IpAddr,
    /// The person at the computer the server runs on (local mode).
    pub at_this_computer: bool,
    pub secure: bool,
    pub closing: CancellationToken,
}

impl FromRequestParts<Arc<App>> for Client {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, app: &Arc<App>) -> Result<Self> {
        let info = parts
            .extensions
            .get::<ConnInfo>()
            .ok_or_else(|| Failure::internal("a request without connection details"))?;
        let config = &app.config;
        let forwarded = |name: &str| parts.headers.get(name).and_then(|value| value.to_str().ok());
        // The proxy appends the address it saw, so only the last one is its word.
        let address = config
            .trust_proxy
            .then(|| forwarded("x-forwarded-for")?.rsplit(',').next()?.trim().parse().ok())
            .flatten()
            .unwrap_or_else(|| info.peer.ip());
        let secure = config.public_url.as_deref().is_some_and(|url| url.starts_with("https://"))
            || (config.trust_proxy && forwarded("x-forwarded-proto") == Some("https"));
        let at_this_computer = config.mode == ServerMode::Local
            && info.via == Via::Main
            && info.peer.ip().is_loopback()
            && is_loopback_host(&parts.headers)
            && !is_forwarded(&parts.headers);
        Ok(Self { address, at_this_computer, secure, closing: info.closing.clone() })
    }
}

/// A rebound DNS name reaches loopback too, but it arrives with its own `Host`.
fn is_loopback_host(headers: &HeaderMap) -> bool {
    let Some(host) = headers.get(header::HOST).and_then(|value| value.to_str().ok()) else {
        return false;
    };
    let name = match host.rsplit_once(':') {
        Some((name, port)) if port.parse::<u16>().is_ok() => name,
        _ => host,
    };
    matches!(name.to_ascii_lowercase().as_str(), "localhost" | "127.0.0.1" | "[::1]")
}

fn is_forwarded(headers: &HeaderMap) -> bool {
    ["forwarded", "x-forwarded-for", "x-forwarded-host", "x-forwarded-proto", "x-real-ip"]
        .iter()
        .any(|name| headers.contains_key(*name))
}

/// A signed-in teacher.
pub(super) struct Teacher(pub User);

impl FromRequestParts<Arc<App>> for Teacher {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, app: &Arc<App>) -> Result<Self> {
        crate::auth::signed_in(app, &parts.headers).await?.map(Self).ok_or_else(Failure::unauthorized)
    }
}

/// An administrator of a hosted server.
pub(super) struct Admin(pub User);

impl FromRequestParts<Arc<App>> for Admin {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, app: &Arc<App>) -> Result<Self> {
        let Teacher(user) = Teacher::from_request_parts(parts, app).await?;
        if app.config.mode == ServerMode::Hosted && user.role == UserRole::Admin {
            Ok(Self(user))
        } else {
            Err(Failure::forbidden("Only an administrator of a hosted server can do this."))
        }
    }
}
