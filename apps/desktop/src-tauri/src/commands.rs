//! What the settings page and the tray can ask for.

use chrono::{DateTime, Days, Local, NaiveTime, Utc};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::Notify;

use crate::{
    calendar::Event,
    feeds,
    google::{Client, Google},
    overlay,
    scheduler::{self, GOOGLE, Scheduler, Source},
    secrets,
    settings::{FeedInfo, Pet, Settings, SettingsStore},
    utils::random_token,
};

/// Lets the settings page give up on a sign-in the user abandoned.
#[derive(Default)]
pub struct CancelSignIn(Notify);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    google: GoogleStatus,
    feeds: Vec<FeedStatus>,
    next_event: Option<Event>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GoogleStatus {
    /// Whether signing in works without entering a client.
    has_client: bool,
    connected: bool,
    account: Option<String>,
    error: Option<String>,
}

#[derive(Serialize)]
struct FeedStatus {
    #[serde(flatten)]
    info: FeedInfo,
    error: Option<String>,
}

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
pub fn set_outfit(
    pet: Pet,
    outfit: Vec<String>,
    settings: State<'_, SettingsStore>,
) -> Result<(), String> {
    settings.update(|settings| {
        settings.outfits.insert(pet, outfit);
    })
}

/// Mutes for some minutes, or until tomorrow when none are given.
#[tauri::command]
pub fn mute(minutes: Option<u32>, app: AppHandle) -> Result<(), String> {
    let until = match minutes {
        Some(minutes) => Utc::now() + chrono::Duration::minutes(minutes.into()),
        None => tomorrow(Local::now()),
    };
    app.state::<SettingsStore>()
        .update(|settings| settings.muted_until = Some(until))?;
    overlay::clear(&app);
    scheduler::status_changed(&app);
    Ok(())
}

/// The coming midnight, or the first moment after it that exists: some places
/// change their clocks at midnight.
fn tomorrow(now: DateTime<Local>) -> DateTime<Utc> {
    let midnight = (now.date_naive() + Days::new(1)).and_time(NaiveTime::MIN);
    midnight
        .and_local_timezone(Local)
        .earliest()
        .unwrap_or_else(|| now + Days::new(1))
        .to_utc()
}

#[tauri::command]
pub fn unmute(app: AppHandle) -> Result<(), String> {
    app.state::<SettingsStore>()
        .update(|settings| settings.muted_until = None)?;
    scheduler::status_changed(&app);
    Ok(())
}

#[tauri::command]
pub async fn get_status(
    google: State<'_, Google>,
    scheduler: State<'_, Scheduler>,
    settings: State<'_, SettingsStore>,
) -> Result<Status, String> {
    let account = google.account().await;
    let source = scheduler.source(GOOGLE);
    let now = Utc::now();
    Ok(Status {
        google: GoogleStatus {
            connected: account.as_ref().is_some_and(|a| a.refresh_token.is_some()),
            has_client: account.is_some() || Client::built_in().is_some(),
            account: source.account,
            error: source.error,
        },
        feeds: settings
            .get()
            .feeds
            .into_iter()
            .map(|info| FeedStatus {
                error: scheduler.source(&info.id).error,
                info,
            })
            .collect(),
        next_event: scheduler.events().into_iter().find(|e| e.start > now),
    })
}

/// Signs in with the given client, or else the one built in, or else the
/// remembered one. Resolves once signed in (true) or cancelled (false).
#[tauri::command]
pub async fn connect_google(
    client: Option<Client>,
    app: AppHandle,
    google: State<'_, Google>,
    scheduler: State<'_, Scheduler>,
    cancel: State<'_, CancelSignIn>,
) -> Result<bool, String> {
    let client = match client {
        Some(client) => Client {
            id: client.id.trim().into(),
            secret: client.secret.trim().into(),
        },
        None => match Client::built_in() {
            Some(client) => client,
            None => google.account().await.ok_or("Enter a client ID.")?.client,
        },
    };
    let open = |url| {
        app.opener()
            .open_url(url, None::<&str>)
            .map_err(|e| e.to_string())
    };
    let account = tokio::select! {
        result = google.sign_in(client, open) => result.map_err(|e| e.to_string())?,
        () = cancel.0.notified() => return Ok(false),
    };
    let saved = scheduler::save_account(&account).await;
    scheduler.set(&app, GOOGLE, Source::default());
    scheduler.sync_now();
    saved.map_err(|e| format!("Connected, but only until you quit. {e}"))?;
    Ok(true)
}

#[tauri::command]
pub fn cancel_connect(cancel: State<'_, CancelSignIn>) {
    // Only wakes a sign-in that is waiting right now.
    cancel.0.notify_waiters();
}

#[tauri::command]
pub async fn disconnect_google(
    app: AppHandle,
    google: State<'_, Google>,
    scheduler: State<'_, Scheduler>,
) -> Result<(), String> {
    google.sign_out().await;
    scheduler.remove(&app, GOOGLE);
    match google.account().await {
        Some(account) => scheduler::save_account(&account).await,
        None => Ok(()),
    }
}

/// Adds a calendar by its iCal link, after checking that the link works.
#[tauri::command]
pub async fn add_feed(
    link: String,
    app: AppHandle,
    scheduler: State<'_, Scheduler>,
    settings: State<'_, SettingsStore>,
) -> Result<(), String> {
    let url = feeds::parse_link(&link)?;
    let host = url.host_str().unwrap_or("Calendar").to_owned();
    let feed = feeds::fetch(url.clone()).await?;
    let info = FeedInfo {
        id: random_token(),
        name: feed.name.unwrap_or(host),
    };
    secrets::save(&scheduler::feed_secret(&info.id), url.into()).await?;
    settings.update(|settings| settings.feeds.push(info.clone()))?;
    let source = Source {
        events: feed.events,
        ..Source::default()
    };
    scheduler.set(&app, &info.id, source);
    Ok(())
}

#[tauri::command]
pub async fn remove_feed(
    id: String,
    app: AppHandle,
    scheduler: State<'_, Scheduler>,
    settings: State<'_, SettingsStore>,
) -> Result<(), String> {
    settings.update(|settings| settings.feeds.retain(|feed| feed.id != id))?;
    scheduler.remove(&app, &id);
    secrets::clear(&scheduler::feed_secret(&id)).await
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

/// Shows up even when muted: it was asked for.
#[tauri::command]
pub async fn test_reminder(app: AppHandle) -> Result<(), String> {
    let start = Utc::now() + chrono::Duration::minutes(5);
    let event = Event::new("test", Some("Test reminder"), start, None);
    overlay::remind(&app, event, false)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tomorrow_is_the_coming_midnight() {
        let now = Local::now();
        let midnight = tomorrow(now).with_timezone(&Local);
        assert!(midnight > now);
        assert_eq!(midnight.date_naive(), now.date_naive() + Days::new(1));
    }
}
