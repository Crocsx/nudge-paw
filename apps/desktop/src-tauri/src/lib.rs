mod calendar;
mod commands;
mod config;
mod feeds;
mod google;
mod microsoft;
mod oauth;
mod overlay;
mod scheduler;
mod secrets;
mod settings;
mod tray;
mod utils;
mod windows;

use tauri::{Manager, RunEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be registered first. Starting the app again opens settings.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::show_settings_soon(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_preferences,
            commands::set_outfit,
            commands::mute,
            commands::unmute,
            commands::get_status,
            commands::connect,
            commands::cancel_connect,
            commands::disconnect,
            commands::add_feed,
            commands::remove_feed,
            commands::get_autostart,
            commands::set_autostart,
            commands::test_reminder,
            overlay::next_reminder,
            overlay::walk,
            overlay::set_solid,
            overlay::set_paused,
            overlay::dismiss,
            overlay::join,
        ])
        .setup(|app| {
            let path = app.path().app_config_dir()?.join(config::SETTINGS_FILE);
            let (settings, first_launch) = settings::SettingsStore::load(path);
            if first_launch {
                settings.update(|_| {})?;
            }
            app.manage(settings);
            app.manage(oauth::Connection::new(google::Google::default()));
            app.manage(oauth::Connection::new(microsoft::Microsoft::default()));
            app.manage(scheduler::Scheduler::default());
            app.manage(overlay::Overlay::default());

            tray::create(app)?;
            scheduler::start(app.handle());
            if first_launch {
                windows::show_settings_soon(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            // Closing the last window keeps the app in the tray; only an
            // explicit exit (which has a code) ends it.
            if let RunEvent::ExitRequested { api, code, .. } = event
                && code.is_none()
            {
                api.prevent_exit();
            }
        });
}
