//! Whether quitting now would cut a class off, readable without waiting.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Default)]
pub(crate) struct Activity {
    /// Sessions that are running or paused.
    sessions: Mutex<HashSet<String>>,
    shared: AtomicBool,
}

impl Activity {
    fn sessions(&self) -> MutexGuard<'_, HashSet<String>> {
        // Entries are inserted and removed whole, so the set survives a panic.
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set_session(&self, id: &str, in_progress: bool) {
        let mut sessions = self.sessions();
        if in_progress {
            sessions.insert(id.to_owned());
        } else {
            sessions.remove(id);
        }
    }

    pub fn set_shared(&self, shared: bool) {
        self.shared.store(shared, Ordering::Relaxed);
    }

    pub fn is_busy(&self) -> bool {
        self.shared.load(Ordering::Relaxed) || !self.sessions().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::Activity;

    #[test]
    fn busy_while_shared_or_any_session_is_in_progress() {
        let activity = Activity::default();
        assert!(!activity.is_busy());
        activity.set_session("a", true);
        activity.set_session("b", true);
        activity.set_session("a", false);
        assert!(activity.is_busy());
        activity.set_session("b", false);
        activity.set_shared(true);
        assert!(activity.is_busy());
        activity.set_shared(false);
        assert!(!activity.is_busy());
    }
}
