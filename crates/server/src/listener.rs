//! Accepts connections. Each listener can be closed on its own, which also ends
//! the connections that came through it, WebSockets included.

use std::collections::HashSet;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::Router;
use axum::http::Request;
use hyper::body::Incoming;
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use hyper_util::server::conn::auto::Builder;
use hyper_util::service::TowerToHyperService;
use tokio::net::{TcpListener, TcpStream};
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;

/// A client that has not finished its request headers by now is dropped.
const HEADER_TIMEOUT: Duration = Duration::from_secs(15);
const DRAIN: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Via {
    Main,
    /// The address shared with the class. Never counts as this computer.
    Shared,
}

/// Attached to every request.
#[derive(Clone)]
pub(crate) struct ConnInfo {
    pub peer: SocketAddr,
    pub via: Via,
    /// Cancelled when the listener closes; WebSockets watch it.
    pub closing: CancellationToken,
}

pub(crate) type SeenDevices = Arc<Mutex<HashSet<IpAddr>>>;

pub(crate) async fn serve(
    listener: TcpListener,
    router: Router,
    via: Via,
    stop: CancellationToken,
    seen: Option<SeenDevices>,
) {
    loop {
        let accepted = tokio::select! {
            () = stop.cancelled() => return,
            accepted = listener.accept() => accepted,
        };
        match accepted {
            Ok((stream, peer)) => {
                let own = listener.local_addr().is_ok_and(|local| local.ip() == peer.ip());
                if let Some(seen) = seen.as_ref().filter(|_| !own) {
                    seen.lock().unwrap_or_else(PoisonError::into_inner).insert(peer.ip());
                }
                let info = ConnInfo { peer, via, closing: stop.clone() };
                tokio::spawn(connection(stream, router.clone(), info));
            }
            Err(error) => {
                // Usually out of file handles: wait instead of spinning.
                tracing::warn!(%error, "could not accept a connection");
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    }
}

async fn connection(stream: TcpStream, router: Router, info: ConnInfo) {
    let _ = stream.set_nodelay(true);
    let stop = info.closing.clone();
    let service = router.map_request(move |mut request: Request<Incoming>| {
        request.extensions_mut().insert(info.clone());
        request
    });
    let mut builder = Builder::new(TokioExecutor::new());
    builder.http1().timer(TokioTimer::new()).header_read_timeout(HEADER_TIMEOUT);
    let serving =
        builder.serve_connection_with_upgrades(TokioIo::new(stream), TowerToHyperService::new(service));
    tokio::pin!(serving);
    // Errors here are clients going away, which is routine.
    tokio::select! {
        _ = serving.as_mut() => {}
        () = stop.cancelled() => {
            serving.as_mut().graceful_shutdown();
            let _ = tokio::time::timeout(DRAIN, serving).await;
        }
    }
}
