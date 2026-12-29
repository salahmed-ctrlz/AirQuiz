//! What both sockets share.

mod play;
mod teach;

pub(crate) use play::play;
pub(crate) use teach::teach;

use std::time::{Duration, Instant};

use axum::extract::ws::{Message, Utf8Bytes, WebSocket};
use axum::http::{HeaderMap, header};

use crate::error::{Failure, Result};

/// A socket silent for this long is dead; clients ping every 15 seconds.
const SILENCE: Duration = Duration::from_secs(45);
/// A client that cannot take one message in this long is gone.
const SEND_TIMEOUT: Duration = Duration::from_secs(10);

/// Browsers send `Origin` on every upgrade, so requiring it to match `Host`
/// stops other sites from opening sockets with the teacher's cookie.
pub(crate) fn check_origin(headers: &HeaderMap) -> Result<()> {
    let origin = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split_once("://"))
        .map(|(_, host)| host);
    let host = headers.get(header::HOST).and_then(|value| value.to_str().ok());
    match (origin, host) {
        (Some(origin), Some(host)) if origin.eq_ignore_ascii_case(host) => Ok(()),
        _ => Err(Failure::forbidden("This page may not connect here.")),
    }
}

async fn send(socket: &mut WebSocket, text: Utf8Bytes) -> bool {
    matches!(tokio::time::timeout(SEND_TIMEOUT, socket.send(Message::Text(text))).await, Ok(Ok(())))
}

/// A token bucket: large enough for a whole paper of queued answers at once,
/// small enough that a looping script is cut off.
struct RateLimit {
    tokens: f64,
    refilled: Instant,
}

impl RateLimit {
    const BURST: f64 = 600.0;
    const PER_SECOND: f64 = 20.0;

    fn new() -> Self {
        Self { tokens: Self::BURST, refilled: Instant::now() }
    }

    fn allow(&mut self) -> bool {
        let now = Instant::now();
        let gained = now.duration_since(self.refilled).as_secs_f64() * Self::PER_SECOND;
        self.tokens = (self.tokens + gained).min(Self::BURST);
        self.refilled = now;
        self.tokens -= 1.0;
        self.tokens >= 0.0
    }
}
