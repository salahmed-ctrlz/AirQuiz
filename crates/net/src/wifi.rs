//! Best-effort Wi-Fi network names.
//!
//! There is no portable API, and some systems withhold the name (Windows 11
//! 24H2 and recent macOS require location permission). A missing name only
//! means the adapter name is shown instead.

mod command;
mod parse;

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::classify::{Adapter, Hardware, Platform};

/// The whole lookup, however many adapters there are.
const BUDGET: Duration = Duration::from_secs(2);
/// The network list is polled; do not start a process on every poll.
const FRESH: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Link {
    pub name: String,
    pub access_point: bool,
}

struct Cache {
    taken: Instant,
    /// The adapters and addresses the answer belongs to.
    asked: Vec<String>,
    links: HashMap<String, Link>,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

pub(crate) fn fill_names(adapters: &mut [Adapter]) {
    let platform = Platform::current();
    let wireless: Vec<&Adapter> = adapters
        .iter()
        .filter(|a| may_be_wireless(platform, a))
        .collect();
    if wireless.is_empty() {
        return;
    }
    let asked: Vec<String> = wireless.iter().map(|a| format!("{} {}", a.id, a.address)).collect();

    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    let links = match cache.as_ref() {
        Some(c) if c.asked == asked && c.taken.elapsed() < FRESH => c.links.clone(),
        _ => {
            let ids: Vec<&str> = wireless.iter().map(|a| a.id.as_str()).collect();
            let links = command::links(&ids, Instant::now() + BUDGET);
            *cache = Some(Cache { taken: Instant::now(), asked, links: links.clone() });
            links
        }
    };
    drop(cache);

    for adapter in adapters {
        if let Some(link) = links.get(&adapter.id) {
            adapter.wifi_name = Some(link.name.clone());
            adapter.access_point = link.access_point;
        }
    }
}

fn may_be_wireless(platform: Platform, adapter: &Adapter) -> bool {
    adapter.hardware == Hardware::Wireless
        || (platform == Platform::Linux && adapter.id.starts_with("wl"))
}
