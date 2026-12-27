//! The settings window.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::config::{APP_NAME, SETTINGS_SIZE};

/// Opens the settings window, or brings it to the front. Must not run on the
/// main thread, where creating a window deadlocks on Windows.
pub fn show_settings(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("settings") {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("index.html".into()))
        .title(APP_NAME)
        .inner_size(SETTINGS_SIZE.0, SETTINGS_SIZE.1)
        .resizable(false)
        .maximizable(false)
        .center()
        .build()?;
    Ok(())
}

pub fn show_settings_soon(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = show_settings(&app) {
            eprintln!("could not open settings: {e}");
        }
    });
}
