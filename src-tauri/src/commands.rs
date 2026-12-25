//! What the settings page can ask for.

use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

use crate::settings::{Pet, Settings, SettingsStore};

#[tauri::command]
pub fn get_settings(settings: State<'_, SettingsStore>) -> Settings {
    settings.get()
}

#[tauri::command]
pub fn save_preferences(
    pet: Pet,
    lead_minutes: u32,
    settings: State<'_, SettingsStore>,
) -> Result<(), String> {
    settings.update(|settings| {
        settings.pet = pet;
        settings.lead_minutes = lead_minutes;
    })
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_autostart(enabled: bool, app: AppHandle) -> Result<(), String> {
    let autolaunch = app.autolaunch();
    if enabled {
        autolaunch.enable()
    } else {
        autolaunch.disable()
    }
    .map_err(|e| e.to_string())
}
