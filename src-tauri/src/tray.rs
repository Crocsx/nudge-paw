use tauri::{
    App,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use crate::{commands, windows};

pub fn create(app: &App) -> tauri::Result<()> {
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let test = MenuItem::with_id(app, "test", "Show a test reminder", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Nudge Paw", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&settings, &test, &separator, &quit])?;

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
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
