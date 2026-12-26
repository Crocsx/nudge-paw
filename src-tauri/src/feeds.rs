//! Calendars added by their private iCal link, which Google Calendar, Outlook
//! and most other calendars offer.

use std::{collections::HashMap, str::FromStr, time::Duration as StdDuration};

use calcard::{
    common::timezone::Tz,
    icalendar::{
        ICalendar, ICalendarComponent, ICalendarComponentType, ICalendarFrequency,
        ICalendarParameterValue, ICalendarParticipationStatus, ICalendarProperty, ICalendarStatus,
        ICalendarValue, Uri,
    },
};
use chrono::{DateTime, Duration, Utc};
use url::Url;

use crate::calendar::{Event, LOOK_AHEAD, find_join_url};

/// More than any calendar repeats an event within a day, for the rare rules
/// that repeat more often than daily.
const SUB_DAILY_LIMIT: usize = 20_000;

pub struct Feed {
    pub name: Option<String>,
    pub events: Vec<Event>,
}

/// Accepts https links and `webcal://`, which is https by another name.
pub fn parse_link(link: &str) -> Result<Url, String> {
    let link = link.trim();
    let link = match link.split_once("://") {
        Some((scheme, rest)) if scheme.eq_ignore_ascii_case("webcal") => format!("https://{rest}"),
        _ => link.to_owned(),
    };
    Url::parse(&link)
        .ok()
        .filter(|url| url.scheme() == "https")
        .ok_or_else(|| "Paste a link that starts with https:// or webcal://.".into())
}

pub async fn fetch(url: Url) -> Result<Feed, String> {
    let client = reqwest::Client::builder()
        .timeout(StdDuration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    // The link is a secret, so keep it out of messages.
    let failed = |e: reqwest::Error| format!("Could not load the calendar: {}", e.without_url());
    let response = client.get(url).send().await.map_err(failed)?;
    if !response.status().is_success() {
        return Err(format!(
            "The calendar link answered {}. Check that it is still valid.",
            response.status()
        ));
    }
    let text = response.text().await.map_err(failed)?;
    // Years of repeating events take a moment to work out.
    tauri::async_runtime::spawn_blocking(move || parse(&text, Utc::now()))
        .await
        .map_err(|e| e.to_string())?
}

fn parse(text: &str, now: DateTime<Utc>) -> Result<Feed, String> {
    let calendar = ICalendar::parse(text)
        .map_err(|_| "That link is not a calendar (iCal) link.".to_owned())?;

    let mut name: Option<String> = None;
    let mut timezones = Vec::new();
    let mut single = Vec::new();
    let mut series: HashMap<String, Vec<ICalendarComponent>> = HashMap::new();
    for mut component in calendar.components {
        match component.component_type {
            ICalendarComponentType::VCalendar => {
                name = text_of(&component, &other("X-WR-CALNAME")).map(Into::into);
            }
            ICalendarComponentType::VTimezone => timezones.push(component),
            ICalendarComponentType::VEvent => {
                // calcard only matches a changed occurrence with its series
                // when both have the same sequence, which they rarely do.
                component
                    .entries
                    .retain(|entry| entry.name != ICalendarProperty::Sequence);
                if component.is_recurrent() || component.is_recurrence_override() {
                    let uid = component.uid().unwrap_or_default().to_owned();
                    series.entry(uid).or_default().push(component);
                } else {
                    single.push(component);
                }
            }
            _ => {}
        }
    }

    // Only Google names a calendar after its owner's address.
    let owner = name.as_deref().filter(|name| name.contains('@'));
    let mut events = Vec::new();
    // Each series is expanded by itself because the limit is shared by
    // everything in a calendar, and an endless series would use it all up.
    for components in series.into_values().chain([single]) {
        let limit = occurrences_to_check(&components, now);
        let group = ICalendar {
            components: timezones.iter().cloned().chain(components).collect(),
        };
        events.extend(
            group
                .expand_dates(local_timezone(), limit)
                .events
                .into_iter()
                .filter_map(|occurrence| {
                    let start = occurrence.start.with_timezone(&Utc);
                    let relevant = start > now - Duration::hours(1) && start < now + LOOK_AHEAD;
                    let component = group.component_by_id(occurrence.comp_id)?;
                    relevant.then(|| to_event(component, start, owner))?
                }),
        );
    }
    Ok(Feed { name, events })
}

/// How many occurrences of a series there can be until our window ends.
fn occurrences_to_check(components: &[ICalendarComponent], now: DateTime<Utc>) -> usize {
    components
        .iter()
        .filter_map(|component| {
            let rule = component.property(&ICalendarProperty::Rrule)?;
            let start = component.property(&ICalendarProperty::Dtstart)?;
            let (
                Some(ICalendarValue::RecurrenceRule(rule)),
                Some(ICalendarValue::PartialDateTime(start)),
            ) = (rule.values.first(), start.values.first())
            else {
                return None;
            };
            if matches!(
                rule.freq,
                ICalendarFrequency::Hourly
                    | ICalendarFrequency::Minutely
                    | ICalendarFrequency::Secondly
            ) {
                return Some(SUB_DAILY_LIMIT);
            }
            let age = now.naive_utc() - start.to_date_time()?.date_time;
            Some(usize::try_from(age.num_days()).unwrap_or(0) + 4)
        })
        .max()
        .unwrap_or(0)
}

/// Same rules as for Google events: no all-day, cancelled or declined ones.
fn to_event(
    component: &ICalendarComponent,
    start: DateTime<Utc>,
    owner: Option<&str>,
) -> Option<Event> {
    let timed = component
        .property(&ICalendarProperty::Dtstart)
        .and_then(|entry| entry.values.first())
        .is_some_and(|value| matches!(value, ICalendarValue::PartialDateTime(dt) if dt.has_time()));
    let cancelled = component
        .property(&ICalendarProperty::Status)
        .is_some_and(|entry| {
            entry
                .values
                .contains(&ICalendarValue::Status(ICalendarStatus::Cancelled))
        });
    if !timed || cancelled || owner.is_some_and(|owner| has_declined(component, owner)) {
        return None;
    }

    let join_url = find_join_url(
        [
            text_of(component, &other("X-GOOGLE-CONFERENCE")),
            text_of(component, &other("X-MICROSOFT-SKYPETEAMSMEETINGURL")),
        ],
        text_of(component, &ICalendarProperty::Location),
        text_of(component, &ICalendarProperty::Description),
    );
    Some(Event::new(
        component.uid().unwrap_or_default(),
        text_of(component, &ICalendarProperty::Summary),
        start,
        join_url,
    ))
}

fn has_declined(component: &ICalendarComponent, owner: &str) -> bool {
    component
        .properties(&ICalendarProperty::Attendee)
        .any(|attendee| {
            let declined = attendee.params.iter().any(|param| {
                param.value
                    == ICalendarParameterValue::Partstat(ICalendarParticipationStatus::Declined)
            });
            let address = attendee.values.first().and_then(as_text).unwrap_or("");
            declined && address.to_lowercase().ends_with(&owner.to_lowercase())
        })
}

fn other(name: &str) -> ICalendarProperty {
    ICalendarProperty::Other(name.into())
}

fn text_of<'a>(component: &'a ICalendarComponent, property: &ICalendarProperty) -> Option<&'a str> {
    as_text(component.property(property)?.values.first()?)
}

fn as_text(value: &ICalendarValue) -> Option<&str> {
    match value {
        ICalendarValue::Text(text) | ICalendarValue::Uri(Uri::Location(text)) => Some(text),
        _ => None,
    }
}

/// For events that do not say which timezone they are in.
fn local_timezone() -> Tz {
    iana_time_zone::get_timezone()
        .ok()
        .and_then(|name| Tz::from_str(&name).ok())
        .unwrap_or(Tz::UTC)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(events: &str) -> Vec<Event> {
        // Monday 2026-01-05, 08:00 in Tokyo.
        let now = "2026-01-04T23:00:00Z".parse().unwrap();
        let text = format!(
            "BEGIN:VCALENDAR\nVERSION:2.0\nX-WR-CALNAME:me@example.com\n{events}\nEND:VCALENDAR\n"
        )
        .replace('\n', "\r\n");
        let mut events = parse(&text, now).unwrap().events;
        events.sort_by_key(|e| e.start);
        events
    }

    fn starts(events: &[Event]) -> Vec<String> {
        events
            .iter()
            .map(|e| e.start.format("%dT%H:%M").to_string())
            .collect()
    }

    #[test]
    fn reads_single_events() {
        let events = feed(
            "BEGIN:VEVENT\nUID:a\nDTSTART:20260105T010000Z\nSUMMARY:Plan\\, review\nLOCATION:https://zoom.us/j/1\nEND:VEVENT\n\
             BEGIN:VEVENT\nUID:b\nDTSTART;VALUE=DATE:20260105\nSUMMARY:All day\nEND:VEVENT\n\
             BEGIN:VEVENT\nUID:c\nDTSTART:20260105T010000Z\nSTATUS:CANCELLED\nEND:VEVENT\n\
             BEGIN:VEVENT\nUID:d\nDTSTART:20260105T010000Z\nATTENDEE;PARTSTAT=DECLINED:mailto:me@example.com\nEND:VEVENT\n\
             BEGIN:VEVENT\nUID:e\nDTSTART:20260109T010000Z\nSUMMARY:Too far away\nEND:VEVENT",
        );
        assert_eq!(events.len(), 1, "{events:?}");
        assert_eq!(events[0].title, "Plan, review");
        assert_eq!(events[0].join_url.as_deref(), Some("https://zoom.us/j/1"));
    }

    #[test]
    fn expands_endless_series_in_their_timezone() {
        // Two endless series: neither may starve the other. 10:00 in New York
        // is 15:00 UTC in winter although the series began in summer.
        let events = feed(
            "BEGIN:VEVENT\nUID:tokyo\nDTSTART;TZID=Asia/Tokyo:20150601T100000\nRRULE:FREQ=DAILY\nEND:VEVENT\n\
             BEGIN:VEVENT\nUID:ny\nDTSTART;TZID=America/New_York:20200706T100000\nRRULE:FREQ=WEEKLY;BYDAY=MO\nEND:VEVENT",
        );
        assert_eq!(starts(&events), ["05T01:00", "05T15:00"]);
    }

    #[test]
    fn understands_outlook_timezones() {
        let events = feed(
            "BEGIN:VTIMEZONE\nTZID:Tokyo Standard Time\nBEGIN:STANDARD\nDTSTART:16010101T000000\nTZOFFSETFROM:+0900\nTZOFFSETTO:+0900\nEND:STANDARD\nEND:VTIMEZONE\n\
             BEGIN:VEVENT\nUID:a\nDTSTART;TZID=Tokyo Standard Time:20260105T100000\nEND:VEVENT",
        );
        assert_eq!(starts(&events), ["05T01:00"]);
    }

    #[test]
    fn follows_changes_to_single_occurrences() {
        let series = "BEGIN:VEVENT\nUID:a\nSEQUENCE:0\nDTSTART;TZID=Asia/Tokyo:20260101T100000\nRRULE:FREQ=DAILY\nEND:VEVENT\n";
        let moved = feed(&format!(
            "{series}BEGIN:VEVENT\nUID:a\nSEQUENCE:3\nRECURRENCE-ID;TZID=Asia/Tokyo:20260105T100000\nDTSTART;TZID=Asia/Tokyo:20260105T140000\nEND:VEVENT"
        ));
        assert_eq!(starts(&moved), ["05T05:00"]);

        let deleted =
            feed(&series.replace("RRULE", "EXDATE;TZID=Asia/Tokyo:20260105T100000\nRRULE"));
        assert!(deleted.is_empty(), "{deleted:?}");
    }

    #[test]
    fn only_accepts_calendar_links() {
        assert_eq!(
            parse_link(" webcal://example.com/a.ics ").unwrap().as_str(),
            "https://example.com/a.ics"
        );
        assert!(parse_link("http://example.com/a.ics").is_err());
        assert!(parse_link("file:///etc/passwd").is_err());
        assert!(parse("<!doctype html><title>Login</title>", Utc::now()).is_err());
    }
}
