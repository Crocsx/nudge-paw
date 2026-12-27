//! The fixed values of the app. Values only: logic goes to `utils` or the module
//! that needs it.

use std::time::Duration;

use chrono::Duration as TimeSpan;

// App
pub const APP_NAME: &str = "Nudge Paw";
pub const KEYRING_SERVICE: &str = "com.crocsx.nudge-paw";
pub const SETTINGS_FILE: &str = "settings.json";
/// The settings page is laid out for exactly this size.
pub const SETTINGS_SIZE: (f64, f64) = (460.0, 700.0);
pub const DEFAULT_LEAD_MINUTES: u32 = 5;
pub const MAX_LEAD_MINUTES: u32 = 60;

// Google
/// Set when building a release. The secret can be read from the app: Google
/// does not count on desktop apps keeping it, PKCE protects the sign-in.
pub const GOOGLE_CLIENT_ID: Option<&str> = option_env!("GOOGLE_CLIENT_ID");
pub const GOOGLE_CLIENT_SECRET: Option<&str> = option_env!("GOOGLE_CLIENT_SECRET");
pub const GOOGLE_SCOPE: &str = "https://www.googleapis.com/auth/calendar.readonly";
pub const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
pub const GOOGLE_REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";
pub const GOOGLE_CALENDAR_URL: &str = "https://www.googleapis.com/calendar/v3";

// Microsoft
/// Set when building a release. Not a secret.
pub const MICROSOFT_CLIENT_ID: Option<&str> = option_env!("MICROSOFT_CLIENT_ID");
/// `offline_access` keeps the user signed in.
pub const MICROSOFT_SCOPE: &str = "offline_access https://graph.microsoft.com/Calendars.Read";
pub const MICROSOFT_LOGIN_URL: &str = "https://login.microsoftonline.com";
/// Accepts company and personal accounts.
pub const MICROSOFT_ANY_TENANT: &str = "common";
pub const MICROSOFT_GRAPH_URL: &str = "https://graph.microsoft.com/v1.0";

// Calendars
pub const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(300);
pub const ACCOUNT_TIMEOUT: Duration = Duration::from_secs(20);
pub const SYNC_ACCOUNTS_EVERY: Duration = Duration::from_secs(120);
/// Less often than accounts: a link returns the whole calendar each time.
pub const SYNC_FEEDS_EVERY: Duration = Duration::from_secs(300);
pub const FEED_TIMEOUT: Duration = Duration::from_secs(30);
/// How far ahead calendars are read: today, plus the longest lead time.
pub const LOOK_AHEAD: TimeSpan = TimeSpan::hours(25);
/// An event is still announced this long after it started, e.g. when the
/// computer was just woken up.
pub const LATE_REMINDER: TimeSpan = TimeSpan::seconds(60);
/// More than any calendar repeats an event within a day, for the rare rules
/// that repeat more often than daily.
pub const SUB_DAILY_LIMIT: usize = 20_000;
/// Sites whose links in a description are taken as the meeting's.
pub const MEETING_SITES: [&str; 5] = [
    "meet.google.com",
    "zoom.us",
    "teams.microsoft.com",
    "teams.live.com",
    "webex.com",
];

// Overlay. Lengths are in logical pixels.
pub const OVERLAY_WIDTH: f64 = 340.0;
pub const OVERLAY_HEIGHT: f64 = 260.0;
/// Per second.
pub const WALK_SPEED: f64 = 90.0;
/// How fast it gets up or down to a screen whose bottom is elsewhere.
pub const CLIMB_SPEED: f64 = 900.0;
/// The shortest and longest stroll before it rests.
pub const STROLL: (f64, f64) = (250.0, 1100.0);
/// The shortest and longest rest, in seconds.
pub const REST: (f64, f64) = (2.0, 7.0);
/// It stays at least this long, also when the event is already starting.
pub const MIN_STAY: TimeSpan = TimeSpan::seconds(60);
/// How long a reminder is shown before the next one that waits gets a turn.
pub const TURN: Duration = Duration::from_secs(30);
