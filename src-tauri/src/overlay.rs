//! The small transparent window the pet lives in. Only this window moves
//! across the screens, and only the pet and its speech bubble take the mouse, so
//! the rest of the desktop stays clickable.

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

use crate::{
    calendar::Event,
    scheduler,
    settings::{Pet, SettingsStore},
};

const LABEL: &str = "overlay";
const WIDTH: f64 = 340.0;
const HEIGHT: f64 = 260.0;
/// Logical pixels per second.
const SPEED: f64 = 90.0;
/// How fast it gets up or down to a screen whose bottom is elsewhere.
const CLIMB_SPEED: f64 = 900.0;
/// How far it strolls before it rests, in logical pixels.
const STROLL: (f64, f64) = (250.0, 1100.0);
/// How long it rests between strolls, in seconds.
const REST: (f64, f64) = (2.0, 7.0);
/// It stays at least this long, also when the event is already starting.
const MIN_STAY: chrono::Duration = chrono::Duration::seconds(60);
/// How long a reminder is shown before the next one that waits gets a turn.
const TURN: Duration = Duration::from_secs(30);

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

/// A screen's floor, in physical pixels.
#[derive(Clone, Copy)]
struct Screen {
    left: f64,
    width: f64,
    bottom: f64,
    scale: f64,
}

/// The floors of all screens in a row. A position on it is where the middle of
/// the window is, counted from the left end.
struct Track(Vec<Screen>);

/// Where the window goes for a position on the track, in physical pixels.
struct Spot {
    x: f64,
    y: f64,
    scale: f64,
}

impl Track {
    /// Also returns where to start: somewhere on the primary screen.
    fn load(window: &WebviewWindow) -> tauri::Result<(Self, f64)> {
        let mut monitors = window.available_monitors()?;
        monitors.sort_by_key(|monitor| (monitor.position().x, monitor.position().y));
        if monitors.is_empty() {
            return Err(tauri::Error::WindowNotFound);
        }
        let primary = window.primary_monitor()?.and_then(|primary| {
            monitors
                .iter()
                .position(|monitor| monitor.position() == primary.position())
        });
        let screens = monitors
            .iter()
            .map(|monitor| {
                let area = monitor.work_area();
                Screen {
                    left: area.position.x.into(),
                    width: area.size.width.into(),
                    bottom: f64::from(area.position.y) + f64::from(area.size.height),
                    scale: monitor.scale_factor(),
                }
            })
            .collect();
        let track = Self(screens);
        let start = track.somewhere_on(primary.unwrap_or(0), random());
        Ok((track, start))
    }

    fn start_of(&self, screen: usize) -> f64 {
        let before: f64 = self.0[..screen].iter().map(|screen| screen.width).sum();
        before + self.0[screen].scale * WIDTH / 2.0
    }

    /// `random` is between 0 and 1.
    fn somewhere_on(&self, screen: usize, random: f64) -> f64 {
        let Screen { width, scale, .. } = self.0[screen];
        self.start_of(screen) + random * (width - scale * WIDTH).max(0.0)
    }

    /// The first and last position that keep the window on the screens.
    fn ends(&self) -> (f64, f64) {
        let first = self.start_of(0);
        let length: f64 = self.0.iter().map(|screen| screen.width).sum();
        let last = length - self.0[self.0.len() - 1].scale * WIDTH / 2.0;
        (first, last.max(first))
    }

    fn spot(&self, position: f64) -> Spot {
        let mut offset = position;
        let mut screen = self.0[0];
        for next in &self.0[1..] {
            if offset < screen.width {
                break;
            }
            offset -= screen.width;
            screen = *next;
        }
        Spot {
            x: screen.left + offset - screen.scale * WIDTH / 2.0,
            y: screen.bottom - screen.scale * HEIGHT,
            scale: screen.scale,
        }
    }

    /// Where to stroll next: left or right, whichever `random` says, unless
    /// there is no room. `random` is between 0 and 1.
    fn destination(&self, from: f64, random: f64) -> f64 {
        let (first, last) = self.ends();
        let sideways = random * 2.0 - 1.0;
        let distance = STROLL.0 + sideways.abs() * (STROLL.1 - STROLL.0);
        let step = (distance * self.spot(from).scale).copysign(sideways);
        if (first..=last).contains(&(from + step)) {
            from + step
        } else if (first..=last).contains(&(from - step)) {
            from - step
        } else if from - first > last - from {
            first
        } else {
            last
        }
    }
}

/// Between 0 and 1.
fn random() -> f64 {
    let mut bytes = [0u8; 4];
    getrandom::fill(&mut bytes).expect("system randomness");
    f64::from(u32::from_le_bytes(bytes)) / f64::from(u32::MAX)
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
        if let Err(e) = settings.update(|settings| settings.walks += 1) {
            eprintln!("{e}");
        }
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
    let mut target = track.destination(position, random());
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
                target = track.destination(position, random());
            }
        } else {
            let step = SPEED * track.spot(position).scale * elapsed;
            position = approach(position, target, step);
            let spot = track.spot(position);
            y = approach(y, spot.y, CLIMB_SPEED * spot.scale * elapsed);
            place(&window, spot.x, y)?;
            if position == target && y == spot.y {
                resting = REST.0 + random() * (REST.1 - REST.0);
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

fn approach(from: f64, to: f64, step: f64) -> f64 {
    from + (to - from).clamp(-step, step)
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

    /// A laptop next to a larger screen with twice the scale.
    fn two_screens() -> Track {
        Track(vec![
            Screen {
                left: -1920.0,
                width: 1920.0,
                bottom: 1040.0,
                scale: 1.0,
            },
            Screen {
                left: 0.0,
                width: 3840.0,
                bottom: 2160.0,
                scale: 2.0,
            },
        ])
    }

    #[test]
    fn walks_from_one_screen_to_the_next() {
        let track = two_screens();
        let (first, last) = track.ends();
        let spot = track.spot(first);
        assert_eq!((spot.x, spot.y), (-1920.0, 1040.0 - HEIGHT));
        let spot = track.spot(last);
        assert_eq!(spot.x, 3840.0 - 2.0 * WIDTH);
        assert_eq!(spot.y, 2160.0 - 2.0 * HEIGHT);
        // The middle of the window decides which screen it is on.
        assert_eq!(track.spot(1919.0).scale, 1.0);
        assert_eq!(track.spot(1920.0).scale, 2.0);
        assert_eq!(track.spot(track.start_of(1)).x, 0.0);
    }

    #[test]
    fn strolls_go_both_ways_and_stay_on_the_screens() {
        let track = two_screens();
        let (first, last) = track.ends();
        for from in [first, 1000.0, 1920.0, 3000.0, last] {
            for random in [0.0, 0.2, 0.5, 0.8, 1.0] {
                let to = track.destination(from, random);
                assert!((first..=last).contains(&to));
                assert!((to - from).abs() >= STROLL.0);
            }
        }
        assert!(track.destination(3000.0, 0.4) < 3000.0);
        assert!(track.destination(3000.0, 0.6) > 3000.0);
        // Turns around when there is no room.
        assert!(track.destination(first, 0.2) > first);
        assert!(track.destination(last, 0.8) < last);
    }

    #[test]
    fn appears_within_the_primary_screen() {
        let track = two_screens();
        assert_eq!(track.spot(track.somewhere_on(1, 0.0)).x, 0.0);
        let spot = track.spot(track.somewhere_on(1, 1.0));
        assert_eq!(spot.x, 3840.0 - 2.0 * WIDTH);
    }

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
