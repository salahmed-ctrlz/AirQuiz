//! State shared by every request.

use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};

use airquiz_core::protocol::NetworkStatus;
use airquiz_store::Store;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use crate::Config;
use crate::activity::Activity;
use crate::auth::{Passwords, Throttle};
use crate::clock::Clock;
use crate::session::Sessions;
use crate::sharing::Sharing;

pub(crate) struct App {
    pub config: Config,
    pub store: Store,
    pub clock: Clock,
    pub sessions: Arc<Sessions>,
    pub activity: Arc<Activity>,
    pub passwords: Passwords,
    pub throttle: Throttle,
    /// Hash of the token that creates the first account on a hosted server.
    pub setup_token: Mutex<Option<[u8; 32]>>,
    pub sharing: Sharing,
    /// The latest network status, pushed to teacher sockets when it changes.
    pub network: watch::Sender<Option<NetworkStatus>>,
    pub teachers_connected: AtomicUsize,
    /// Cancelled when the teacher quits or the server is shut down.
    pub quit: CancellationToken,
    /// Backups and restores share temporary files, so only one runs at a time.
    pub maintenance: tokio::sync::Mutex<()>,
}
