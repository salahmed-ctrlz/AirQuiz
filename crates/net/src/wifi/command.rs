//! Runs the system tool that knows the Wi-Fi name, under a deadline.

use std::collections::HashMap;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Instant;

use super::{Link, parse};

/// Output of `command`, or `None` if it fails or is not done by `deadline`.
fn run(mut command: Command, deadline: Instant) -> Option<String> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().ok()?;
    let mut pipe = child.stdout.take()?;
    let (sender, receiver) = mpsc::channel();
    // A separate reader, so a full pipe or a hung tool cannot hold us up.
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if pipe.read_to_end(&mut bytes).is_ok() {
            // The receiver is gone only when we have already given up.
            let _ = sender.send(bytes);
        }
    });
    let output = receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())).ok();
    if output.is_none() {
        // Killing a process that has just exited fails harmlessly.
        let _ = child.kill();
    }
    let status = child.wait().ok()?;
    let output = output.filter(|_| status.success())?;
    Some(String::from_utf8_lossy(&output).into_owned())
}

/// Wi-Fi links by adapter id.
#[cfg(windows)]
pub(super) fn links(ids: &[&str], deadline: Instant) -> HashMap<String, Link> {
    // The full path: a `netsh.exe` next to a portable copy must never run.
    let Some(root) = std::env::var_os("SystemRoot") else {
        return HashMap::new();
    };
    let mut netsh = Command::new(std::path::Path::new(&root).join("System32").join("netsh.exe"));
    netsh.args(["wlan", "show", "interfaces"]);
    let Some(output) = run(netsh, deadline) else {
        return HashMap::new();
    };
    let networks = parse::netsh(&output);
    ids.iter()
        .filter_map(|id| {
            let guid = id.trim_matches(['{', '}']).to_lowercase();
            let name = networks.get(&guid)?.clone();
            Some(((*id).to_owned(), Link { name, access_point: false }))
        })
        .collect()
}

#[cfg(target_vendor = "apple")]
pub(super) fn links(ids: &[&str], deadline: Instant) -> HashMap<String, Link> {
    ids.iter()
        .filter_map(|id| {
            let mut ipconfig = Command::new("/usr/sbin/ipconfig");
            ipconfig.args(["getsummary", id]);
            let name = parse::ipconfig(&run(ipconfig, deadline)?)?;
            Some(((*id).to_owned(), Link { name, access_point: false }))
        })
        .collect()
}

#[cfg(not(any(windows, target_vendor = "apple")))]
pub(super) fn links(ids: &[&str], deadline: Instant) -> HashMap<String, Link> {
    // Desktop sessions often lack the sbin directories in PATH.
    let iw = ["/usr/sbin/iw", "/sbin/iw"]
        .into_iter()
        .find(|path| std::path::Path::new(path).exists())
        .unwrap_or("iw");
    ids.iter()
        .filter_map(|id| {
            let mut command = Command::new(iw);
            command.args(["dev", id, "info"]);
            let link = parse::iw(&run(command, deadline)?)?;
            Some(((*id).to_owned(), link))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_hung_tool_is_abandoned_at_the_deadline() {
        let command = if cfg!(windows) {
            let mut c = Command::new("ping");
            c.args(["-n", "20", "127.0.0.1"]);
            c
        } else {
            let mut c = Command::new("sleep");
            c.arg("20");
            c
        };
        let started = Instant::now();
        assert_eq!(run(command, started + Duration::from_millis(300)), None);
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn a_missing_tool_is_not_an_error() {
        let command = Command::new("airquiz-no-such-tool");
        assert_eq!(run(command, Instant::now() + Duration::from_secs(1)), None);
    }
}
