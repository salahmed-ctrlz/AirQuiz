//! Closing the window ends the class's connection, so ask when that matters.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
use tauri::{AppHandle, Manager};

use crate::{Backend, MAIN_WINDOW, Server};

const CLOSE: &str = "Close AirQuiz";
const KEEP: &str = "Keep open";
const SHUTDOWN_WITHIN: Duration = Duration::from_secs(5);

static ASKING: AtomicBool = AtomicBool::new(false);

pub(crate) fn request(app: &AppHandle) {
    let busy = app.try_state::<Server>().map_or(Some(false), |s| s.0.busy());
    let (Some(question), Some(window)) = (question(busy), app.get_webview_window(MAIN_WINDOW)) else {
        app.exit(0);
        return;
    };
    if ASKING.swap(true, Ordering::SeqCst) {
        return;
    }
    let answer = AsyncMessageDialog::new()
        .set_parent(&window)
        .set_level(MessageLevel::Warning)
        .set_title("AirQuiz")
        .set_description(question)
        .set_buttons(MessageButtons::OkCancelCustom(CLOSE.into(), KEEP.into()))
        .show();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let close = match answer.await {
            MessageDialogResult::Ok | MessageDialogResult::Yes => true,
            MessageDialogResult::Custom(choice) => choice == CLOSE,
            _ => false,
        };
        ASKING.store(false, Ordering::SeqCst);
        if close {
            app.exit(0);
        }
    });
}

/// What to ask before closing, if anything.
fn question(busy: Option<bool>) -> Option<&'static str> {
    match busy {
        Some(false) => None,
        Some(true) => Some(
            "Students are still connected. Closing AirQuiz ends their connection; their answers \
             are saved.",
        ),
        None => Some(
            "Close AirQuiz? Any students still connected lose their connection; their answers are \
             saved.",
        ),
    }
}

pub(crate) fn shut_down(server: &dyn Backend) {
    let finished = tauri::async_runtime::block_on(async {
        tokio::time::timeout(SHUTDOWN_WITHIN, server.shutdown()).await
    });
    if finished.is_err() {
        tracing::warn!("the server did not stop in time");
    }
}

#[cfg(test)]
mod tests {
    use super::question;

    #[test]
    fn only_a_known_idle_server_closes_without_asking() {
        assert!(question(Some(false)).is_none());
        assert!(question(Some(true)).is_some_and(|q| q.starts_with("Students are still")));
        assert!(question(None).is_some());
    }
}
