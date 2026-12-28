//! Exports and backups go to the Downloads folder, and the teacher is told.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult};
use tauri::webview::DownloadEvent;
use tauri::{Url, Webview};

const SHOW: &str = "Show folder";

pub(crate) fn handler() -> impl Fn(Webview, DownloadEvent<'_>) -> bool + Send + Sync + 'static {
    // macOS does not report where a finished download went, so remember it.
    let pending: Mutex<HashMap<Url, PathBuf>> = Mutex::default();
    move |_webview, event| {
        let mut pending = pending.lock().unwrap_or_else(PoisonError::into_inner);
        match event {
            DownloadEvent::Requested { url, destination } => {
                // Without a Downloads folder, the webview's own choice stands.
                if let Some(folder) = dirs::download_dir() {
                    *destination = free_path(&folder, destination.file_name());
                }
                pending.insert(url, destination.clone());
            }
            DownloadEvent::Finished { url, success, .. } => {
                if let Some(path) = pending.remove(&url) {
                    announce(&path, success);
                }
            }
            _ => {}
        }
        true
    }
}

/// `folder/name`, or `folder/name (2)` and so on: never overwrite an earlier export.
fn free_path(folder: &Path, suggested: Option<&OsStr>) -> PathBuf {
    let name = Path::new(suggested.unwrap_or(OsStr::new("airquiz-export")));
    let first = folder.join(name);
    if !first.exists() {
        return first;
    }
    let stem = name.file_stem().unwrap_or(name.as_os_str()).to_string_lossy();
    let extension = name.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (2..)
        .map(|n| folder.join(format!("{stem} ({n}){extension}")))
        .find(|path| !path.exists())
        .unwrap_or(first)
}

fn announce(path: &Path, success: bool) {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    tracing::info!(file = %name, success, "download finished");
    let folder = path.parent().map(Path::to_owned);
    let dialog = AsyncMessageDialog::new().set_title("AirQuiz");
    let dialog = if success {
        dialog
            .set_description(format!("Saved {name} to your Downloads folder."))
            .set_buttons(MessageButtons::OkCancelCustom("OK".into(), SHOW.into()))
    } else {
        dialog.set_description(format!("{name} could not be saved. Check the disk is not full."))
    };
    // Created here on the main thread, as macOS requires; awaited elsewhere.
    let answer = dialog.show();
    tauri::async_runtime::spawn(async move {
        let wants_folder = matches!(answer.await, MessageDialogResult::Custom(c) if c == SHOW);
        if wants_folder
            && let Some(folder) = folder
            && let Err(error) = open::that_detached(&folder)
        {
            tracing::warn!(%error, "could not open the folder");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earlier_downloads_are_kept() {
        let folder = std::env::temp_dir().join(format!("airquiz-dl-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("temporary folder");
        let name = Some(OsStr::new("results.csv"));
        assert_eq!(free_path(&folder, name), folder.join("results.csv"));
        std::fs::write(folder.join("results.csv"), b"").expect("file");
        std::fs::write(folder.join("results (2).csv"), b"").expect("file");
        assert_eq!(free_path(&folder, name), folder.join("results (3).csv"));
        std::fs::remove_dir_all(folder).expect("clean up");
    }
}
