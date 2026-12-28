use super::*;

fn adapter(id: &str, name: &str, hardware: Hardware, address: [u8; 4]) -> Adapter {
    Adapter {
        id: id.into(),
        name: name.into(),
        description: String::new(),
        hardware,
        address: address.into(),
        default_route: false,
        gateway: false,
        wifi_name: None,
        access_point: false,
    }
}

impl Adapter {
    fn routed(mut self) -> Self {
        self.gateway = true;
        self
    }
    fn default_route(mut self) -> Self {
        self.default_route = true;
        self.gateway = true;
        self
    }
    fn described(mut self, description: &str) -> Self {
        self.description = description.into();
        self
    }
    fn ssid(mut self, name: &str) -> Self {
        self.wifi_name = Some(name.into());
        self
    }
}

fn find<'a>(list: &'a [NetworkInterface], id: &str) -> &'a NetworkInterface {
    list.iter().find(|i| i.id == id).expect("adapter is listed")
}

fn recommended(list: &[NetworkInterface]) -> Vec<&str> {
    list.iter().filter(|i| i.recommended).map(|i| i.id.as_str()).collect()
}

fn windows_laptop() -> Vec<Adapter> {
    use Hardware::*;
    vec![
        adapter("{eth}", "Ethernet", Wired, [10, 0, 0, 5]).described("Realtek PCIe GbE").routed(),
        adapter("{wifi}", "Wi-Fi", Wireless, [192, 168, 1, 20])
            .described("Intel(R) Wi-Fi 6 AX201")
            .ssid("School")
            .default_route(),
        adapter("{wsl}", "vEthernet (WSL (Hyper-V firewall))", Wired, [172, 29, 16, 1])
            .described("Hyper-V Virtual Ethernet Adapter"),
        adapter("{vbox}", "Ethernet 3", Wired, [192, 168, 56, 1])
            .described("VirtualBox Host-Only Ethernet Adapter"),
        adapter("{vmware}", "VMware Network Adapter VMnet8", Wired, [192, 168, 80, 1]),
        adapter("{ts}", "Tailscale", Virtual, [100, 101, 102, 103]).described("Tailscale Tunnel"),
        adapter("{tap}", "Local Area Connection", Wired, [10, 8, 0, 2])
            .described("TAP-Windows Adapter V9"),
        adapter("{apipa}", "Ethernet 2", Wired, [169, 254, 10, 10]),
        adapter("{lo}", "Loopback Pseudo-Interface 1", Unknown, [127, 0, 0, 1]),
    ]
}

#[test]
fn windows_laptop_on_school_wifi() {
    let list = classify(Platform::Windows, &windows_laptop());

    assert_eq!(recommended(&list), ["{wifi}"]);
    assert_eq!(list[0].label, "School");
    assert_eq!(list[0].adapter, "Wi-Fi");
    assert_eq!(find(&list, "{eth}").kind, NetworkKind::Ethernet);
    assert_eq!(find(&list, "{wsl}").kind, NetworkKind::Virtual);
    assert_eq!(find(&list, "{vbox}").kind, NetworkKind::Virtual);
    assert_eq!(find(&list, "{vmware}").kind, NetworkKind::Virtual);
    assert_eq!(find(&list, "{ts}").kind, NetworkKind::Vpn);
    assert_eq!(find(&list, "{tap}").kind, NetworkKind::Vpn);
    let unusable: Vec<_> = list.iter().filter(|i| !i.usable).collect();
    assert_eq!(unusable.len(), 5);
    assert!(list.iter().all(|i| i.id != "{apipa}" && i.id != "{lo}"));
}

#[test]
fn windows_mobile_hotspot_wins_over_the_default_route() {
    let mut adapters = windows_laptop();
    adapters.push(
        adapter("{hot}", "Local Area Connection* 10", Hardware::Wireless, [192, 168, 137, 1])
            .described("Microsoft Wi-Fi Direct Virtual Adapter #2"),
    );
    let list = classify(Platform::Windows, &adapters);
    assert_eq!(recommended(&list), ["{hot}"]);
    assert_eq!(list[0].kind, NetworkKind::Hotspot);
}

#[test]
fn hyper_v_external_switch_is_the_real_network() {
    let adapters = [adapter("{sw}", "vEthernet (External)", Hardware::Wired, [192, 168, 1, 9])
        .described("Hyper-V Virtual Ethernet Adapter")
        .default_route()];
    let list = classify(Platform::Windows, &adapters);
    assert_eq!(list[0].kind, NetworkKind::Ethernet);
    assert!(list[0].usable && list[0].recommended);
}

#[test]
fn mac_with_internet_sharing_and_docker() {
    use Hardware::*;
    let list = classify(
        Platform::MacOs,
        &[
            adapter("en0", "Wi-Fi", Wireless, [192, 168, 1, 30]).default_route(),
            adapter("en7", "USB 10/100 LAN", Wired, [10, 1, 1, 4]).routed(),
            adapter("bridge100", "bridge100", Bridge, [192, 168, 2, 1]),
            adapter("bridge101", "bridge101", Bridge, [192, 168, 64, 1]),
            adapter("utun4", "utun4", Tunnel, [100, 90, 1, 2]),
        ],
    );
    assert_eq!(recommended(&list), ["bridge100"]);
    assert_eq!(find(&list, "bridge100").kind, NetworkKind::Hotspot);
    assert_eq!(find(&list, "bridge101").kind, NetworkKind::Virtual);
    assert_eq!(find(&list, "utun4").kind, NetworkKind::Vpn);
    assert_eq!(find(&list, "en0").kind, NetworkKind::Wifi);
    assert_eq!(find(&list, "en7").kind, NetworkKind::Ethernet);
}

#[test]
fn linux_with_containers_and_vpn() {
    use Hardware::*;
    let list = classify(
        Platform::Linux,
        &[
            adapter("wlp3s0", "wlp3s0", Unknown, [192, 168, 0, 12]).routed(),
            adapter("enp2s0", "enp2s0", Wired, [192, 168, 0, 11]).default_route(),
            adapter("docker0", "docker0", Bridge, [172, 17, 0, 1]),
            adapter("br-4f2a", "br-4f2a", Bridge, [172, 18, 0, 1]),
            adapter("virbr0", "virbr0", Bridge, [192, 168, 122, 1]),
            adapter("wg0", "wg0", Unknown, [10, 7, 0, 2]),
        ],
    );
    assert_eq!(recommended(&list), ["enp2s0"]);
    assert_eq!(find(&list, "wlp3s0").kind, NetworkKind::Wifi);
    for id in ["docker0", "br-4f2a", "virbr0", "wg0"] {
        assert!(!find(&list, id).usable, "{id} must not be offered");
    }
}

#[test]
fn network_manager_hotspot_and_access_point_mode() {
    let shared = adapter("wlan0", "wlan0", Hardware::Wireless, [10, 42, 0, 1]);
    let mut hostapd = adapter("wlan1", "wlan1", Hardware::Wireless, [192, 168, 50, 1]);
    hostapd.access_point = true;
    let wired = adapter("eth0", "eth0", Hardware::Wired, [10, 0, 0, 2]).default_route();

    let list = classify(Platform::Linux, &[wired, shared, hostapd]);
    assert_eq!(find(&list, "wlan0").kind, NetworkKind::Hotspot);
    assert_eq!(find(&list, "wlan1").kind, NetworkKind::Hotspot);
    assert_eq!(recommended(&list), ["wlan0"]);
}

#[test]
fn wifi_is_preferred_when_nothing_has_the_default_route() {
    let list = classify(
        Platform::Windows,
        &[
            adapter("{a}", "Ethernet", Hardware::Wired, [10, 0, 0, 2]).routed(),
            adapter("{b}", "Wi-Fi", Hardware::Wireless, [10, 0, 1, 2]).routed(),
        ],
    );
    assert_eq!(recommended(&list), ["{b}"]);
}

#[test]
fn a_full_tunnel_vpn_does_not_take_the_recommendation() {
    let list = classify(
        Platform::Windows,
        &[
            adapter("{vpn}", "NordLynx", Hardware::Virtual, [10, 5, 0, 2]).default_route(),
            adapter("{wifi}", "Wi-Fi", Hardware::Wireless, [192, 168, 1, 2]).routed(),
        ],
    );
    assert_eq!(recommended(&list), ["{wifi}"]);
}

#[test]
fn nothing_usable_means_nothing_recommended() {
    let list = classify(
        Platform::Linux,
        &[
            adapter("docker0", "docker0", Hardware::Bridge, [172, 17, 0, 1]),
            adapter("wwan0", "wwan0", Hardware::Cellular, [100, 64, 1, 1]).default_route(),
        ],
    );
    assert!(recommended(&list).is_empty());
    assert!(list.iter().all(|i| !i.usable));
}
