use airquiz_core::protocol::{ApiError, ErrorCode, Issue};
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// An error on its way to the client.
#[derive(Debug, Clone)]
pub(crate) struct Failure(pub ApiError);

pub(crate) type Result<T> = std::result::Result<T, Failure>;

impl Failure {
    pub fn new(code: ErrorCode, message: &str) -> Self {
        Self(ApiError { code, message: message.to_owned(), issues: Vec::new() })
    }

    pub fn invalid(issues: Vec<Issue>) -> Self {
        let mut failure = Self::new(ErrorCode::Invalid, "Some fields are not valid.");
        failure.0.issues = issues;
        failure
    }

    pub fn not_found() -> Self {
        Self::new(ErrorCode::NotFound, "Not found.")
    }

    pub fn unauthorized() -> Self {
        Self::new(ErrorCode::Unauthorized, "Sign in first.")
    }

    pub fn forbidden(message: &str) -> Self {
        Self::new(ErrorCode::Forbidden, message)
    }

    pub fn conflict(message: &str) -> Self {
        Self::new(ErrorCode::Conflict, message)
    }

    pub fn bad_request(message: &str) -> Self {
        Self::new(ErrorCode::BadRequest, message)
    }

    /// Logs the cause and tells the client nothing about it.
    pub fn internal(cause: impl std::fmt::Display) -> Self {
        tracing::error!(%cause, "request failed");
        Self::new(ErrorCode::Internal, "Something went wrong. Try again.")
    }

    fn status(&self) -> StatusCode {
        match self.0.code {
            ErrorCode::BadRequest => StatusCode::BAD_REQUEST,
            ErrorCode::Invalid => StatusCode::UNPROCESSABLE_ENTITY,
            ErrorCode::Unauthorized => StatusCode::UNAUTHORIZED,
            ErrorCode::Forbidden | ErrorCode::ApprovalNeeded | ErrorCode::ApprovalDenied => {
                StatusCode::FORBIDDEN
            }
            ErrorCode::NotFound => StatusCode::NOT_FOUND,
            ErrorCode::Conflict
            | ErrorCode::SessionFull
            | ErrorCode::SessionLocked
            | ErrorCode::NameTaken => StatusCode::CONFLICT,
            ErrorCode::SessionEnded => StatusCode::GONE,
            ErrorCode::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            ErrorCode::UnsupportedImage => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            ErrorCode::TooManyAttempts => StatusCode::TOO_MANY_REQUESTS,
            ErrorCode::NetworkUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            ErrorCode::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (self.status(), Json(self.0)).into_response()
    }
}

impl From<airquiz_store::Error> for Failure {
    fn from(error: airquiz_store::Error) -> Self {
        match error {
            airquiz_store::Error::NotFound => Self::not_found(),
            airquiz_store::Error::Conflict => Self::conflict("That was changed or already exists."),
            other => Self::internal(other),
        }
    }
}
