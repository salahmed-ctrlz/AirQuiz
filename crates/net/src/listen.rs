//! Opens the port students connect to.

use std::io;
use std::net::{IpAddr, SocketAddr};

use tokio::net::TcpListener;

/// Binds the sharing port on `address`: 80 if free, else 8000 to 8019.
/// `preferred` is tried first when given.
pub async fn bind(address: IpAddr, preferred: Option<u16>) -> io::Result<TcpListener> {
    let ports = preferred.into_iter().chain([80]).chain(8000..=8019);
    let mut last = io::Error::from(io::ErrorKind::AddrInUse);
    for port in ports {
        match TcpListener::bind(SocketAddr::new(address, port)).await {
            Ok(listener) => return Ok(listener),
            // The network went away: no other port will do better.
            Err(error) if error.kind() == io::ErrorKind::AddrNotAvailable => return Err(error),
            Err(error) => {
                tracing::debug!(port, %error, "port not available");
                last = error;
            }
        }
    }
    Err(last)
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    const LOCAL: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

    #[tokio::test]
    async fn the_preferred_port_is_used_and_skipped_when_taken() {
        let first = bind(LOCAL, Some(7431)).await.expect("free port");
        assert_eq!(first.local_addr().expect("bound").port(), 7431);
        let second = bind(LOCAL, Some(7431)).await.expect("a fallback port");
        let port = second.local_addr().expect("bound").port();
        assert!(port == 80 || (8000..=8019).contains(&port), "{port}");
    }

    #[tokio::test]
    async fn an_address_this_computer_does_not_have_fails_at_once() {
        // Reserved for documentation, never assigned.
        let error = bind(Ipv4Addr::new(203, 0, 113, 7).into(), None).await.expect_err("not ours");
        assert_eq!(error.kind(), io::ErrorKind::AddrNotAvailable);
    }
}
