//! The AirQuiz server, embedded by both the desktop app and the command line.

mod activity;
mod app;
mod auth;
mod clock;
mod error;
mod http;
mod ids;
mod listener;
mod session;
mod sharing;
mod ws;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use airquiz_core::protocol::ServerMode;
use airquiz_store::Store;
use tokio::net::TcpListener;
use tokio::sync::{Mutex as AsyncMutex, watch};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::activity::Activity;
use crate::app::App;
use crate::clock::Clock;
use crate::listener::Via;

#[derive(Debug, Clone)]
pub struct Config {
    pub mode: ServerMode,
    pub data_dir: PathBuf,
    /// Local mode: loopback address for the teacher. Hosted mode: public bind address.
    pub listen: SocketAddr,
    /// Hosted mode: the address people use, e.g. `https://quiz.example.org`.
    pub public_url: Option<String>,
    /// Hosted mode: trust `X-Forwarded-For` and `X-Forwarded-Proto` from the proxy.
    pub trust_proxy: bool,
}

/// A running server. Dropping it does not stop it; call `shutdown`.
pub struct RunningServer {
    pub address: SocketAddr,
    app: Arc<App>,
    listener: AsyncMutex<Option<JoinHandle<()>>>,
}

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("could not open the data folder: {0}")]
    Data(String),
    #[error("could not listen on {0}: {1}")]
    Listen(SocketAddr, std::io::Error),
}

fn data_error(error: impl std::fmt::Display) -> StartError {
    StartError::Data(error.to_string())
}

/// Blocking work of a start: the database, the image clean-up and the decoy
/// password hash.
fn open(data_dir: &std::path::Path) -> Result<(Store, auth::Passwords), StartError> {
    let store = Store::open(data_dir).map_err(data_error)?;
    if let Err(error) = store.remove_unused_media(SystemTime::now()) {
        tracing::warn!(%error, "could not clean up unused images");
    }
    let passwords = auth::Passwords::new().map_err(|error| data_error(error.0.message))?;
    http::warm_assets();
    Ok((store, passwords))
}

pub async fn start(config: Config) -> Result<RunningServer, StartError> {
    let data_dir = config.data_dir.clone();
    let (store, passwords) =
        tokio::task::spawn_blocking(move || open(&data_dir)).await.map_err(data_error)??;
    let clock = Clock::new();
    let setup_token = auth::bootstrap(&store, &passwords, config.mode, clock.now())
        .await
        .map_err(|error| data_error(error.0.message))?;

    let listener =
        TcpListener::bind(config.listen).await.map_err(|error| StartError::Listen(config.listen, error))?;
    let address = listener.local_addr().map_err(|error| StartError::Listen(config.listen, error))?;

    let activity = Arc::new(Activity::default());
    let app = Arc::new(App {
        sessions: session::Sessions::new(store.clone(), clock.clone(), activity.clone()),
        activity,
        config,
        store,
        clock,
        passwords,
        throttle: Default::default(),
        setup_token: Mutex::new(setup_token),
        sharing: Default::default(),
        network: watch::Sender::new(None),
        teachers_connected: AtomicUsize::new(0),
        quit: CancellationToken::new(),
        maintenance: Default::default(),
    });
    app.sessions.resume().await.map_err(|error| data_error(error.0.message))?;

    let serving =
        tokio::spawn(listener::serve(listener, http::router(app.clone()), Via::Main, app.quit.clone(), None));
    if app.config.mode == ServerMode::Local {
        tokio::spawn(app.clone().watch_networks());
        // Advertising can take seconds; the window should not wait for it.
        let app = app.clone();
        tokio::spawn(async move { share_on_launch(&app).await });
    }
    tracing::info!(%address, "AirQuiz is listening");
    Ok(RunningServer { address, app, listener: AsyncMutex::new(Some(serving)) })
}

/// Failing to share must not stop the teacher from opening the program.
async fn share_on_launch(app: &Arc<App>) {
    let wanted = app
        .store
        .read(|db| {
            let owner = db.user_by_name(auth::LOCAL_USERNAME)?;
            Ok(match owner {
                Some(owner) => db.settings(&owner.user.id)?.share_on_launch,
                None => false,
            })
        })
        .await;
    if matches!(wanted, Ok(true))
        && let Err(error) = app.share_again().await
    {
        tracing::warn!(message = error.0.message, "could not share on launch");
    }
}

impl RunningServer {
    /// Resolves when the teacher chooses Quit or `shutdown` is called.
    pub async fn stopped(&self) {
        self.app.quit.cancelled().await;
    }

    /// True while the server is shared with a class or any session is running or
    /// paused. Never blocks.
    pub fn is_busy(&self) -> bool {
        self.app.activity.is_busy()
    }

    /// Stops listening, disconnects everyone and finishes every pending write.
    /// Safe to call after `stopped` has resolved, and more than once.
    pub async fn shutdown(&self) {
        self.app.quit.cancel();
        self.app.stop_sharing().await;
        if let Some(listener) = self.listener.lock().await.take()
            && listener.await.is_err()
        {
            tracing::warn!("the listener did not stop cleanly");
        }
        self.app.sessions.suspend_all().await;
        if let Err(error) = self.app.store.write(|_| Ok(())).await {
            tracing::error!(%error, "could not finish saving");
        }
    }

    /// For tests: makes deadlines arrive without waiting for them.
    #[doc(hidden)]
    pub fn advance_clock(&self, by: Duration) {
        self.app.clock.advance(by);
    }
}
