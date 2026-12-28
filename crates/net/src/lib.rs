//! Finds the networks this computer is on and makes AirQuiz reachable on one.

use std::net::{IpAddr, SocketAddr};

use airquiz_core::protocol::NetworkInterface;

/// Lists networks, best first. Blocking (it may ask the OS for the Wi-Fi name):
/// call it from `spawn_blocking`.
pub fn interfaces() -> Vec<NetworkInterface> {
    todo!()
}

/// Binds the sharing port on `address`: 80 if free, else 8000 to 8019.
/// `preferred` is tried first when given.
pub async fn bind(_address: IpAddr, _preferred: Option<u16>) -> std::io::Result<tokio::net::TcpListener> {
    todo!()
}

/// Advertises `airquiz.local` until dropped.
pub struct Advertiser {}

impl Advertiser {
    pub fn start(_address: SocketAddr) -> Option<Self> {
        todo!()
    }

    /// `airquiz.local`, or another name if that one is taken on this network.
    pub fn hostname(&self) -> &str {
        todo!()
    }
}

/// `http://address` with the port only when it is not 80.
pub fn url(host: &str, port: u16) -> String {
    if port == 80 { format!("http://{host}") } else { format!("http://{host}:{port}") }
}

/// SVG QR code, black on white with a quiet zone. `None` if the text is too long.
pub fn qr_svg(_text: &str) -> Option<String> {
    todo!()
}
