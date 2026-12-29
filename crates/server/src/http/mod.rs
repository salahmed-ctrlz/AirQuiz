//! Routes and the rules that apply to all of them.

mod assets;
mod auth;
mod join;
mod media;
mod quizzes;
mod request;
mod sessions;
mod system;
mod transfer;
mod users;

pub(crate) use assets::warm_assets;

use std::sync::Arc;

use axum::Router;
use axum::extract::{DefaultBodyLimit, Request};
use axum::http::{HeaderName, HeaderValue, Method, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};

use crate::app::App;
use crate::error::Failure;

const BODY_LIMIT: usize = 256 * 1024;
const QUIZ_LIMIT: usize = 4 * 1024 * 1024;
const IMAGE_LIMIT: usize = 5 * 1024 * 1024;
const IMPORT_LIMIT: usize = 32 * 1024 * 1024;

const SECURITY_HEADERS: [(HeaderName, &str); 4] = [
    (
        header::CONTENT_SECURITY_POLICY,
        "default-src 'self'; img-src 'self' blob: data:; style-src 'self' 'unsafe-inline'; \
         connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'; \
         object-src 'none'",
    ),
    (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (header::REFERRER_POLICY, "no-referrer"),
    (header::X_FRAME_OPTIONS, "DENY"),
];

pub(crate) fn router(app: Arc<App>) -> Router {
    let quizzes = Router::new()
        .route("/api/quizzes", get(quizzes::list).post(quizzes::create))
        .route("/api/quizzes/{id}", get(quizzes::read).put(quizzes::update).delete(quizzes::delete))
        .layer(DefaultBodyLimit::max(QUIZ_LIMIT));
    let uploads =
        Router::new().route("/api/media", post(media::upload)).layer(DefaultBodyLimit::max(IMAGE_LIMIT));
    let imports = Router::new()
        .route("/api/quizzes/import", post(transfer::import))
        .layer(DefaultBodyLimit::max(IMPORT_LIMIT));
    // The backup is streamed to disk and limited there.
    let restore =
        Router::new().route("/api/restore", post(system::restore)).layer(DefaultBodyLimit::disable());

    Router::new()
        .route("/api/health", get(system::health))
        .route("/api/auth/status", get(auth::status))
        .route("/api/auth/local", post(auth::local))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/setup", post(auth::setup))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/auth/password", post(auth::change_password))
        .route("/api/users", get(users::list).post(users::create))
        .route("/api/users/{id}", patch(users::update).delete(users::delete))
        .route("/api/quizzes/{id}/duplicate", post(quizzes::duplicate))
        .route("/api/quizzes/{id}/export", get(transfer::export))
        .route("/media/{id}", get(media::serve))
        .route("/api/sessions", get(sessions::list).post(sessions::create))
        .route("/api/sessions/{id}", get(sessions::read).delete(sessions::delete))
        .route("/api/sessions/{id}/settings", patch(sessions::change_settings))
        .route("/api/sessions/{id}/actions", post(sessions::action))
        .route("/api/sessions/{id}/participants/{pid}/actions", post(sessions::participant_action))
        .route("/api/sessions/{id}/grades", put(sessions::grade))
        .route("/api/sessions/{id}/report", get(sessions::report))
        .route("/api/sessions/{id}/export", get(sessions::export))
        .route("/api/network", get(system::network))
        .route("/api/network/share", post(system::share).delete(system::stop_sharing))
        .route("/api/qr.svg", get(system::qr))
        .route("/api/settings", get(system::settings).put(system::save_settings))
        .route("/api/backup", get(system::backup))
        .route("/api/quit", post(system::quit))
        .route("/api/join/{code}", get(join::info).post(join::join))
        .route("/ws/play", get(join::play_socket))
        .route("/ws/teach", get(sessions::teach_socket))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .merge(quizzes)
        .merge(uploads)
        .merge(imports)
        .merge(restore)
        .fallback(assets::serve)
        .method_not_allowed_fallback(|| async { Failure::bad_request("Method not allowed.") })
        .layer(middleware::from_fn(guard))
        .with_state(app)
}

/// Refuses cross-site writes and adds the security headers.
async fn guard(request: Request, next: Next) -> Response {
    let path = request.uri().path();
    let api = path.starts_with("/api/");
    let safe = matches!(*request.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    // Joining carries no cookie, so there is no sign-in for another site to abuse.
    let needs_header = api && !safe && !path.starts_with("/api/join/");
    let forged = needs_header && request.headers().get("x-airquiz").is_none_or(|v| v != "1");

    let mut response = if forged {
        Failure::forbidden("The X-AirQuiz header is missing.").into_response()
    } else {
        next.run(request).await
    };
    let headers = response.headers_mut();
    for (name, value) in SECURITY_HEADERS {
        headers.insert(name, HeaderValue::from_static(value));
    }
    if api {
        headers.entry(header::CACHE_CONTROL).or_insert(HeaderValue::from_static("no-store"));
    }
    response
}
