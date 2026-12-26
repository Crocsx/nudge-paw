use tauri::{
    App,
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use crate::{commands, windows};

pub fn create(app: &App) -> tauri::Result<()> {
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let test = MenuItem::with_id(app, "test", "Show a test reminder", true, None::<&str>)?;
    let mute = Submenu::with_id_and_items(
        app,
        "mute",
        "Mute",
        true,
        &[
            &MenuItem::with_id(app, "mute-30", "For 30 minutes", true, None::<&str>)?,
            &MenuItem::with_id(app, "mute-60", "For 1 hour", true, None::<&str>)?,
            &MenuItem::with_id(app, "mute-120", "For 2 hours", true, None::<&str>)?,
            &MenuItem::with_id(app, "mute-tomorrow", "Until tomorrow", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "unmute", "Unmute", true, None::<&str>)?,
        ],
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Nudge Paw", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&settings, &mute, &test, &separator, &quit])?;

    let mut tray = TrayIconBuilder::new()
        .tooltip("Nudge Paw")
        .menu(&menu)
        // Linux does not report clicks and always opens the menu.
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                windows::show_settings_soon(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "settings" => windows::show_settings_soon(app),
            "test" => {
                let app = app.clone();
                tauri::async_runtime::spawn(commands::test_reminder(app));
            }
            "unmute" => log_error(commands::unmute(app.clone())),
            "quit" => app.exit(0),
            id => {
                if let Some(duration) = id.strip_prefix("mute-") {
                    // "tomorrow" is not a number of minutes.
                    log_error(commands::mute(duration.parse().ok(), app.clone()));
                }
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn log_error(result: Result<(), String>) {
    if let Err(e) = result {
        eprintln!("{e}");
    }
}
