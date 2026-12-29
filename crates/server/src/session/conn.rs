use axum::extract::ws::Utf8Bytes;
use serde::Serialize;
use tokio::sync::mpsc;

/// Messages a socket may fall behind by before it is dropped.
pub(crate) const OUTBOX: usize = 64;

/// The sending half of one socket. Dropping it closes the socket once the
/// queued messages have gone out.
pub(crate) struct Conn {
    pub id: u64,
    pub tx: mpsc::Sender<Utf8Bytes>,
}

pub(crate) fn encode<T: Serialize>(message: &T) -> Utf8Bytes {
    match serde_json::to_string(message) {
        Ok(text) => text.into(),
        // Protocol types have string keys only, so this cannot be reached.
        Err(error) => {
            tracing::error!(%error, "could not encode a message");
            Utf8Bytes::from_static("{}")
        }
    }
}

impl Conn {
    /// False when the socket is gone or too slow. Never waits.
    pub fn send_raw(&self, text: Utf8Bytes) -> bool {
        self.tx.try_send(text).is_ok()
    }

    pub fn send<T: Serialize>(&self, message: &T) -> bool {
        self.send_raw(encode(message))
    }
}
