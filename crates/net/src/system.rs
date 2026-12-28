//! Reads the adapters that are up from the operating system.

use netdev::{Interface, interface::state::OperState, interface::types::InterfaceType};

use crate::classify::{Adapter, Hardware};

pub(crate) fn adapters() -> Vec<Adapter> {
    netdev::get_interfaces().into_iter().filter_map(adapter).collect()
}

fn adapter(interface: Interface) -> Option<Adapter> {
    let down = matches!(
        interface.oper_state,
        OperState::Down | OperState::NotPresent | OperState::LowerLayerDown
    );
    if !interface.is_up() || interface.is_loopback() || down {
        return None;
    }
    // One entry per adapter: the first address phones could use.
    let address = interface
        .ipv4
        .iter()
        .map(|net| net.addr())
        .find(|a| !a.is_link_local() && !a.is_loopback() && !a.is_unspecified())?;
    let gateway = interface.gateway.as_ref().is_some_and(|g| !g.ipv4.is_empty());
    Some(Adapter {
        name: interface.friendly_name.unwrap_or_else(|| interface.name.clone()),
        description: interface.description.unwrap_or_default(),
        hardware: hardware(interface.if_type),
        address,
        default_route: interface.default,
        gateway,
        wifi_name: None,
        access_point: false,
        id: interface.name,
    })
}

fn hardware(kind: InterfaceType) -> Hardware {
    use InterfaceType as T;
    match kind {
        T::Wireless80211 => Hardware::Wireless,
        T::Ethernet | T::Ethernet3Megabit | T::FastEthernetT | T::FastEthernetFx => Hardware::Wired,
        T::GigabitEthernet => Hardware::Wired,
        T::Bridge => Hardware::Bridge,
        T::Tunnel | T::Ppp | T::Slip => Hardware::Tunnel,
        T::Wwan | T::Wwanpp | T::Wwanpp2 => Hardware::Cellular,
        T::ProprietaryVirtual => Hardware::Virtual,
        _ => Hardware::Unknown,
    }
}
