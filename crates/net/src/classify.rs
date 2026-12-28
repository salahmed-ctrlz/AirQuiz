//! Decides what each adapter is and which one students should use.
//!
//! A pure function over plain data, so that Windows, macOS and Linux setups can
//! all be tested on any machine.

use std::net::Ipv4Addr;

use airquiz_core::protocol::{NetworkInterface, NetworkKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    MacOs,
    Linux,
}

impl Platform {
    pub fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_vendor = "apple") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }
}

/// What the operating system says the adapter is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Hardware {
    Wireless,
    Wired,
    Bridge,
    Tunnel,
    Cellular,
    Virtual,
    #[default]
    Unknown,
}

/// One adapter with one IPv4 address, as the operating system reports it.
#[derive(Debug, Clone)]
pub struct Adapter {
    /// System name: `en0`, `wlan0`, or the adapter GUID on Windows.
    pub id: String,
    /// The name a person would recognise, such as `Wi-Fi`.
    pub name: String,
    /// Driver or model text. Empty outside Windows.
    pub description: String,
    pub hardware: Hardware,
    pub address: Ipv4Addr,
    /// Internet traffic currently leaves through this adapter.
    pub default_route: bool,
    /// The adapter has a gateway, so it is attached to a routed network.
    pub gateway: bool,
    pub wifi_name: Option<String>,
    /// The wireless card is serving a network rather than joining one.
    pub access_point: bool,
}

const VPN_WORDS: &[&str] = &[
    "vpn", "tailscale", "zerotier", "wireguard", "wintun", "tap-windows", "openvpn", "anyconnect",
    "fortinet", "fortissl", "hamachi", "nordlynx", "pangp", "zscaler", "cloudflare warp",
];
const VPN_PREFIXES: &[&str] = &["utun", "tun", "tap", "wg", "ppp", "ipsec", "zt"];
const VIRTUAL_WORDS: &[&str] = &[
    "hyper-v", "vethernet", "virtualbox", "vmware", "wsl", "parallels", "docker", "virtual ethernet",
];
const VIRTUAL_PREFIXES: &[&str] = &[
    "docker", "br-", "veth", "virbr", "vmnet", "vmenet", "vboxnet", "lxc", "lxd", "podman", "cni",
    "flannel", "cali", "kube", "feth",
];

/// Turns adapters into the list shown to the teacher, best first, with exactly
/// one recommended entry when any is usable.
pub fn classify(platform: Platform, adapters: &[Adapter]) -> Vec<NetworkInterface> {
    let mut ranked: Vec<(Rank, NetworkInterface)> = adapters
        .iter()
        .filter(|a| !(a.address.is_loopback() || a.address.is_link_local() || a.address.is_unspecified()))
        .map(|adapter| {
            let kind = kind_of(platform, adapter);
            let usable = !matches!(kind, NetworkKind::Vpn | NetworkKind::Virtual)
                && adapter.hardware != Hardware::Cellular;
            let entry = NetworkInterface {
                id: adapter.id.clone(),
                label: adapter.wifi_name.clone().unwrap_or_else(|| adapter.name.clone()),
                adapter: adapter.name.clone(),
                kind,
                address: adapter.address.to_string(),
                usable,
                recommended: false,
            };
            (rank(kind, usable, adapter), entry)
        })
        .collect();
    ranked.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.id.cmp(&b.1.id)));

    let mut list: Vec<NetworkInterface> = ranked.into_iter().map(|(_, entry)| entry).collect();
    if let Some(best) = list.first_mut().filter(|entry| entry.usable) {
        best.recommended = true;
    }
    list
}

/// Smaller is better: usable, then an active hotspot, the default route, any
/// gateway, and finally Wi-Fi before Ethernet before the rest.
type Rank = (bool, bool, bool, bool, u8);

fn rank(kind: NetworkKind, usable: bool, adapter: &Adapter) -> Rank {
    let by_kind = match kind {
        NetworkKind::Hotspot => 0,
        NetworkKind::Wifi => 1,
        NetworkKind::Ethernet => 2,
        NetworkKind::Other => 3,
        NetworkKind::Vpn => 4,
        NetworkKind::Virtual => 5,
    };
    (
        !usable,
        kind != NetworkKind::Hotspot,
        !adapter.default_route,
        !adapter.gateway,
        by_kind,
    )
}

fn kind_of(platform: Platform, adapter: &Adapter) -> NetworkKind {
    let id = adapter.id.to_lowercase();
    let text = format!("{} {}", adapter.name, adapter.description).to_lowercase();
    let named = |words: &[&str]| words.iter().any(|word| text.contains(word));
    let prefixed = |prefixes: &[&str]| prefixes.iter().any(|prefix| id.starts_with(prefix));

    if is_hotspot(platform, adapter, &id, &text) {
        return NetworkKind::Hotspot;
    }
    if adapter.hardware == Hardware::Tunnel || named(VPN_WORDS) || prefixed(VPN_PREFIXES) {
        return NetworkKind::Vpn;
    }
    // A Hyper-V external switch takes over the real network card, so its
    // "vEthernet" adapter is the one on the classroom network.
    if platform == Platform::Windows && text.starts_with("vethernet") && adapter.gateway {
        return NetworkKind::Ethernet;
    }
    // macOS numbers the bridges it creates for virtual machines from 100.
    let vm_bridge = platform == Platform::MacOs && id.starts_with("bridge1");
    if adapter.hardware == Hardware::Virtual
        || vm_bridge
        || named(VIRTUAL_WORDS)
        || prefixed(VIRTUAL_PREFIXES)
    {
        return NetworkKind::Virtual;
    }
    if text.contains("bluetooth") || adapter.hardware == Hardware::Cellular {
        return NetworkKind::Other;
    }
    match adapter.hardware {
        Hardware::Wireless => NetworkKind::Wifi,
        _ if adapter.wifi_name.is_some() => NetworkKind::Wifi,
        _ if platform == Platform::Linux && id.starts_with("wl") => NetworkKind::Wifi,
        Hardware::Wired => NetworkKind::Ethernet,
        Hardware::Bridge if adapter.gateway => NetworkKind::Ethernet,
        _ => NetworkKind::Other,
    }
}

fn is_hotspot(platform: Platform, adapter: &Adapter, id: &str, text: &str) -> bool {
    let [a, b, c, d] = adapter.address.octets();
    match platform {
        Platform::Windows => {
            [a, b, c, d] == [192, 168, 137, 1] || text.contains("wi-fi direct virtual")
        }
        Platform::MacOs => id.starts_with("bridge1") && [a, b, c, d] == [192, 168, 2, 1],
        Platform::Linux => {
            // NetworkManager shares a connection on 10.42.x.1.
            let shared = a == 10 && b == 42 && d == 1;
            adapter.access_point
                || (shared && matches!(adapter.hardware, Hardware::Wireless | Hardware::Wired))
        }
    }
}

#[cfg(test)]
mod tests;
