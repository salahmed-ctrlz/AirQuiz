//! Wall-clock time that tests can move forward, so deadlines are tested without
//! waiting for them.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use airquiz_core::Millis;
use tokio::sync::watch;

#[derive(Clone)]
pub(crate) struct Clock {
    offset: Arc<watch::Sender<Millis>>,
}

impl Clock {
    pub fn new() -> Self {
        Self { offset: Arc::new(watch::Sender::new(0)) }
    }

    pub fn now(&self) -> Millis {
        let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        since_epoch.as_millis() as Millis + *self.offset.borrow()
    }

    pub fn advance(&self, by: Duration) {
        self.offset.send_modify(|offset| *offset += by.as_millis() as Millis);
    }

    /// Changes whenever `advance` is called, so sleepers can recompute.
    pub fn watch(&self) -> watch::Receiver<Millis> {
        self.offset.subscribe()
    }
}
