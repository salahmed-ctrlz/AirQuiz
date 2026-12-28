//! `http://airquiz.local`, for people who would rather type a name.

use std::net::{IpAddr, SocketAddr};
use std::time::{Duration, Instant};

use mdns_sd::{DaemonEvent, IfKind, ServiceDaemon, ServiceInfo};

const HOSTNAME: &str = "airquiz.local.";
/// Probing takes about a second, and another round after a name conflict.
const ANNOUNCE_WITHIN: Duration = Duration::from_secs(3);
const GOODBYE_WITHIN: Duration = Duration::from_millis(500);

/// Advertises `airquiz.local` until dropped.
pub struct Advertiser {
    daemon: ServiceDaemon,
    fullname: String,
    hostname: String,
}

impl Advertiser {
    /// Returns once the name is claimed, or `None` if that is not possible.
    /// Blocks for up to three seconds: call it from `spawn_blocking`.
    pub fn start(address: SocketAddr) -> Option<Self> {
        let IpAddr::V4(ip) = address.ip() else {
            return None;
        };
        if ip.is_loopback() || ip.is_unspecified() {
            return None;
        }
        let daemon = ServiceDaemon::new()
            .map_err(|error| tracing::warn!(%error, "mDNS is not available"))
            .ok()?;
        match register(&daemon, ip.into(), address.port()) {
            Ok((fullname, hostname)) => Some(Self { daemon, fullname, hostname }),
            Err(error) => {
                tracing::warn!(%error, "could not advertise airquiz.local");
                // Failing to stop a daemon we are abandoning changes nothing.
                let _ = daemon.shutdown();
                None
            }
        }
    }

    /// `airquiz.local`, or another name if that one is taken on this network.
    pub fn hostname(&self) -> &str {
        &self.hostname
    }
}

impl Drop for Advertiser {
    fn drop(&mut self) {
        // Waiting lets the goodbye packet leave, so phones forget the address.
        if let Ok(done) = self.daemon.unregister(&self.fullname) {
            let _ = done.recv_timeout(GOODBYE_WITHIN);
        }
        if let Ok(stopped) = self.daemon.shutdown() {
            let _ = stopped.recv_timeout(GOODBYE_WITHIN);
        }
    }
}

/// Registers on the shared network only and waits for the claimed name.
fn register(daemon: &ServiceDaemon, ip: IpAddr, port: u16) -> Result<(String, String), String> {
    let fail = |error: mdns_sd::Error| error.to_string();
    daemon.disable_interface(IfKind::All).map_err(fail)?;
    daemon.enable_interface(IfKind::Addr(ip)).map_err(fail)?;
    let events = daemon.monitor().map_err(fail)?;
    let service = ServiceInfo::new("_http._tcp.local.", "AirQuiz", HOSTNAME, ip, port, None)
        .map_err(fail)?;
    let fullname = service.get_fullname().to_owned();
    daemon.register(service).map_err(fail)?;

    let deadline = Instant::now() + ANNOUNCE_WITHIN;
    let mut renamed = None;
    loop {
        let wait = deadline.saturating_duration_since(Instant::now());
        match events.recv_timeout(wait).map_err(|_| "no answer from the network")? {
            DaemonEvent::NameChange(change) if change.new_name.ends_with(".local.") => {
                if change.original.eq_ignore_ascii_case(HOSTNAME) {
                    renamed = Some(change.new_name);
                }
            }
            DaemonEvent::Announce(_, detail) => {
                // "host.local.:interface" once probing is over.
                let announced = detail.split_once(':').map(|(host, _)| host.to_owned());
                let host = renamed
                    .or_else(|| announced.filter(|h| h.ends_with(".local.")))
                    .unwrap_or_else(|| HOSTNAME.to_owned());
                return Ok((fullname, host.trim_end_matches('.').to_owned()));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_and_ipv6_are_not_advertised() {
        assert!(Advertiser::start(SocketAddr::from(([127, 0, 0, 1], 7432))).is_none());
        assert!(Advertiser::start("[::1]:7432".parse().expect("address")).is_none());
    }

    #[test]
    fn an_unusable_network_gives_up_quietly_and_quickly() {
        let started = Instant::now();
        // Reserved for documentation: no adapter has this address.
        assert!(Advertiser::start(SocketAddr::from(([203, 0, 113, 7], 7432))).is_none());
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    /// Needs a real network, and announces on it: run by hand.
    #[test]
    #[ignore = "uses the local network"]
    fn claims_a_name_on_the_recommended_network() {
        let network = crate::interfaces().into_iter().find(|i| i.recommended).expect("a network");
        let address = SocketAddr::new(network.address.parse().expect("IPv4"), 7432);
        let first = Advertiser::start(address).expect("advertised");
        assert!(first.hostname().starts_with("airquiz"), "{}", first.hostname());
        println!("claimed {}", first.hostname());
    }
}
