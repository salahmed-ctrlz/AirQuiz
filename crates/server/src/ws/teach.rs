//! `/ws/teach`: the teacher's browser.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use airquiz_core::protocol::{TeachClientMessage, TeachServerMessage, User};
use axum::extract::ws::{Message, Utf8Bytes, WebSocket};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use super::play::next_connection_id;
use super::{RateLimit, SILENCE, send};
use crate::app::App;
use crate::session::{Conn, Handle, OUTBOX, encode};

struct Feed {
    room: Handle,
    conn_id: u64,
    inbox: mpsc::Receiver<Utf8Bytes>,
}

/// Counts connected teachers, which decides whether networks are polled.
struct Presence(Arc<App>);

impl Presence {
    fn new(app: Arc<App>) -> Self {
        app.teachers_connected.fetch_add(1, Ordering::Relaxed);
        Self(app)
    }
}

impl Drop for Presence {
    fn drop(&mut self) {
        self.0.teachers_connected.fetch_sub(1, Ordering::Relaxed);
    }
}

pub(crate) async fn teach(
    socket: WebSocket,
    app: Arc<App>,
    user: User,
    login: [u8; 32],
    closing: CancellationToken,
) {
    let _presence = Presence::new(app.clone());
    let mut feed = None;
    tokio::select! {
        () = relay(socket, &app, &user, login, &mut feed) => {}
        () = closing.cancelled() => {}
    }
    stop_watching(&mut feed).await;
}

async fn stop_watching(feed: &mut Option<Feed>) {
    if let Some(Feed { room, conn_id, .. }) = feed.take() {
        room.tell(move |room| room.unwatch(conn_id)).await;
    }
}

async fn next_update(feed: &mut Option<Feed>) -> Option<Utf8Bytes> {
    match feed {
        Some(feed) => feed.inbox.recv().await,
        None => std::future::pending().await,
    }
}

async fn relay(mut socket: WebSocket, app: &App, user: &User, login: [u8; 32], feed: &mut Option<Feed>) {
    let mut network = app.network.subscribe();
    network.mark_changed();
    let mut limit = RateLimit::new();
    let gone = encode(&TeachServerMessage::Gone);
    let silence = tokio::time::sleep(SILENCE);
    tokio::pin!(silence);
    loop {
        let out = tokio::select! {
            update = next_update(feed) => match update {
                Some(text) => {
                    if text == gone {
                        *feed = None;
                    }
                    Some(text)
                }
                // Dropped for falling behind: reconnecting gets a fresh snapshot.
                None => return,
            },
            Ok(()) = network.changed() => network
                .borrow_and_update()
                .clone()
                .map(|status| encode(&TeachServerMessage::Network { status })),
            received = socket.recv() => {
                let Some(Ok(message)) = received else { return };
                silence.as_mut().reset(tokio::time::Instant::now() + SILENCE);
                if matches!(message, Message::Close(_)) || !limit.allow() {
                    return;
                }
                let Message::Text(text) = message else { continue };
                match serde_json::from_str(&text) {
                    Ok(TeachClientMessage::Watch { session_id }) => {
                        stop_watching(feed).await;
                        *feed = watch(app, user, &session_id).await;
                        feed.is_none().then(|| gone.clone())
                    }
                    Ok(TeachClientMessage::Unwatch) => {
                        stop_watching(feed).await;
                        None
                    }
                    Ok(TeachClientMessage::Ping) => {
                        // A sign-out or a disabled account closes the socket too.
                        let now = app.clock.now();
                        let valid = app.store.read(move |db| db.login_user(&login, now)).await;
                        if !matches!(valid, Ok(Some(_))) {
                            return;
                        }
                        Some(encode(&TeachServerMessage::Pong { server_time: now }))
                    }
                    Err(_) => None,
                }
            }
            () = &mut silence => return,
        };
        if let Some(text) = out
            && !send(&mut socket, text).await
        {
            return;
        }
    }
}

async fn watch(app: &App, user: &User, session_id: &str) -> Option<Feed> {
    let room = app.sessions.get(session_id).await.ok()??;
    if room.owner_id() != user.id {
        return None;
    }
    let conn_id = next_connection_id();
    let (tx, inbox) = mpsc::channel(OUTBOX);
    room.tell(move |room| room.watch(Conn { id: conn_id, tx })).await;
    Some(Feed { room, conn_id, inbox })
}
