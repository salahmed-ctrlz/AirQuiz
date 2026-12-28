//! Local mode: opening the server to the class on one network, and keeping it
//! there while adapters come and go.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;
use std::time::Duration;

use airquiz_core::protocol::{NetworkInterface, NetworkStatus, ServerMode, SharingState};
use airquiz_net::Advertiser;
use tokio::sync::Mutex;
use tokio_util::sync::DropGuard;

use crate::app::App;
use crate::error::{Failure, Result};
use crate::listener::{self, SeenDevices, Via};

const POLL: Duration = Duration::from_secs(5);
const LAST_INTERFACE: &str = "last_interface";
const LAST_PORT: &str = "last_port";

#[derive(Default)]
pub(crate) struct Sharing {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// The interface the teacher chose, kept while its network is away.
    wanted: Option<String>,
    active: Option<Active>,
    interfaces: Vec<NetworkInterface>,
}

struct Active {
    interface_id: String,
    label: String,
    address: IpAddr,
    port: u16,
    advertiser: Option<Advertiser>,
    seen: SeenDevices,
    /// Closes the listener and its connections when this is dropped.
    _listener: DropGuard,
}

impl State {
    fn status(&self, app: &App) -> NetworkStatus {
        if app.config.mode == ServerMode::Hosted {
            return NetworkStatus {
                can_share: false,
                interfaces: Vec::new(),
                sharing: None,
                public_url: app.config.public_url.clone(),
                lost: false,
            };
        }
        let sharing = self.active.as_ref().map(|active| {
            let seen = active.seen.lock().unwrap_or_else(PoisonError::into_inner).len();
            SharingState {
                interface_id: active.interface_id.clone(),
                label: active.label.clone(),
                address: active.address.to_string(),
                port: active.port,
                url: airquiz_net::url(&host_of(active.address), active.port),
                friendly_url: active.advertiser.as_ref().map(|a| airquiz_net::url(a.hostname(), active.port)),
                devices_seen: seen as u32,
            }
        });
        NetworkStatus {
            can_share: true,
            interfaces: self.interfaces.clone(),
            sharing,
            public_url: None,
            lost: self.wanted.is_some() && self.active.is_none(),
        }
    }
}

fn host_of(address: IpAddr) -> String {
    match address {
        IpAddr::V4(address) => address.to_string(),
        IpAddr::V6(address) => format!("[{address}]"),
    }
}

async fn list_interfaces() -> Result<Vec<NetworkInterface>> {
    tokio::task::spawn_blocking(airquiz_net::interfaces).await.map_err(Failure::internal)
}

impl App {
    pub async fn network_status(&self) -> Result<NetworkStatus> {
        let local = self.config.mode == ServerMode::Local;
        let interfaces = if local { list_interfaces().await? } else { Vec::new() };
        let mut state = self.sharing.state.lock().await;
        state.interfaces = interfaces;
        Ok(state.status(self))
    }

    pub async fn share(self: &Arc<Self>, interface_id: String) -> Result<NetworkStatus> {
        if self.config.mode != ServerMode::Local {
            return Err(Failure::forbidden("A hosted server is already reachable."));
        }
        let interfaces = list_interfaces().await?;
        let mut state = self.sharing.state.lock().await;
        let chosen = interfaces.iter().find(|i| i.id == interface_id).cloned().ok_or_else(unavailable)?;
        state.interfaces = interfaces;
        // Close first, so that the same port is free again.
        state.active = None;
        state.wanted = None;
        match self.open(&chosen).await {
            Ok(active) => state.active = Some(active),
            Err(failure) => {
                self.publish(&state);
                return Err(failure);
            }
        }
        state.wanted = Some(chosen.id.clone());
        let status = self.publish(&state);
        let port = state.active.as_ref().map(|a| a.port.to_string()).unwrap_or_default();
        self.store
            .write(move |db| {
                db.set_meta(LAST_INTERFACE, &chosen.id)?;
                db.set_meta(LAST_PORT, &port)
            })
            .await?;
        Ok(status)
    }

    pub async fn stop_sharing(&self) -> NetworkStatus {
        let mut state = self.sharing.state.lock().await;
        state.wanted = None;
        state.active = None;
        self.publish(&state)
    }

    /// Shares again on the network used last time, if it is there.
    pub async fn share_again(self: &Arc<Self>) -> Result<()> {
        let last = self.store.read(|db| db.meta(LAST_INTERFACE)).await?;
        if let Some(interface_id) = last {
            self.share(interface_id).await?;
        }
        Ok(())
    }

    async fn open(self: &Arc<Self>, interface: &NetworkInterface) -> Result<Active> {
        let address: IpAddr = interface.address.parse().map_err(Failure::internal)?;
        let preferred = self.store.read(|db| db.meta(LAST_PORT)).await?;
        let listener =
            airquiz_net::bind(address, preferred.and_then(|p| p.parse().ok())).await.map_err(|error| {
                tracing::warn!(%error, "could not listen on the chosen network");
                unavailable()
            })?;
        let bound: SocketAddr = listener.local_addr().map_err(Failure::internal)?;
        let stop = self.quit.child_token();
        let seen = SeenDevices::default();
        tokio::spawn(listener::serve(
            listener,
            crate::http::router(self.clone()),
            Via::Shared,
            stop.clone(),
            Some(seen.clone()),
        ));
        let advertiser =
            tokio::task::spawn_blocking(move || Advertiser::start(bound)).await.map_err(Failure::internal)?;
        Ok(Active {
            interface_id: interface.id.clone(),
            label: interface.label.clone(),
            address,
            port: bound.port(),
            advertiser,
            seen,
            _listener: stop.drop_guard(),
        })
    }

    fn publish(&self, state: &State) -> NetworkStatus {
        // A network that dropped out still counts: the class is waiting for it.
        self.activity.set_shared(state.wanted.is_some());
        let status = state.status(self);
        self.network.send_if_modified(|last| {
            let changed = last.as_ref() != Some(&status);
            *last = Some(status.clone());
            changed
        });
        status
    }

    /// Watches the networks while anyone could care, rebinding when the shared
    /// one goes and comes back.
    pub async fn watch_networks(self: Arc<Self>) {
        let mut ticks = tokio::time::interval(POLL);
        loop {
            tokio::select! {
                () = self.quit.cancelled() => return,
                _ = ticks.tick() => {}
            }
            let watched = self.teachers_connected.load(Ordering::Relaxed) > 0
                || self.sharing.state.lock().await.wanted.is_some();
            if watched && let Err(error) = self.follow_networks().await {
                tracing::warn!(message = error.0.message, "could not check the networks");
            }
        }
    }

    async fn follow_networks(self: &Arc<Self>) -> Result<()> {
        let interfaces = list_interfaces().await?;
        let mut state = self.sharing.state.lock().await;
        state.interfaces = interfaces;
        let gone = state
            .active
            .as_ref()
            .is_some_and(|active| !state.interfaces.iter().any(|i| i.address == active.address.to_string()));
        if gone {
            state.active = None;
        }
        if state.active.is_none() {
            let back = state
                .wanted
                .as_ref()
                .and_then(|id| state.interfaces.iter().find(|i| &i.id == id && i.usable))
                .cloned();
            if let Some(interface) = back {
                match self.open(&interface).await {
                    Ok(active) => state.active = Some(active),
                    Err(failure) => {
                        tracing::warn!(message = failure.0.message, "could not share again");
                    }
                }
            }
        }
        self.publish(&state);
        Ok(())
    }
}

fn unavailable() -> Failure {
    Failure::new(
        airquiz_core::protocol::ErrorCode::NetworkUnavailable,
        "That network is not available. Choose another.",
    )
}
