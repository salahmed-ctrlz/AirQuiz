//! A small rotating log in the data folder, for when something goes wrong in a
//! classroom and someone has to find out why.

use std::path::Path;

use tracing_appender::rolling::{InitError, RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;

const DAYS_KEPT: usize = 7;

pub(crate) fn start(data_dir: &Path) -> Result<(), InitError> {
    let folder = data_dir.join("logs");
    // Without this, pruning old logs complains on the first run that there is
    // no folder to read. A real failure is reported by `build` below.
    let _ = std::fs::create_dir_all(&folder);
    let file = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("airquiz")
        .filename_suffix("log")
        .max_log_files(DAYS_KEPT)
        .build(folder)?;
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let installed =
        tracing_subscriber::fmt().with_env_filter(filter).with_ansi(false).with_writer(file).try_init();
    // Fails only if a logger is already installed, which then keeps working.
    if installed.is_ok() {
        // Release builds abort on panic with no console, so record it first.
        std::panic::set_hook(Box::new(|panic| tracing::error!("{panic}")));
    }
    Ok(())
}
