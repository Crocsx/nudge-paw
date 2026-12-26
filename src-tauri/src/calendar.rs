//! Which calendar entries deserve a reminder, and when.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

/// An event is still worth announcing this long after it started, e.g. when
/// the computer was just woken up.
const GRACE: Duration = Duration::seconds(60);

/// How far ahead calendars are read: today, plus the longest lead time.
pub const LOOK_AHEAD: Duration = Duration::hours(25);

/// Sites whose links in a description are taken as the meeting's.
const MEETING_SITES: [&str; 5] = [
    "meet.google.com",
    "zoom.us",
    "teams.microsoft.com",
    "teams.live.com",
    "webex.com",
];

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    /// Same meeting in two calendars gives the same key; a moved meeting gives
    /// a new one, so it is announced again.
    pub key: String,
    pub title: String,
    pub start: DateTime<Utc>,
    pub join_url: Option<String>,
}

impl Event {
    pub fn new(
        uid: &str,
        title: Option<&str>,
        start: DateTime<Utc>,
        join_url: Option<String>,
    ) -> Self {
        Self {
            key: format!("{uid}|{}", start.timestamp()),
            title: title
                .map(str::trim)
                .filter(|title| !title.is_empty())
                .unwrap_or("Untitled event")
                .into(),
            start,
            join_url,
        }
    }

    pub fn is_due(&self, now: DateTime<Utc>, lead: Duration) -> bool {
        now >= self.start - lead && now < self.start + GRACE
    }
}

/// The parts of Google's event resource we use.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawEvent {
    id: String,
    #[serde(rename = "iCalUID")]
    ical_uid: Option<String>,
    status: Option<String>,
    summary: Option<String>,
    location: Option<String>,
    description: Option<String>,
    event_type: Option<String>,
    start: Option<RawTime>,
    #[serde(default)]
    attendees: Vec<RawAttendee>,
    hangout_link: Option<String>,
    conference_data: Option<RawConference>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTime {
    /// Missing for all-day events, which only have a `date`.
    date_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAttendee {
    #[serde(rename = "self", default)]
    is_self: bool,
    response_status: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawConference {
    #[serde(default)]
    entry_points: Vec<RawEntryPoint>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEntryPoint {
    entry_point_type: Option<String>,
    uri: Option<String>,
}

impl RawEvent {
    /// `None` for anything that should not trigger the pet: all-day entries,
    /// cancelled or declined events, and working-location markers.
    pub fn into_event(self) -> Option<Event> {
        let start = self.start.as_ref()?.date_time?;
        let declined = self
            .attendees
            .iter()
            .any(|a| a.is_self && a.response_status.as_deref() == Some("declined"));
        if declined
            || self.status.as_deref() == Some("cancelled")
            || self.event_type.as_deref() == Some("workingLocation")
        {
            return None;
        }

        let video = self
            .conference_data
            .iter()
            .flat_map(|c| &c.entry_points)
            .filter(|e| e.entry_point_type.as_deref() == Some("video"))
            .map(|e| e.uri.as_deref());
        let join_url = find_join_url(
            video.chain([self.hangout_link.as_deref()]),
            self.location.as_deref(),
            self.description.as_deref(),
        );
        Some(Event::new(
            self.ical_uid.as_deref().unwrap_or(&self.id),
            self.summary.as_deref(),
            start,
            join_url,
        ))
    }
}

/// Picks the link to join a meeting: a dedicated field if there is one, then
/// any link in the location, then a known meeting site in the description.
pub fn find_join_url<'a>(
    dedicated: impl IntoIterator<Item = Option<&'a str>>,
    location: Option<&str>,
    description: Option<&str>,
) -> Option<String> {
    let dedicated = dedicated.into_iter().flatten().find_map(https_url);
    let in_location = || links(location?).next();
    let in_description = || {
        links(description?).find(|url| {
            let host = url.host_str().unwrap_or("");
            MEETING_SITES.iter().any(|site| {
                host.strip_suffix(site)
                    .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
            })
        })
    };
    dedicated
        .or_else(in_location)
        .or_else(in_description)
        .map(Into::into)
}

/// Only https links are ever handed to the browser.
fn https_url(text: &str) -> Option<Url> {
    Url::parse(text).ok().filter(|url| url.scheme() == "https")
}

/// The https links in a text, which may be HTML.
fn links(text: &str) -> impl Iterator<Item = Url> {
    text.split(|c: char| c.is_whitespace() || "<>\"'".contains(c))
        .filter_map(|word| https_url(word.trim_end_matches([',', ';', '.', ')'])))
}

/// Sorted by start, with meetings that sit in several calendars merged.
pub fn merge(events: impl IntoIterator<Item = Event>) -> Vec<Event> {
    let mut events: Vec<_> = events.into_iter().collect();
    events.sort_by(|a, b| (a.start, &a.key).cmp(&(b.start, &b.key)));
    events.dedup_by(|a, b| a.key == b.key);
    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn event(extra: Value) -> Option<Event> {
        let mut raw = json!({
            "id": "a", "summary": "Standup",
            "start": { "dateTime": "2026-01-05T10:00:00+09:00" }
        });
        raw.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        serde_json::from_value::<RawEvent>(raw)
            .unwrap()
            .into_event()
    }

    #[test]
    fn keeps_timed_events_in_utc() {
        let e = event(json!({})).unwrap();
        assert_eq!(e.title, "Standup");
        assert_eq!(e.start.to_rfc3339(), "2026-01-05T01:00:00+00:00");
    }

    #[test]
    fn skips_what_should_not_remind() {
        assert!(event(json!({ "start": { "date": "2026-01-05" } })).is_none());
        assert!(event(json!({ "status": "cancelled" })).is_none());
        assert!(event(json!({ "eventType": "workingLocation" })).is_none());
        let me = |status| json!({ "attendees": [{ "self": true, "responseStatus": status }] });
        assert!(event(me("declined")).is_none());
        assert!(event(me("needsAction")).is_some());
    }

    #[test]
    fn finds_a_safe_join_link() {
        let url = |extra| event(extra).unwrap().join_url;
        assert_eq!(
            url(json!({ "conferenceData": { "entryPoints": [
                { "entryPointType": "phone", "uri": "tel:+1" },
                { "entryPointType": "video", "uri": "https://zoom.us/j/1" }
            ] } })),
            Some("https://zoom.us/j/1".into())
        );
        assert_eq!(
            url(json!({ "location": "Room 4, https://meet.example/x" })),
            Some("https://meet.example/x".into())
        );
        assert_eq!(url(json!({ "location": "file:///etc/passwd" })), None);
        let described = |text: &str| url(json!({ "description": text }));
        assert_eq!(
            described("<a href=\"https://acme.zoom.us/j/2\">Join</a>"),
            Some("https://acme.zoom.us/j/2".into())
        );
        assert_eq!(described("Agenda: https://notzoom.us/doc"), None);
    }

    #[test]
    fn due_from_lead_time_until_just_after_start() {
        let e = event(json!({})).unwrap();
        let lead = Duration::minutes(5);
        let at = |secs| e.start + Duration::seconds(secs);
        assert!(!e.is_due(at(-301), lead));
        assert!(e.is_due(at(-300), lead));
        assert!(e.is_due(at(59), lead));
        assert!(!e.is_due(at(60), lead));
        assert!(e.is_due(at(0), Duration::zero()));
    }

    #[test]
    fn merges_the_same_meeting_from_two_calendars() {
        let a = event(json!({ "id": "x", "iCalUID": "same" })).unwrap();
        let b = event(json!({ "id": "y", "iCalUID": "same" })).unwrap();
        assert_eq!(merge([a, b]).len(), 1);
    }
}
