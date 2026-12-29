//! The desktop shell around the AirQuiz server.
//!
//! The window shows the same web app a browser would, over loopback HTTP, and is
//! given no access to Tauri's commands. Everything native happens on this side.

mod awake;
mod backend;
mod downloads;
mod launch;
mod logging;
mod menu;
mod navigation;
mod paths;
mod quit;
mod window;

use std::future::Future;
use std::sync::Arc;

use airquiz_server::{Config, StartError};
use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_window_state::StateFlags;

pub use backend::{Backend, Task};

const MAIN_WINDOW: &str = "main";

/// The running server, as Tauri state.
struct Server(Arc<dyn Backend>);

/// Runs the app around the server that `start` produces.
pub fn run<B, F, Fut>(start: F)
where
    B: Backend,
    F: Fn(Config) -> Fut + Send + 'static,
    Fut: Future<Output = Result<B, StartError>>,
{
    let window_state = tauri_plugin_window_state::Builder::new()
        .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
        .with_filter(|label| label == MAIN_WINDOW)
        .build();
    let app = tauri::Builder::default()
        // Must come first: a second copy stops before it touches the data.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _folder| {
            window::focus(app);
        }))
        .plugin(window_state)
        .setup(move |app| {
            if let Err(message) = launch::launch(app.handle(), &start) {
                launch::fail(&message);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && window.label() == MAIN_WINDOW
            {
                api.prevent_close();
                quit::request(window.app_handle());
            }
        })
        .build(tauri::generate_context!());

    match app {
        Ok(app) => app.run(|app, event| {
            if let RunEvent::Exit = event
                && let Some(server) = app.try_state::<Server>()
            {
                quit::shut_down(server.0.as_ref());
            }
        }),
        Err(error) => launch::fail(&launch::window_message(&error)),
    }
}
