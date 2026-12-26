//! Keeps the calendars fresh and sends the pet out in time.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use chrono::{DateTime, Utc};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::Notify;

use crate::{
    calendar::{Event, merge},
    feeds,
    google::{self, Account, Google},
    overlay, secrets,
    settings::{FeedInfo, SettingsStore},
    windows,
};

const SYNC_GOOGLE_EVERY: Duration = Duration::from_secs(120);
/// Links return the whole calendar each time, and only change now and then.
const SYNC_FEEDS_EVERY: Duration = Duration::from_secs(300);

/// The Google account's name in [`Scheduler`] and in the keyring.
pub const GOOGLE: &str = "google";

#[derive(Default)]
pub struct Scheduler {
    /// By feed id, or [`GOOGLE`].
    sources: Mutex<HashMap<String, Source>>,
    sync_now: Notify,
}

#[derive(Clone, Default)]
pub struct Source {
    pub account: Option<String>,
    pub events: Vec<Event>,
    pub error: Option<String>,
}

impl Scheduler {
    pub fn source(&self, id: &str) -> Source {
        self.sources
            .lock()
            .unwrap()
            .get(id)
            .cloned()
            .unwrap_or_default()
    }

    /// Events of all calendars, in order.
    pub fn events(&self) -> Vec<Event> {
        let sources = self.sources.lock().unwrap();
        merge(sources.values().flat_map(|source| source.events.clone()))
    }

    pub fn sync_now(&self) {
        self.sync_now.notify_one();
    }

    pub fn set(&self, app: &AppHandle, id: &str, source: Source) {
        self.sources.lock().unwrap().insert(id.into(), source);
        status_changed(app);
    }

    pub fn remove(&self, app: &AppHandle, id: &str) {
        self.sources.lock().unwrap().remove(id);
        status_changed(app);
    }

    /// Keeps the events we know: being offline must not stop reminders.
    fn set_error(&self, app: &AppHandle, id: &str, error: String) {
        let source = self.source(id);
        let error = Some(error);
        self.set(app, id, Source { error, ..source });
    }
}

/// Tells the settings page to look again.
pub fn status_changed(app: &AppHandle) {
    let _ = app.emit("status-changed", ());
}

pub fn feed_secret(id: &str) -> String {
    format!("feed-{id}")
}

pub async fn save_account(account: &Account) -> Result<(), String> {
    let json = serde_json::to_string(account).map_err(|e| e.to_string())?;
    secrets::save(GOOGLE, json).await
}

pub fn start(app: &AppHandle) {
    tauri::async_runtime::spawn(sync_google_loop(app.clone()));
    tauri::async_runtime::spawn(sync_feeds_loop(app.clone()));
    tauri::async_runtime::spawn(remind_loop(app.clone()));
}

async fn sync_google_loop(app: AppHandle) {
    let google = app.state::<Google>();
    let scheduler = app.state::<Scheduler>();
    let mut restored = false;
    loop {
        if !restored {
            // Retried until it works: at login the keyring may not be up yet.
            match secrets::load(GOOGLE).await {
                Ok(saved) => {
                    restored = true;
                    let account = saved.and_then(|json| serde_json::from_str(&json).ok());
                    if let Some(account) = account
                        && google.account().await.is_none()
                    {
                        google.resume(account).await;
                        status_changed(&app);
                    }
                }
                Err(e) => scheduler.set_error(&app, GOOGLE, e),
            }
        }
        if google.is_connected().await {
            sync_google(&app, &google, &scheduler).await;
        }
        tokio::select! {
            () = tokio::time::sleep(SYNC_GOOGLE_EVERY) => {}
            () = scheduler.sync_now.notified() => {}
        }
    }
}

async fn sync_google(app: &AppHandle, google: &Google, scheduler: &Scheduler) {
    match google.agenda().await {
        Ok(agenda) => {
            // Unless it was disconnected while the request was running.
            if google.is_connected().await {
                let source = Source {
                    account: Some(agenda.account),
                    events: agenda.events,
                    error: None,
                };
                scheduler.set(app, GOOGLE, source);
            }
        }
        Err(google::Error::NotConnected) => {}
        Err(e @ google::Error::SignedOut) => {
            if let Some(account) = google.account().await {
                let _ = save_account(&account).await;
            }
            let error = Some(e.to_string());
            scheduler.set(
                app,
                GOOGLE,
                Source {
                    error,
                    ..Source::default()
                },
            );
            // Otherwise reminders would silently stop.
            let _ = windows::show_settings(app);
        }
        Err(e) => scheduler.set_error(app, GOOGLE, e.to_string()),
    }
}

async fn sync_feeds_loop(app: AppHandle) {
    let settings = app.state::<SettingsStore>();
    loop {
        let started = Instant::now();
        for feed in settings.get().feeds {
            sync_feed(&app, &feed).await;
        }
        tokio::time::sleep(SYNC_FEEDS_EVERY.saturating_sub(started.elapsed())).await;
    }
}

async fn sync_feed(app: &AppHandle, feed: &FeedInfo) {
    let result = async {
        let link = secrets::load(&feed_secret(&feed.id))
            .await?
            .ok_or("The link is missing. Remove this calendar and add it again.")?;
        feeds::fetch(feeds::parse_link(&link)?).await
    }
    .await;
    // Removed while it was loading.
    if !app.state::<SettingsStore>().get().feeds.contains(feed) {
        return;
    }
    let scheduler = app.state::<Scheduler>();
    match result {
        Ok(loaded) => {
            let source = Source {
                events: loaded.events,
                ..Source::default()
            };
            scheduler.set(app, &feed.id, source);
        }
        Err(e) => scheduler.set_error(app, &feed.id, e),
    }
}

async fn remind_loop(app: AppHandle) {
    let mut announced = Announced::default();
    loop {
        let settings = app.state::<SettingsStore>().get();
        let now = Utc::now();
        // Events that are still ahead when the mute ends get their reminder.
        if !settings.is_muted(now) {
            let lead = chrono::Duration::minutes(settings.lead_minutes.into());
            let events = app.state::<Scheduler>().events();
            for event in announced.take_due(&events, now, lead) {
                if let Err(e) = overlay::remind(&app, event, true).await {
                    eprintln!("could not show reminder: {e}");
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// Remembers what was already shown, so every event gets one reminder.
#[derive(Default)]
struct Announced(HashMap<String, DateTime<Utc>>);

impl Announced {
    fn take_due(
        &mut self,
        events: &[Event],
        now: DateTime<Utc>,
        lead: chrono::Duration,
    ) -> Vec<Event> {
        self.0
            .retain(|_, start| *start > now - chrono::Duration::hours(1));
        events
            .iter()
            .filter(|event| event.is_due(now, lead))
            .filter(|event| self.0.insert(event.key.clone(), event.start).is_none())
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_event_is_announced_once() {
        let now = Utc::now();
        let event = |key: &str, minutes| Event {
            key: key.into(),
            title: key.into(),
            start: now + chrono::Duration::minutes(minutes),
            join_url: None,
        };
        let events = [event("soon", 3), event("also soon", 3), event("later", 30)];
        let lead = chrono::Duration::minutes(5);
        let mut announced = Announced::default();
        assert_eq!(announced.take_due(&events, now, lead).len(), 2);
        assert!(announced.take_due(&events, now, lead).is_empty());
        let later = now + chrono::Duration::minutes(26);
        assert_eq!(announced.take_due(&events, later, lead)[0].key, "later");
    }
}
