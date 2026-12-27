//! Microsoft sign-in and read-only access to the Outlook calendar, which is also
//! the one in Teams. Works for company and personal accounts.

mod event;

use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use url::Url;

use self::event::RawEvent;

use crate::{
    config::{
        LOOK_AHEAD, MICROSOFT_ANY_TENANT, MICROSOFT_CLIENT_ID, MICROSOFT_GRAPH_URL,
        MICROSOFT_LOGIN_URL, MICROSOFT_SCOPE,
    },
    oauth::{Agenda, Connection, Error, Provider},
};

pub struct Microsoft {
    login: String,
    graph: String,
}

impl Default for Microsoft {
    fn default() -> Self {
        Self {
            login: MICROSOFT_LOGIN_URL.into(),
            graph: MICROSOFT_GRAPH_URL.into(),
        }
    }
}

/// A desktop app registered in Microsoft Entra. Those have no secret.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Client {
    pub id: String,
    /// The only organization whose accounts can sign in. Empty when the app is
    /// open to every account.
    #[serde(default)]
    pub tenant: String,
}

impl Client {
    /// CI sets the variable to nothing when it is not configured.
    fn from_build(id: Option<&str>) -> Option<Self> {
        Some(Self {
            id: id.filter(|id| !id.is_empty())?.into(),
            tenant: String::new(),
        })
    }
}

impl Microsoft {
    fn login_url(&self, client: &Client, page: &str) -> Url {
        let tenant = match client.tenant.as_str() {
            "" => MICROSOFT_ANY_TENANT,
            tenant => tenant,
        };
        let mut url = Url::parse(&self.login).expect("valid login URL");
        url.path_segments_mut()
            .expect("base URL")
            .extend([tenant, "oauth2", "v2.0", page]);
        url
    }
}

#[derive(Deserialize)]
struct Page<T> {
    value: Vec<T>,
    #[serde(rename = "@odata.nextLink")]
    next_link: Option<Url>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Calendar {
    id: String,
    #[serde(default)]
    is_default_calendar: bool,
    #[serde(default)]
    is_shared_with_me: bool,
    owner: Option<Owner>,
}

#[derive(Deserialize)]
struct Owner {
    address: Option<String>,
}

impl Provider for Microsoft {
    const KEY: &'static str = "microsoft";
    const NAME: &'static str = "Microsoft";
    /// Microsoft accepts any port for this name, but not for 127.0.0.1.
    const REDIRECT_HOST: &'static str = "localhost";

    type Client = Client;

    fn built_in() -> Option<Client> {
        Client::from_build(MICROSOFT_CLIENT_ID)
    }

    fn auth_url(&self, client: &Client) -> Url {
        let mut url = self.login_url(client, "authorize");
        url.query_pairs_mut().extend_pairs([
            ("client_id", client.id.as_str()),
            ("scope", MICROSOFT_SCOPE),
            // Many people have both a company and a personal account.
            ("prompt", "select_account"),
        ]);
        url
    }

    fn token_url(&self, client: &Client) -> Url {
        self.login_url(client, "token")
    }

    fn token_params(client: &Client) -> Vec<(&str, &str)> {
        vec![("client_id", &client.id), ("scope", MICROSOFT_SCOPE)]
    }

    /// Reads the user's own calendars. Outlook does not tell which ones are
    /// ticked, and nobody wants reminders for a colleague's meetings.
    async fn agenda(connection: &Connection<Self>) -> Result<Agenda, Error> {
        let calendars: Vec<Calendar> = list(connection, &["me", "calendars"], &[])
            .await?
            .unwrap_or_default();
        let account = calendars
            .iter()
            .find(|c| c.is_default_calendar)
            .and_then(|c| c.owner.as_ref()?.address.clone())
            .unwrap_or_else(|| "Microsoft account".into());

        let now = Utc::now();
        let time = |time: chrono::DateTime<Utc>| time.to_rfc3339_opts(SecondsFormat::Secs, true);
        let query = [
            ("startDateTime", time(now)),
            ("endDateTime", time(now + LOOK_AHEAD)),
            ("$select", RawEvent::FIELDS.into()),
            ("$top", "250".into()),
        ];
        let mut events = Vec::new();
        for calendar in calendars.iter().filter(|c| !c.is_shared_with_me) {
            // A calendar can vanish between the two calls: skip it.
            let path = ["me", "calendars", &calendar.id, "calendarView"];
            let raw: Option<Vec<RawEvent>> = list(connection, &path, &query).await?;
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
    connection: &Connection<Microsoft>,
    path: &[&str],
    query: &[(&str, String)],
) -> Result<Option<Vec<T>>, Error> {
    let mut url = Url::parse(&connection.provider.graph).expect("valid Graph URL");
    url.path_segments_mut().expect("base URL").extend(path);
    let mut request = connection.http.get(url).query(query);
    let mut items = Vec::new();
    loop {
        request = request
            .header("Prefer", r#"outlook.timezone="UTC""#)
            .header("Prefer", r#"outlook.body-content-type="text""#);
        let Some(page) = connection.fetch::<Page<T>>(request).await? else {
            return Ok(None);
        };
        items.extend(page.value);
        match page.next_link {
            // It already has the query.
            Some(next) => request = connection.http.get(next),
            None => return Ok(Some(items)),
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

    fn client(tenant: &str) -> Client {
        Client {
            id: "client".into(),
            tenant: tenant.into(),
        }
    }

    #[test]
    fn a_client_for_one_organization_signs_in_there() {
        let microsoft = Microsoft::default();
        assert_eq!(
            microsoft.token_url(&client("")).as_str(),
            "https://login.microsoftonline.com/common/oauth2/v2.0/token"
        );
        assert_eq!(
            microsoft.token_url(&client("acme.com")).as_str(),
            "https://login.microsoftonline.com/acme.com/oauth2/v2.0/token"
        );
    }

    fn answer(base: &str, request: &str) -> (&'static str, String) {
        let soon = (Utc::now() + chrono::Duration::minutes(5)).format("%Y-%m-%dT%H:%M:%S.0000000");
        let event = |id: &str| {
            format!(
                r#"{{"id":"{id}","start":{{"dateTime":"{soon}","timeZone":"UTC"}},"isAllDay":false}}"#
            )
        };
        if request.contains("refresh_token=blocked") {
            (
                "400 Bad Request",
                r#"{"error":"interaction_required"}"#.into(),
            )
        } else if request.starts_with("POST /login/common/oauth2/v2.0/token") {
            let (lifetime, refresh) = if request.contains("grant_type=refresh_token") {
                (3600, "rt2")
            } else {
                // Expires at once, so the first sync has to refresh it.
                (0, "rt1")
            };
            (
                "200 OK",
                format!(
                    r#"{{"access_token":"at","expires_in":{lifetime},"refresh_token":"{refresh}"}}"#
                ),
            )
        } else if request.starts_with("GET /graph/me/calendars ") {
            (
                "200 OK",
                r#"{"value":[{"id":"main=","isDefaultCalendar":true,"owner":{"name":"Me","address":"me@example.com"}},{"id":"gone"},{"id":"boss","isSharedWithMe":true}]}"#.into(),
            )
        } else if request.starts_with("GET /graph/me/calendars/main=/calendarView?") {
            (
                "200 OK",
                format!(
                    r#"{{"value":[{}],"@odata.nextLink":"{base}/graph/more?$skip=1"}}"#,
                    event("one")
                ),
            )
        } else if request.starts_with("GET /graph/more?$skip=1 ") {
            ("200 OK", format!(r#"{{"value":[{}]}}"#, event("two")))
        } else {
            ("404 Not Found", "{}".into())
        }
    }

    async fn fake_microsoft() -> (Connection<Microsoft>, Log) {
        let (base, log) = fake_service(answer).await;
        let microsoft = Microsoft {
            login: format!("{base}/login"),
            graph: format!("{base}/graph"),
        };
        (Connection::new(microsoft), log)
    }

    #[tokio::test]
    async fn signs_in_and_reads_the_agenda() {
        let (microsoft, log) = fake_microsoft().await;
        microsoft.sign_in(client(""), consent).await.unwrap();

        let agenda = Microsoft::agenda(&microsoft).await.unwrap();
        assert_eq!(agenda.account, "me@example.com");
        assert_eq!(agenda.events.len(), 2, "both pages");
        assert_eq!(
            microsoft.account().await.unwrap().refresh_token.as_deref(),
            Some("rt2"),
            "the replacement is kept"
        );

        let log = log.lock().unwrap();
        assert!(log[0].contains("code=c0de") && log[0].contains("code_verifier="));
        assert!(!log.iter().any(|r| r.contains("client_secret")));
        assert!(!log.iter().any(|r| r.contains("/calendars/boss/")));
        let last_page = log.iter().find(|r| r.contains("/more?")).unwrap();
        assert!(last_page.contains(r#"outlook.timezone="UTC""#));
    }

    #[tokio::test]
    async fn a_blocked_sign_in_ends_the_session() {
        let (microsoft, _) = fake_microsoft().await;
        microsoft
            .resume(Account {
                client: client(""),
                refresh_token: Some("blocked".into()),
            })
            .await;
        assert_eq!(
            Microsoft::agenda(&microsoft).await.err(),
            Some(Error::SignedOut("Microsoft"))
        );
        assert!(!microsoft.is_connected().await);
    }
}
