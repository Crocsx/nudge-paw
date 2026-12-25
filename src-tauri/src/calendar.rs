use chrono::{DateTime, Utc};
use serde::Serialize;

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
}
