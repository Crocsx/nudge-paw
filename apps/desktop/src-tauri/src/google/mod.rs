//! Google sign-in and read-only Calendar access. Releases come with an OAuth
//! client, and the user can bring their own.

mod event;

use chrono::Utc;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use url::Url;

use self::event::RawEvent;

use crate::{
    config::{
        GOOGLE_AUTH_URL, GOOGLE_CALENDAR_URL, GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET,
        GOOGLE_REVOKE_URL, GOOGLE_SCOPE, GOOGLE_TOKEN_URL, LOOK_AHEAD,
    },
    oauth::{Agenda, Connection, Error, Provider},
};

pub struct Google {
    auth: String,
    token: String,
    revoke: String,
    calendar: String,
}

impl Default for Google {
    fn default() -> Self {
        Self {
            auth: GOOGLE_AUTH_URL.into(),
            token: GOOGLE_TOKEN_URL.into(),
            revoke: GOOGLE_REVOKE_URL.into(),
            calendar: GOOGLE_CALENDAR_URL.into(),
        }
    }
}

/// A "Desktop app" OAuth client from a Google Cloud project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    pub id: String,
    pub secret: String,
}

impl Client {
    /// CI sets the variables to nothing when they are not configured.
    fn from_build(id: Option<&str>, secret: Option<&str>) -> Option<Self> {
        Some(Self {
            id: id.filter(|id| !id.is_empty())?.into(),
            secret: secret.unwrap_or_default().into(),
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page<T> {
    #[serde(default = "Vec::new")]
    items: Vec<T>,
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
struct Calendar {
    id: String,
    #[serde(default)]
    primary: bool,
    /// Whether it is ticked in Google Calendar's sidebar.
    #[serde(default)]
    selected: bool,
}

impl Provider for Google {
    const KEY: &'static str = "google";
    const NAME: &'static str = "Google";
    const REDIRECT_HOST: &'static str = "127.0.0.1";

    type Client = Client;

    fn built_in() -> Option<Client> {
        Client::from_build(GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET)
    }

    fn auth_url(&self, client: &Client) -> Url {
        let mut url = Url::parse(&self.auth).expect("valid auth URL");
        url.query_pairs_mut()
            .extend_pairs([("client_id", client.id.as_str()), ("scope", GOOGLE_SCOPE)]);
        url
    }

    fn token_url(&self, _client: &Client) -> Url {
        Url::parse(&self.token).expect("valid token URL")
    }

    fn token_params(client: &Client) -> Vec<(&str, &str)> {
        let mut params = vec![("client_id", client.id.as_str())];
        if !client.secret.is_empty() {
            params.push(("client_secret", &client.secret));
        }
        params
    }

    /// Google lets people untick individual permissions.
    fn check_scope(granted: &str) -> Result<(), Error> {
        if granted.split(' ').any(|scope| scope == GOOGLE_SCOPE) {
            return Ok(());
        }
        Err(Error::Other(
            "Calendar access was not granted. Connect again and tick the calendar permission."
                .into(),
        ))
    }

    fn revoke_url(&self) -> Option<&str> {
        Some(&self.revoke)
    }

    /// Reads every calendar ticked in Google Calendar.
    async fn agenda(connection: &Connection<Self>) -> Result<Agenda, Error> {
        let calendars: Vec<Calendar> = list(
            connection,
            &["users", "me", "calendarList"],
            &[("minAccessRole", "reader".into())],
        )
        .await?
        .unwrap_or_default();
        let account = calendars
            .iter()
            .find(|c| c.primary)
            .map(|c| c.id.clone())
            .unwrap_or_else(|| "Google account".into());

        let now = Utc::now();
        let query = [
            ("singleEvents", "true".into()),
            ("orderBy", "startTime".into()),
            ("maxResults", "250".into()),
            ("timeMin", now.to_rfc3339()),
            ("timeMax", (now + LOOK_AHEAD).to_rfc3339()),
        ];
        let mut events = Vec::new();
        for calendar in calendars.iter().filter(|c| c.primary || c.selected) {
            // A calendar can vanish between the two calls: skip it.
            let raw: Option<Vec<RawEvent>> =
                list(connection, &["calendars", &calendar.id, "events"], &query).await?;
            events.extend(
                raw.unwrap_or_default()
                    .into_iter()
                    .filter_map(RawEvent::into_event),
            );
        }
        Ok(Agenda { account, events })
    }
}

/// Fetches all pages of a list. `None` when it does not exist.
async fn list<T: DeserializeOwned>(
    connection: &Connection<Google>,
    path: &[&str],
    query: &[(&str, String)],
) -> Result<Option<Vec<T>>, Error> {
    let mut url = Url::parse(&connection.provider.calendar).expect("valid calendar URL");
    url.path_segments_mut().expect("base URL").extend(path);
    let mut items = Vec::new();
    let mut page_token: Option<String> = None;
    loop {
        let mut request = connection.http.get(url.clone()).query(query);
        if let Some(token) = &page_token {
            request = request.query(&[("pageToken", token)]);
        }
        let Some(page) = connection.fetch::<Page<T>>(request).await? else {
            return Ok(None);
        };
        items.extend(page.items);
        page_token = page.next_page_token;
        if page_token.is_none() {
            return Ok(Some(items));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oauth::{
        Account,
        tests::{Log, consent, fake_service},
    };

    #[test]
    fn a_build_without_a_client_id_has_no_client() {
        assert_eq!(Client::from_build(None, None), None);
        assert_eq!(Client::from_build(Some(""), Some("")), None);
        let client = Client::from_build(Some("id"), Some("secret")).unwrap();
        assert_eq!(
            (client.id.as_str(), client.secret.as_str()),
            ("id", "secret")
        );
    }

    fn account(refresh_token: Option<&str>) -> Account<Client> {
        Account {
            client: Client {
                id: "client".into(),
                secret: "s3cret".into(),
            },
            refresh_token: refresh_token.map(Into::into),
        }
    }

    #[test]
    fn reads_accounts_saved_by_earlier_versions() {
        let json = r#"{"client":{"id":"client","secret":"s3cret"},"refreshToken":"rt"}"#;
        assert_eq!(
            serde_json::from_str::<Account<Client>>(json).unwrap(),
            account(Some("rt"))
        );
    }

    fn answer(_base: &str, request: &str) -> (&'static str, String) {
        let soon = (Utc::now() + chrono::Duration::minutes(5)).to_rfc3339();
        if request.contains("refresh_token=expired") {
            ("400 Bad Request", r#"{"error":"invalid_grant"}"#.into())
        } else if request.starts_with("POST /token") {
            (
                "200 OK",
                format!(
                    r#"{{"access_token":"at","expires_in":3600,"refresh_token":"rt","scope":"{GOOGLE_SCOPE}"}}"#
                ),
            )
        } else if request.starts_with("GET /cal/users/me/calendarList") {
            (
                "200 OK",
                r#"{"items":[{"id":"me@example.com","primary":true},{"id":"team#1","selected":true},{"id":"gone","selected":true},{"id":"hidden"}]}"#.into(),
            )
        } else if request.starts_with("GET /cal/calendars/gone/") {
            ("404 Not Found", "{}".into())
        } else if request.contains("pageToken=p2") {
            (
                "200 OK",
                format!(r#"{{"items":[{{"id":"two","start":{{"dateTime":"{soon}"}}}}]}}"#),
            )
        } else if request.starts_with("GET /cal/calendars/me@example.com/")
            || request.starts_with("GET /cal/calendars/me%40example.com/")
        {
            (
                "200 OK",
                format!(
                    r#"{{"nextPageToken":"p2","items":[{{"id":"one","start":{{"dateTime":"{soon}"}}}},{{"id":"day","start":{{"date":"2026-01-01"}}}}]}}"#
                ),
            )
        } else {
            ("200 OK", "{}".into())
        }
    }

    async fn fake_google() -> (Connection<Google>, Log) {
        let (base, log) = fake_service(answer).await;
        let google = Google {
            auth: format!("{base}/auth"),
            token: format!("{base}/token"),
            revoke: format!("{base}/revoke"),
            calendar: format!("{base}/cal"),
        };
        (Connection::new(google), log)
    }

    #[tokio::test]
    async fn signs_in_and_reads_the_agenda() {
        let (google, log) = fake_google().await;
        google.sign_in(account(None).client, consent).await.unwrap();
        assert_eq!(google.account().await, Some(account(Some("rt"))));

        let agenda = Google::agenda(&google).await.unwrap();
        assert_eq!(agenda.account, "me@example.com");
        assert_eq!(
            agenda.events.len(),
            2,
            "both pages, without the all-day one"
        );

        google.sign_out().await;
        assert_eq!(google.account().await, Some(account(None)));

        let log = log.lock().unwrap();
        assert!(
            log[0].contains("code=c0de")
                && log[0].contains("client_secret=s3cret")
                && log[0].contains("code_verifier=")
        );
        assert!(log.iter().any(|r| r.contains("/calendars/team%231/events")));
        assert!(!log.iter().any(|r| r.contains("/calendars/hidden/")));
        assert!(log.last().unwrap().starts_with("POST /revoke"));
    }

    #[tokio::test]
    async fn expired_sign_in_ends_the_session() {
        let (google, _) = fake_google().await;
        google.resume(account(Some("expired"))).await;
        assert_eq!(
            Google::agenda(&google).await.err(),
            Some(Error::SignedOut("Google"))
        );
        assert!(!google.is_connected().await);
    }
}
