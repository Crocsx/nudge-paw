//! Which calendar entries deserve a reminder, and when.

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

use crate::{
    config::{LATE_REMINDER, MEETING_SITES},
    utils::{https_links, https_url, is_on_site},
};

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
        now >= self.start - lead && now < self.start + LATE_REMINDER
    }
}

/// Picks the link to join a meeting: a dedicated field if there is one, then
/// any link in the location, then a known meeting site in the description. Only
/// https links are ever handed to the browser.
pub fn find_join_url<'a>(
    dedicated: impl IntoIterator<Item = Option<&'a str>>,
    location: Option<&str>,
    description: Option<&str>,
) -> Option<String> {
    let dedicated = dedicated.into_iter().flatten().find_map(https_url);
    let in_location = || https_links(location?).next();
    let in_description = || {
        https_links(description?).find(|url| MEETING_SITES.iter().any(|site| is_on_site(url, site)))
    };
    dedicated
        .or_else(in_location)
        .or_else(in_description)
        .map(Into::into)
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

    #[test]
    fn due_from_lead_time_until_just_after_start() {
        let e = Event::new("a", Some("Standup"), Utc::now(), None);
        let lead = Duration::minutes(5);
        let at = |secs| e.start + Duration::seconds(secs);
        assert!(!e.is_due(at(-301), lead));
        assert!(e.is_due(at(-300), lead));
        assert!(e.is_due(at(59), lead));
        assert!(!e.is_due(at(60), lead));
        assert!(e.is_due(at(0), Duration::zero()));
    }
}
