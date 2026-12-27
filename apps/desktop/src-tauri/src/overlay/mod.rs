//! The small transparent window the pet lives in. Only this window moves
//! across the screens, and only the pet and its speech bubble take the mouse, so
//! the rest of the desktop stays clickable.

mod track;

use std::{
    collections::VecDeque,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tauri_plugin_opener::OpenerExt;
use tokio::time::{Instant, MissedTickBehavior, interval};

use self::track::Track;
use crate::{
    calendar::Event,
    config::{
        APP_NAME, CLIMB_SPEED, MIN_STAY, OVERLAY_HEIGHT, OVERLAY_WIDTH, REST, TURN, WALK_SPEED,
    },
    scheduler,
    settings::{Pet, SettingsStore},
    utils::{approach, log_error, random_fraction},
};

const LABEL: &str = "overlay";

#[derive(Default)]
pub struct Overlay {
    queue: Mutex<VecDeque<Waiting>>,
    current: Mutex<Option<Waiting>>,
    /// The parts of the window that take the mouse.
    solid: Mutex<Vec<Area>>,
    paused: AtomicBool,
    dismissed: AtomicBool,
    /// Where on the track the pet appeared.
    start: Mutex<f64>,
}

/// In logical pixels, from the top left of the window.
#[derive(Clone, Copy, Deserialize)]
pub struct Area {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Area {
    fn contains(&self, x: f64, y: f64) -> bool {
        (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.height).contains(&y)
    }
}

#[derive(Clone)]
struct Waiting {
    event: Event,
    /// Whether it counts as a walk. Tests do not.
    counts: bool,
    /// When the pet stops reminding. Set once it was shown.
    leaves_at: Option<DateTime<Utc>>,
}

impl Waiting {
    /// Marks it as shown. Returns whether that is a new walk: later turns of
    /// the same reminder are not.
    fn show(&mut self, now: DateTime<Utc>) -> bool {
        let first_time = self.leaves_at.is_none();
        self.leaves_at
            .get_or_insert_with(|| leaves_at(self.event.start, now));
        first_time && self.counts
    }
}

/// What the page has to know to draw the pet.
#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Motion {
    faces_left: bool,
    resting: bool,
}

#[derive(Serialize)]
pub struct Reminder {
    event: Event,
    pet: Pet,
    outfit: Vec<String>,
}

/// Queues a reminder; several at once take turns. Must not run on the
/// main thread, where creating a window deadlocks on Windows.
pub async fn remind(app: &AppHandle, event: Event, counts: bool) -> tauri::Result<()> {
    let overlay = app.state::<Overlay>();
    overlay.queue.lock().unwrap().push_back(Waiting {
        event,
        counts,
        leaves_at: None,
    });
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
        .title(format!("{APP_NAME} reminder"))
        .inner_size(OVERLAY_WIDTH, OVERLAY_HEIGHT)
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

fn leaves_at(start: DateTime<Utc>, now: DateTime<Utc>) -> DateTime<Utc> {
    start.max(now + MIN_STAY)
}

fn place(window: &WebviewWindow, x: f64, y: f64) -> tauri::Result<()> {
    window.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32))
}

/// Puts the window where the pet appears with the next reminder, or hides it
/// when there is none.
#[tauri::command]
pub async fn next_reminder(
    window: WebviewWindow,
    overlay: State<'_, Overlay>,
    settings: State<'_, SettingsStore>,
) -> tauri::Result<Option<Reminder>> {
    let mut next = overlay.queue.lock().unwrap().pop_front();
    let new_walk = next.as_mut().is_some_and(|next| next.show(Utc::now()));
    *overlay.current.lock().unwrap() = next.clone();
    overlay.paused.store(false, Ordering::Relaxed);
    overlay.dismissed.store(false, Ordering::Relaxed);

    let Some(Waiting { event, .. }) = next else {
        window.hide()?;
        return Ok(None);
    };
    let (track, start) = Track::load(&window)?;
    *overlay.start.lock().unwrap() = start;
    let spot = track.spot(start);
    place(&window, spot.x, spot.y)?;
    window.show()?;
    // Some window managers pick their own spot when a window appears.
    place(&window, spot.x, spot.y)?;
    if new_walk {
        log_error(settings.update(|settings| settings.walks += 1));
        scheduler::status_changed(window.app_handle());
    }
    let settings = settings.get();
    Ok(Some(Reminder {
        event,
        pet: settings.pet,
        outfit: settings
            .outfits
            .get(&settings.pet)
            .cloned()
            .unwrap_or_default(),
    }))
}

/// Strolls and rests on all screens. Resolves when the reminder is over: it
/// was dismissed, its time is up, or it is another one's turn.
#[tauri::command]
pub async fn walk(window: WebviewWindow, overlay: State<'_, Overlay>) -> tauri::Result<()> {
    let Some(current) = overlay.current.lock().unwrap().clone() else {
        return Ok(());
    };
    let (mut track, _) = Track::load(&window)?;
    let mut position = *overlay.start.lock().unwrap();
    let mut y = track.spot(position).y;
    let mut target = track.destination(position, random_fraction());
    let mut resting = 0.0;
    let mut motion = None;
    let mut clicks_through = None;
    let mut ticks = interval(Duration::from_millis(16));
    ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let started = Instant::now();
    let mut last = started;
    loop {
        ticks.tick().await;
        // Capped so the pet does not jump after a hiccup.
        let elapsed = last.elapsed().as_secs_f64().min(0.1);
        last = Instant::now();
        if overlay.dismissed.load(Ordering::Relaxed) {
            return Ok(());
        }
        if !cfg!(target_os = "linux") {
            let through = !is_pointed_at(&window, &overlay)?;
            if clicks_through != Some(through) {
                clicks_through = Some(through);
                window.set_ignore_cursor_events(through)?;
            }
        }
        if overlay.paused.load(Ordering::Relaxed) {
            continue;
        }
        if current.leaves_at.is_none_or(|time| time <= Utc::now()) {
            return Ok(());
        }
        if started.elapsed() >= TURN {
            let mut queue = overlay.queue.lock().unwrap();
            if !queue.is_empty() {
                queue.push_back(current);
                return Ok(());
            }
        }

        if resting > 0.0 {
            resting -= elapsed;
            if resting <= 0.0 {
                // Screens may have come or gone.
                track = Track::load(&window)?.0;
                let (first, last) = track.ends();
                position = position.clamp(first, last);
                target = track.destination(position, random_fraction());
            }
        } else {
            let step = WALK_SPEED * track.spot(position).scale * elapsed;
            position = approach(position, target, step);
            let spot = track.spot(position);
            y = approach(y, spot.y, CLIMB_SPEED * spot.scale * elapsed);
            place(&window, spot.x, y)?;
            if position == target && y == spot.y {
                resting = REST.0 + random_fraction() * (REST.1 - REST.0);
            }
        }

        let faces_left = if position == target {
            motion.is_some_and(|motion: Motion| motion.faces_left)
        } else {
            target < position
        };
        let next = Motion {
            faces_left,
            resting: resting > 0.0,
        };
        if motion != Some(next) {
            motion = Some(next);
            window.emit_to(LABEL, "motion", next)?;
        }
    }
}

/// Sets the parts of the window that take the mouse; clicks elsewhere go to
/// whatever is behind it.
#[tauri::command]
pub fn set_solid(
    areas: Vec<Area>,
    window: WebviewWindow,
    overlay: State<'_, Overlay>,
) -> tauri::Result<()> {
    #[cfg(target_os = "linux")]
    {
        let (window, areas) = (window.clone(), areas.clone());
        window.clone().run_on_main_thread(move || {
            if let Err(e) = shape_input(&window, &areas) {
                eprintln!("could not make the reminder click-through: {e}");
            }
        })?;
    }
    // Elsewhere `walk` watches the mouse.
    #[cfg(not(target_os = "linux"))]
    let _ = window;
    *overlay.solid.lock().unwrap() = areas;
    Ok(())
}

/// Leaves it to the window system. Under XWayland an app cannot see the mouse
/// outside its own windows, so watching it would not work.
#[cfg(target_os = "linux")]
fn shape_input(window: &WebviewWindow, areas: &[Area]) -> tauri::Result<()> {
    use gtk::{
        cairo::{RectangleInt, Region},
        prelude::WidgetExt,
    };

    let areas: Vec<_> = areas
        .iter()
        .map(|area| {
            RectangleInt::new(
                area.x.floor() as i32,
                area.y.floor() as i32,
                area.width.ceil() as i32,
                area.height.ceil() as i32,
            )
        })
        .collect();
    window
        .gtk_window()?
        .input_shape_combine_region(Some(&Region::create_rectangles(&areas)));
    Ok(())
}

fn is_pointed_at(window: &WebviewWindow, overlay: &Overlay) -> tauri::Result<bool> {
    let mouse = window.cursor_position()?;
    let corner = window.inner_position()?;
    let scale = window.scale_factor()?;
    let x = (mouse.x - f64::from(corner.x)) / scale;
    let y = (mouse.y - f64::from(corner.y)) / scale;
    let solid = overlay.solid.lock().unwrap();
    Ok(solid.iter().any(|area| area.contains(x, y)))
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
        .and_then(|current| current.event.join_url.clone());
    if let Some(url) = url {
        app.opener()
            .open_url(url, None::<&str>)
            .map_err(|e| e.to_string())?;
    }
    overlay.dismissed.store(true, Ordering::Relaxed);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_first_showing_of_a_real_event_is_a_walk() {
        let now = Utc::now();
        let waiting = |counts| Waiting {
            event: Event::new("event", None, now, None),
            counts,
            leaves_at: None,
        };
        let mut real = waiting(true);
        assert!(real.show(now));
        assert!(!real.show(now));
        assert!(!waiting(false).show(now));
    }

    #[test]
    fn stays_until_the_start_but_never_leaves_at_once() {
        let now = Utc::now();
        let later = now + chrono::Duration::minutes(5);
        assert_eq!(leaves_at(later, now), later);
        assert_eq!(leaves_at(now, now), now + MIN_STAY);
    }
}
