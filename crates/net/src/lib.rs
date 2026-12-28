//! Finds the networks this computer is on and makes AirQuiz reachable on one.

pub mod classify;
mod listen;
mod mdns;
mod qr;
mod system;
mod wifi;

use airquiz_core::protocol::NetworkInterface;

pub use listen::bind;
pub use mdns::Advertiser;
pub use qr::qr_svg;

/// Lists networks, best first. Blocking (it may ask the OS for the Wi-Fi name):
/// call it from `spawn_blocking`.
pub fn interfaces() -> Vec<NetworkInterface> {
    let mut adapters = system::adapters();
    wifi::fill_names(&mut adapters);
    classify::classify(classify::Platform::current(), &adapters)
}

/// `http://address` with the port only when it is not 80.
pub fn url(host: &str, port: u16) -> String {
    if port == 80 { format!("http://{host}") } else { format!("http://{host}:{port}") }
}

#[cfg(test)]
mod tests {
    use super::url;

    #[test]
    fn url_hides_only_the_default_port() {
        assert_eq!(url("192.168.1.20", 80), "http://192.168.1.20");
        assert_eq!(url("airquiz.local", 8000), "http://airquiz.local:8000");
    }
}
