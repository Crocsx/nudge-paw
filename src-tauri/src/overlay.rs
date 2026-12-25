//! The small transparent window the pet lives in. Only this window moves
//! across the screen, so the rest of the desktop stays clickable.

use std::{
    collections::VecDeque,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tauri_plugin_opener::OpenerExt;
use tokio::time::{Instant, MissedTickBehavior, interval};

use crate::{
    calendar::Event,
    settings::{Pet, SettingsStore},
};

const LABEL: &str = "overlay";
const WIDTH: f64 = 340.0;
const HEIGHT: f64 = 230.0;
/// Logical pixels per second.
const SPEED: f64 = 90.0;

#[derive(Default)]
pub struct Overlay {
    queue: Mutex<VecDeque<Event>>,
    current: Mutex<Option<Event>>,
    paused: AtomicBool,
    dismissed: AtomicBool,
}

#[derive(Serialize)]
pub struct Reminder {
    event: Event,
    pet: Pet,
}

/// Queues a reminder; several at once are shown one after the other. Must not
/// run on the main thread, where creating a window deadlocks on Windows.
pub async fn remind(app: &AppHandle, event: Event) -> tauri::Result<()> {
    let overlay = app.state::<Overlay>();
    overlay.queue.lock().unwrap().push_back(event);
    if app.get_webview_window(LABEL).is_none() {
        // The page asks for its first reminder once it has loaded.
        create(app)?;
    } else {
        app.emit_to(LABEL, "reminder-added", ())?;
    }
    Ok(())
}

/// Sends the pet away and drops everything that is waiting.
pub fn clear(app: &AppHandle) {
    let overlay = app.state::<Overlay>();
    overlay.queue.lock().unwrap().clear();
    overlay.dismissed.store(true, Ordering::Relaxed);
}

fn create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("overlay".into()))
        .title("Nudge Paw reminder")
        .inner_size(WIDTH, HEIGHT)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .focused(false)
        .focusable(false)
        .accept_first_mouse(true)
        .visible(false)
        .build()
}

/// Where the walk starts and ends, in physical pixels.
struct Path {
    from: f64,
    to: f64,
    y: f64,
    speed: f64,
}

fn path(window: &WebviewWindow) -> tauri::Result<Path> {
    let monitor = match window.primary_monitor()? {
        Some(monitor) => Some(monitor),
        None => window.available_monitors()?.into_iter().next(),
    };
    let monitor = monitor.ok_or(tauri::Error::WindowNotFound)?;
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let left = f64::from(area.position.x);
    let bottom = f64::from(area.position.y) + f64::from(area.size.height);
    Ok(Path {
        from: left,
        to: left + (f64::from(area.size.width) - WIDTH * scale).max(0.0),
        y: bottom - HEIGHT * scale,
        speed: SPEED * scale,
    })
}

fn place(window: &WebviewWindow, x: f64, y: f64) -> tauri::Result<()> {
    window.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32))
}

/// Puts the window at the start of the walk with the next reminder, or hides
/// it when there is none.
#[tauri::command]
pub async fn next_reminder(
    window: WebviewWindow,
    overlay: State<'_, Overlay>,
    settings: State<'_, SettingsStore>,
) -> tauri::Result<Option<Reminder>> {
    let event = overlay.queue.lock().unwrap().pop_front();
    *overlay.current.lock().unwrap() = event.clone();
    overlay.paused.store(false, Ordering::Relaxed);
    overlay.dismissed.store(false, Ordering::Relaxed);

    let Some(event) = event else {
        window.hide()?;
        return Ok(None);
    };
    let path = path(&window)?;
    place(&window, path.from, path.y)?;
    window.show()?;
    // Some window managers pick their own spot when a window appears.
    place(&window, path.from, path.y)?;
    Ok(Some(Reminder {
        event,
        pet: settings.get().pet,
    }))
}

/// Walks the window across the screen. Resolves when it has arrived (true) or
/// was dismissed on the way (false).
#[tauri::command]
pub async fn walk(window: WebviewWindow, overlay: State<'_, Overlay>) -> tauri::Result<bool> {
    let path = path(&window)?;
    let mut x = path.from;
    let mut ticks = interval(Duration::from_millis(16));
    ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut last = Instant::now();
    while x < path.to {
        ticks.tick().await;
        // Capped so the pet does not jump after a hiccup.
        let elapsed = last.elapsed().as_secs_f64().min(0.1);
        last = Instant::now();
        if overlay.dismissed.load(Ordering::Relaxed) {
            return Ok(false);
        }
        if !overlay.paused.load(Ordering::Relaxed) {
            x = (x + path.speed * elapsed).min(path.to);
            place(&window, x, path.y)?;
        }
    }
    Ok(true)
}

#[tauri::command]
pub fn set_paused(paused: bool, overlay: State<'_, Overlay>) {
    overlay.paused.store(paused, Ordering::Relaxed);
}

#[tauri::command]
pub fn dismiss(overlay: State<'_, Overlay>) {
    overlay.dismissed.store(true, Ordering::Relaxed);
}

/// Opens the current event's meeting link.
#[tauri::command]
pub fn join(app: AppHandle, overlay: State<'_, Overlay>) -> Result<(), String> {
    let url = overlay
        .current
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|event| event.join_url.clone());
    if let Some(url) = url {
        app.opener()
            .open_url(url, None::<&str>)
            .map_err(|e| e.to_string())?;
    }
    overlay.dismissed.store(true, Ordering::Relaxed);
    Ok(())
}
