//! A sleeping laptop drops the whole class, so hold it awake while sharing.

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use keepawake::KeepAwake;

use crate::Backend;

const CHECK_EVERY: Duration = Duration::from_secs(5);

/// On its own thread because Windows ties the request to the thread that made it.
pub(crate) fn watch(server: Arc<dyn Backend>) {
    let spawned = thread::Builder::new().name("keep-awake".into()).spawn(move || {
        let mut hold = Hold::default();
        loop {
            hold.update(server.busy().unwrap_or(true), acquire);
            thread::sleep(CHECK_EVERY);
        }
    });
    if let Err(error) = spawned {
        tracing::warn!(%error, "cannot keep the computer awake");
    }
}

fn acquire() -> Option<KeepAwake> {
    keepawake::Builder::default()
        // The display too: it is often the projector.
        .display(true)
        .idle(true)
        .sleep(true)
        .reason("A classroom quiz is being shared")
        .app_name("AirQuiz")
        .app_reverse_domain("io.github.salahmed-ctrlz.airquiz")
        .create()
        .map_err(|error| tracing::warn!(%error, "cannot keep the computer awake"))
        .ok()
}

/// Holds something exactly while it is wanted. Releasing is dropping it.
struct Hold<T> {
    wanted: bool,
    guard: Option<T>,
}

impl<T> Default for Hold<T> {
    fn default() -> Self {
        Self { wanted: false, guard: None }
    }
}

impl<T> Hold<T> {
    fn update(&mut self, wanted: bool, acquire: impl FnOnce() -> Option<T>) {
        // Ask only on a change, so a system that refuses is not asked forever.
        if wanted != self.wanted {
            self.wanted = wanted;
            self.guard = if wanted { acquire() } else { None };
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::Hold;

    #[test]
    fn held_while_wanted_and_released_after() {
        let resource = Rc::new(());
        let asked = Cell::new(0);
        let acquire = || {
            asked.set(asked.get() + 1);
            Some(Rc::clone(&resource))
        };
        let mut hold = Hold::default();
        hold.update(true, acquire);
        hold.update(true, acquire);
        assert_eq!((asked.get(), Rc::strong_count(&resource)), (1, 2));
        hold.update(false, acquire);
        assert_eq!(Rc::strong_count(&resource), 1);
    }
}
