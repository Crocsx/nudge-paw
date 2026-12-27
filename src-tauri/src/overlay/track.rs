//! Where the pet can walk: along the bottom of all screens, as if they were one.

use tauri::WebviewWindow;

use crate::{
    config::{OVERLAY_HEIGHT, OVERLAY_WIDTH, STROLL},
    utils::random_fraction,
};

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
pub struct Track(Vec<Screen>);

/// Where the window goes for a position on the track, in physical pixels.
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

impl Track {
    /// Also returns where to start: somewhere on the primary screen.
    pub fn load(window: &WebviewWindow) -> tauri::Result<(Self, f64)> {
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
        let start = track.somewhere_on(primary.unwrap_or(0), random_fraction());
        Ok((track, start))
    }

    fn start_of(&self, screen: usize) -> f64 {
        let before: f64 = self.0[..screen].iter().map(|screen| screen.width).sum();
        before + self.0[screen].scale * OVERLAY_WIDTH / 2.0
    }

    /// `random` is between 0 and 1.
    fn somewhere_on(&self, screen: usize, random: f64) -> f64 {
        let Screen { width, scale, .. } = self.0[screen];
        self.start_of(screen) + random * (width - scale * OVERLAY_WIDTH).max(0.0)
    }

    /// The first and last position that keep the window on the screens.
    pub fn ends(&self) -> (f64, f64) {
        let first = self.start_of(0);
        let length: f64 = self.0.iter().map(|screen| screen.width).sum();
        let last = length - self.0[self.0.len() - 1].scale * OVERLAY_WIDTH / 2.0;
        (first, last.max(first))
    }

    pub fn spot(&self, position: f64) -> Spot {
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
            x: screen.left + offset - screen.scale * OVERLAY_WIDTH / 2.0,
            y: screen.bottom - screen.scale * OVERLAY_HEIGHT,
            scale: screen.scale,
        }
    }

    /// Where to stroll next: left or right, whichever `random` says, unless
    /// there is no room. `random` is between 0 and 1.
    pub fn destination(&self, from: f64, random: f64) -> f64 {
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
        assert_eq!((spot.x, spot.y), (-1920.0, 1040.0 - OVERLAY_HEIGHT));
        let spot = track.spot(last);
        assert_eq!(spot.x, 3840.0 - 2.0 * OVERLAY_WIDTH);
        assert_eq!(spot.y, 2160.0 - 2.0 * OVERLAY_HEIGHT);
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
        assert_eq!(spot.x, 3840.0 - 2.0 * OVERLAY_WIDTH);
    }
}
