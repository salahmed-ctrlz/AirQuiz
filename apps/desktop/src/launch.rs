//! Brings up the data folder, the server and the window, in that order.

use std::future::Future;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::sync::Arc;

use airquiz_core::protocol::ServerMode;
use airquiz_server::{Config, StartError};
use rfd::{MessageDialog, MessageLevel};
use tauri::{AppHandle, Manager};

use crate::{Backend, Server, awake, logging, menu, paths, window};

/// A fixed port keeps the web app's local storage from one run to the next.
const PREFERRED_PORT: u16 = 47_114;

/// Everything that can stop the app from opening, as a message for the teacher.
pub(crate) fn launch<B, F, Fut>(app: &AppHandle, start: &F) -> Result<(), String>
where
    B: Backend,
    F: Fn(Config) -> Fut,
    Fut: Future<Output = Result<B, StartError>>,
{
    let data_dir =
        paths::data_dir().ok_or("AirQuiz could not find a folder for its data on this computer.")?;
    std::fs::create_dir_all(&data_dir).map_err(|error| folder_message(&data_dir, &error))?;
    logging::start(&data_dir).map_err(|error| folder_message(&data_dir, &error))?;
    tracing::info!(version = env!("CARGO_PKG_VERSION"), data = %data_dir.display(), "starting");

    let server = tauri::async_runtime::block_on(start_server(start, &data_dir))
        .map_err(|error| server_message(&data_dir, &error))?;
    let server: Arc<dyn Backend> = Arc::new(server);
    app.manage(Server(Arc::clone(&server)));

    window::open(app, server.address(), &data_dir).map_err(|error| window_message(&error))?;
    if cfg!(target_os = "macos") {
        menu::install(app).map_err(|error| window_message(&error))?;
    }
    awake::watch(Arc::clone(&server));

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        server.stopped().await;
        app.exit(0);
    });
    Ok(())
}

async fn start_server<B, F, Fut>(start: &F, data_dir: &Path) -> Result<B, StartError>
where
    F: Fn(Config) -> Fut,
    Fut: Future<Output = Result<B, StartError>>,
{
    let config = |port| Config {
        mode: ServerMode::Local,
        data_dir: data_dir.to_owned(),
        listen: SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        public_url: None,
        trust_proxy: false,
    };
    match start(config(PREFERRED_PORT)).await {
        Err(StartError::Listen(address, error)) => {
            tracing::warn!(%address, %error, "usual port taken, using another");
            start(config(0)).await
        }
        other => other,
    }
}

/// Shows why AirQuiz cannot run, then ends the process.
pub(crate) fn fail(message: &str) -> ! {
    tracing::error!("{message}");
    MessageDialog::new()
        .set_level(MessageLevel::Error)
        .set_title("AirQuiz could not start")
        .set_description(message)
        .show();
    std::process::exit(1)
}

fn folder_message(folder: &Path, error: &dyn std::fmt::Display) -> String {
    format!(
        "AirQuiz cannot write to its data folder:\n{}\n\nCheck that the disk is not full and that \
         you are allowed to change files there, then start AirQuiz again.\n\nDetails: {error}",
        folder.display()
    )
}

fn server_message(folder: &Path, error: &StartError) -> String {
    match error {
        StartError::Data(detail) => folder_message(folder, detail),
        StartError::Listen(..) => format!(
            "AirQuiz could not open a connection on this computer. Restart the computer and try \
             again. If it still fails, check that security software is not blocking AirQuiz.\n\n\
             Details: {error}"
        ),
    }
}

pub(crate) fn window_message(error: &tauri::Error) -> String {
    let advice = if cfg!(windows) {
        "AirQuiz needs Microsoft Edge WebView2. Use the AirQuiz installer, which adds it, or \
         install it from https://developer.microsoft.com/microsoft-edge/webview2/"
    } else if cfg!(target_os = "linux") {
        "Check that the WebKitGTK 4.1 package is installed, then start AirQuiz again."
    } else {
        "Restart the computer and start AirQuiz again."
    };
    format!("The AirQuiz window could not be opened. {advice}\n\nDetails: {error}")
}
