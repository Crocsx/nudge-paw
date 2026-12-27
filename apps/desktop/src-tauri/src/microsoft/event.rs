//! Microsoft Graph's event resource, and which entries deserve a reminder.

use chrono::NaiveDateTime;
use serde::Deserialize;

use crate::calendar::{Event, find_join_url};

/// The parts of Graph's event resource we use.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawEvent {
    id: String,
    #[serde(rename = "iCalUId")]
    ical_uid: Option<String>,
    subject: Option<String>,
    start: Option<RawTime>,
    #[serde(default)]
    is_all_day: bool,
    #[serde(default)]
    is_cancelled: bool,
    response_status: Option<RawResponse>,
    location: Option<RawLocation>,
    body: Option<RawBody>,
    online_meeting: Option<RawMeeting>,
    online_meeting_url: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTime {
    /// Without an offset. In UTC, because that is what we ask for.
    date_time: NaiveDateTime,
}

#[derive(Debug, Deserialize)]
struct RawResponse {
    response: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLocation {
    display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawBody {
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawMeeting {
    join_url: Option<String>,
}

impl RawEvent {
    /// What to ask Graph for.
    pub const FIELDS: &str = "id,iCalUId,subject,start,isAllDay,isCancelled,responseStatus,\
                              location,body,onlineMeeting,onlineMeetingUrl";

    /// `None` for anything that should not trigger the pet: all-day entries, and
    /// cancelled or declined events.
    pub fn into_event(self) -> Option<Event> {
        let start = self.start?.date_time.and_utc();
        let declined = self
            .response_status
            .is_some_and(|status| status.response.as_deref() == Some("declined"));
        if self.is_all_day || self.is_cancelled || declined {
            return None;
        }
        let meeting = self.online_meeting.and_then(|meeting| meeting.join_url);
        let join_url = find_join_url(
            [meeting.as_deref(), self.online_meeting_url.as_deref()],
            self.location.and_then(|l| l.display_name).as_deref(),
            self.body.and_then(|body| body.content).as_deref(),
        );
        Some(Event::new(
            self.ical_uid.as_deref().unwrap_or(&self.id),
            self.subject.as_deref(),
            start,
            join_url,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn event(extra: Value) -> Option<Event> {
        let mut raw = json!({
            "id": "a", "subject": "Standup", "isAllDay": false, "isCancelled": false,
            "start": { "dateTime": "2026-01-05T01:00:00.0000000", "timeZone": "UTC" },
            "onlineMeeting": null, "onlineMeetingUrl": null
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
        assert_eq!(e.join_url, None);
    }

    #[test]
    fn skips_what_should_not_remind() {
        assert!(event(json!({ "isAllDay": true })).is_none());
        assert!(event(json!({ "isCancelled": true })).is_none());
        let me = |response| json!({ "responseStatus": { "response": response } });
        assert!(event(me("declined")).is_none());
        assert!(event(me("notResponded")).is_some());
    }

    #[test]
    fn finds_the_join_link() {
        let url = |extra| event(extra).unwrap().join_url;
        let teams = "https://teams.microsoft.com/l/meetup-join/1";
        assert_eq!(
            url(json!({ "onlineMeeting": { "joinUrl": teams } })),
            Some(teams.into())
        );
        assert_eq!(
            url(json!({ "location": { "displayName": "https://meet.example/x" } })),
            Some("https://meet.example/x".into())
        );
        assert_eq!(
            url(
                json!({ "body": { "contentType": "text", "content": "Join<https://acme.zoom.us/j/2>" } })
            ),
            Some("https://acme.zoom.us/j/2".into())
        );
    }
}
