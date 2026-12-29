//! The macOS menu bar. Its Quit goes through the window, so that Cmd+Q asks the
//! same question as the close button, and Edit makes copy and paste work.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem as Item, Submenu};
use tauri::{AppHandle, Manager};

use crate::MAIN_WINDOW;

const QUIT: &str = "quit";

pub(crate) fn install(app: &AppHandle) -> tauri::Result<()> {
    let quit = MenuItem::with_id(app, QUIT, "Quit AirQuiz", true, Some("CmdOrCtrl+Q"))?;
    let program = Submenu::with_items(
        app,
        "AirQuiz",
        true,
        &[
            &Item::about(app, None, None)?,
            &Item::separator(app)?,
            &Item::hide(app, None)?,
            &Item::hide_others(app, None)?,
            &Item::separator(app)?,
            &quit,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &Item::undo(app, None)?,
            &Item::redo(app, None)?,
            &Item::separator(app)?,
            &Item::cut(app, None)?,
            &Item::copy(app, None)?,
            &Item::paste(app, None)?,
            &Item::select_all(app, None)?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[&Item::minimize(app, None)?, &Item::fullscreen(app, None)?],
    )?;
    app.set_menu(Menu::with_items(app, &[&program, &edit, &window])?)?;
    app.on_menu_event(|app, event| {
        if event.id() == QUIT
            && let Some(window) = app.get_webview_window(MAIN_WINDOW)
            && let Err(error) = window.close()
        {
            tracing::warn!(%error, "could not close the window");
        }
    });
    Ok(())
}
