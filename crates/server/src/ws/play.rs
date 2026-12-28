//! `/ws/play`: one participant's device.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use airquiz_core::protocol::{ByeReason, PlayClientMessage, PlayServerMessage};
use axum::extract::ws::{Message, WebSocket};
use tokio::sync::mpsc;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use super::{RateLimit, SILENCE, send};
use crate::app::App;
use crate::error::Result;
use crate::ids;
use crate::session::{Conn, Handle, OUTBOX, PlayerKey, encode};

const HELLO_TIMEOUT: Duration = Duration::from_secs(10);

static NEXT_CONNECTION: AtomicU64 = AtomicU64::new(1);

pub(super) fn next_connection_id() -> u64 {
    NEXT_CONNECTION.fetch_add(1, Ordering::Relaxed)
}

pub(crate) async fn play(mut socket: WebSocket, app: Arc<App>, closing: CancellationToken) {
    let Some(token) = hello(&mut socket).await else { return };
    let token_hash = ids::token_hash(&token);
    let room = match find_room(&app, token_hash).await {
        Ok(Some(room)) => room,
        Ok(None) => {
            let bye = PlayServerMessage::Bye { reason: ByeReason::UnknownToken };
            send(&mut socket, encode(&bye)).await;
            return;
        }
        // Closing without a reason makes the device retry and keep its token.
        Err(failure) => {
            tracing::warn!(message = failure.0.message, "could not look up a participant");
            return;
        }
    };
    let key = PlayerKey { token_hash, conn_id: next_connection_id() };
    let (tx, outbox) = mpsc::channel(OUTBOX);
    let conn = Conn { id: key.conn_id, tx };
    room.tell(move |room| room.connect(token_hash, conn)).await;
    tokio::select! {
        () = relay(socket, &room, key, outbox) => {}
        () = closing.cancelled() => {}
    }
    room.tell(move |room| room.disconnect(key)).await;
}

async fn hello(socket: &mut WebSocket) -> Option<String> {
    let message = timeout(HELLO_TIMEOUT, socket.recv()).await.ok()??.ok()?;
    match serde_json::from_str(message.to_text().ok()?) {
        Ok(PlayClientMessage::Hello { token }) => Some(token),
        _ => None,
    }
}

async fn find_room(app: &App, token_hash: [u8; 32]) -> Result<Option<Handle>> {
    match app.store.read(move |db| db.session_id_by_token(&token_hash)).await? {
        Some(session_id) => app.sessions.get(&session_id).await,
        None => Ok(None),
    }
}

/// Passes messages both ways until either side gives up.
async fn relay(
    mut socket: WebSocket,
    room: &Handle,
    key: PlayerKey,
    mut outbox: mpsc::Receiver<axum::extract::ws::Utf8Bytes>,
) {
    let mut limit = RateLimit::new();
    let silence = tokio::time::sleep(SILENCE);
    tokio::pin!(silence);
    loop {
        tokio::select! {
            queued = outbox.recv() => match queued {
                Some(text) => {
                    if !send(&mut socket, text).await {
                        return;
                    }
                }
                // The room let go of this socket.
                None => {
                    let _ = socket.send(Message::Close(None)).await;
                    return;
                }
            },
            received = socket.recv() => {
                let Some(Ok(message)) = received else { return };
                silence.as_mut().reset(tokio::time::Instant::now() + SILENCE);
                if matches!(message, Message::Close(_)) || !limit.allow() {
                    return;
                }
                let Message::Text(text) = message else { continue };
                // Anything unreadable is ignored: it can only be a broken client.
                if let Ok(message) = serde_json::from_str::<PlayClientMessage>(&text) {
                    room.tell(move |room| room.receive(key, message)).await;
                }
            }
            () = &mut silence => return,
        }
    }
}
