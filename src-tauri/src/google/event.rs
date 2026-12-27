//! Google's event resource, and which entries deserve a reminder.

use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::calendar::{Event, find_join_url};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::merge;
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
    fn merges_the_same_meeting_from_two_calendars() {
        let a = event(json!({ "id": "x", "iCalUID": "same" })).unwrap();
        let b = event(json!({ "id": "y", "iCalUID": "same" })).unwrap();
        assert_eq!(merge([a, b]).len(), 1);
    }
}
