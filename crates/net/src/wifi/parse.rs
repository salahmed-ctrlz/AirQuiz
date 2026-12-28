//! Readers for tool output. All are compiled everywhere so they are all tested.

#![cfg_attr(
    not(test),
    allow(dead_code, reason = "each system uses only its own reader")
)]

use std::collections::HashMap;

use super::Link;

/// `netsh wlan show interfaces`: network names by adapter GUID, lower case.
///
/// Labels are translated into the Windows display language, but `SSID` is not
/// and a GUID is recognisable by its shape.
pub(super) fn netsh(output: &str) -> HashMap<String, String> {
    let mut networks = HashMap::new();
    let mut adapter = None;
    for line in output.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        if is_guid(value) {
            adapter = Some(value.to_lowercase());
        } else if key.trim() == "SSID"
            && let Some(guid) = adapter.take()
            && let Some(name) = printable(value)
        {
            networks.insert(guid, name);
        }
    }
    networks
}

/// `ipconfig getsummary <interface>` on macOS.
pub(super) fn ipconfig(output: &str) -> Option<String> {
    output
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.trim() == "SSID")
        .and_then(|(_, value)| printable(value.trim()))
        .filter(|name| name != "<redacted>")
}

/// `iw dev <interface> info` on Linux.
pub(super) fn iw(output: &str) -> Option<Link> {
    let field = |name: &str| {
        output
            .lines()
            .find_map(|line| line.trim_start().strip_prefix(name)?.strip_prefix(' '))
    };
    Some(Link {
        name: printable(&unescape(field("ssid")?))?,
        access_point: field("type") == Some("AP"),
    })
}

/// Rejects names we could not decode rather than showing garbage.
fn printable(name: &str) -> Option<String> {
    let readable =
        !name.is_empty() && !name.chars().any(|c| c.is_control() || c == char::REPLACEMENT_CHARACTER);
    readable.then(|| name.to_owned())
}

fn is_guid(text: &str) -> bool {
    text.len() == 36
        && text.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

/// `iw` prints bytes outside printable ASCII as `\xNN`.
fn unescape(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&first, tail)) = rest.split_first() {
        if let [b'\\', b'x', high, low, after @ ..] = rest
            && let (Some(high), Some(low)) = (hex(*high), hex(*low))
        {
            bytes.push(high * 16 + low);
            rest = after;
        } else {
            bytes.push(first);
            rest = tail;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn hex(digit: u8) -> Option<u8> {
    char::from(digit).to_digit(16).and_then(|v| u8::try_from(v).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRENCH: &str = "\r
Il existe 1 interface sur le système :\r
\r
    Nom                    : Wi-Fi\r
    Description            : Intel(R) Wi-Fi 6 AX201\r
    GUID                   : 8A8F0F0E-1111-2222-3333-444455556666\r
    Adresse physique       : aa:bb:cc:dd:ee:ff\r
    État                   : connecté\r
    SSID                   : Lycée: salle 4\r
    BSSID                  : 11:22:33:44:55:66\r
";

    #[test]
    fn netsh_in_any_language() {
        let networks = netsh(FRENCH);
        assert_eq!(
            networks.get("8a8f0f0e-1111-2222-3333-444455556666").map(String::as_str),
            Some("Lycée: salle 4")
        );
    }

    #[test]
    fn netsh_keeps_names_with_their_own_adapter() {
        let two = "
  Name : Wi-Fi\n  GUID : 00000000-0000-0000-0000-00000000000a\n  State : disconnected\n
  Name : Wi-Fi 2\n  GUID : 00000000-0000-0000-0000-00000000000b\n  SSID : Lab\n";
        let networks = netsh(two);
        assert_eq!(networks.len(), 1);
        assert_eq!(networks["00000000-0000-0000-0000-00000000000b"], "Lab");
    }

    #[test]
    fn netsh_without_location_permission() {
        let denied = "Network shell commands need location permission to access WLAN information.";
        assert!(netsh(denied).is_empty());
    }

    #[test]
    fn mac_summary() {
        let summary = "<dictionary> {\n  BSSID : 11:22\n  SSID : Staff Room\n}";
        assert_eq!(ipconfig(summary).as_deref(), Some("Staff Room"));
        assert_eq!(ipconfig("  SSID : <redacted>"), None);
        assert_eq!(ipconfig("  State : on"), None);
    }

    #[test]
    fn linux_station_and_access_point() {
        let station = "Interface wlan0\n\tifindex 3\n\tssid Caf\\xc3\\xa9\n\ttype managed\n";
        assert_eq!(iw(station), Some(Link { name: "Café".into(), access_point: false }));
        let hotspot = "Interface wlan0\n\tssid Class\n\ttype AP\n";
        assert_eq!(iw(hotspot), Some(Link { name: "Class".into(), access_point: true }));
        assert_eq!(iw("Interface wlan0\n\ttype managed\n"), None);
    }

    #[test]
    fn odd_escapes_are_left_alone() {
        assert_eq!(unescape(r"a\x"), r"a\x");
        assert_eq!(unescape(r"a\xzz"), r"a\xzz");
    }
}
