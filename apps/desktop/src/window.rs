//! The teacher's window, and any extra window the app opens for itself.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use tauri::webview::{NewWindowFeatures, NewWindowResponse};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry};

use crate::navigation::{self, Verdict};
use crate::{MAIN_WINDOW, downloads};

static POPUPS: AtomicU32 = AtomicU32::new(0);

pub(crate) fn open(app: &AppHandle, server: SocketAddr, data_dir: &Path) -> tauri::Result<()> {
    let origin = Url::parse(&format!("http://{server}")).map_err(tauri::Error::InvalidUrl)?;
    let mut page = origin.clone();
    page.set_path("/teacher");

    guarded(app, MAIN_WINDOW, WebviewUrl::External(page), &origin)
        // Cookies and local storage travel with a portable copy.
        .data_directory(data_dir.join("webview"))
        .inner_size(1120.0, 720.0)
        .min_inner_size(380.0, 560.0)
        .center()
        .prevent_overflow()
        .build()?;
    Ok(())
}

/// Brings the window forward when AirQuiz is started a second time.
pub(crate) fn focus(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        // Best effort: some Linux desktops refuse to move focus.
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// A window that can only show the app: links elsewhere leave for the browser.
fn guarded<'a>(
    app: &'a AppHandle,
    label: &str,
    url: WebviewUrl,
    origin: &Url,
) -> WebviewWindowBuilder<'a, Wry, AppHandle> {
    let navigation_origin = origin.clone();
    let popup_origin = origin.clone();
    let popup_app = app.clone();
    WebviewWindowBuilder::new(app, label, url)
        .title("AirQuiz")
        // Tauri's own file-drop handling would swallow the page's drag and drop.
        .disable_drag_drop_handler()
        .zoom_hotkeys_enabled(true)
        .on_navigation(move |url| {
            let verdict = navigation::judge(url, &navigation_origin);
            navigation::open_outside(url, &verdict);
            verdict == Verdict::Stay
        })
        .on_new_window(move |url, features| new_window(&popup_app, &popup_origin, &url, features))
        .on_download(downloads::handler())
}

fn new_window(
    app: &AppHandle,
    origin: &Url,
    url: &Url,
    features: NewWindowFeatures,
) -> NewWindowResponse<Wry> {
    let verdict = navigation::judge(url, origin);
    navigation::open_outside(url, &verdict);
    if verdict != Verdict::Stay {
        return NewWindowResponse::Deny;
    }
    match popup(app, origin, features) {
        Ok(window) => NewWindowResponse::Create { window },
        Err(error) => {
            tracing::warn!(%error, "could not open a second window");
            NewWindowResponse::Deny
        }
    }
}

fn popup(app: &AppHandle, origin: &Url, features: NewWindowFeatures) -> tauri::Result<WebviewWindow> {
    let label = format!("popup-{}", POPUPS.fetch_add(1, Ordering::Relaxed));
    // The webview loads the requested page itself once the window is handed back.
    let blank = Url::parse("about:blank").map_err(tauri::Error::InvalidUrl)?;
    guarded(app, &label, WebviewUrl::External(blank), origin).window_features(features).build()
}
