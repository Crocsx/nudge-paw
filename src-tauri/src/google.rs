//! Google sign-in (OAuth for desktop apps: system browser, loopback redirect,
//! PKCE) and read-only Calendar access. The user brings their own OAuth client.

use std::time::{Duration, Instant};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::Utc;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::Mutex,
};
use url::Url;

use crate::{
    calendar::{Event, LOOK_AHEAD, RawEvent},
    secrets::random_token,
};

const SCOPE: &str = "https://www.googleapis.com/auth/calendar.readonly";
const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, PartialEq)]
pub enum Error {
    /// There is no session (any more), e.g. the user just disconnected.
    NotConnected,
    /// Google no longer accepts our sign-in; the user has to connect again.
    SignedOut,
    Other(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotConnected => f.write_str("Not connected to Google."),
            Self::SignedOut => f.write_str("Google sign-in expired. Please connect again."),
            Self::Other(message) => f.write_str(message),
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        // The URL can contain calendar ids, so keep it out of messages.
        Self::Other(format!("Could not reach Google: {}", e.without_url()))
    }
}

fn other(context: &str) -> impl Fn(std::io::Error) -> Error {
    move |e| Error::Other(format!("{context}: {e}"))
}

struct Endpoints {
    auth: String,
    token: String,
    revoke: String,
    calendar: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            auth: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            token: "https://oauth2.googleapis.com/token".into(),
            revoke: "https://oauth2.googleapis.com/revoke".into(),
            calendar: "https://www.googleapis.com/calendar/v3".into(),
        }
    }
}

/// The "Desktop app" OAuth client from the user's Google Cloud project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    pub id: String,
    pub secret: String,
}

/// What is remembered between runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub client: Client,
    /// Missing after disconnecting, so the client does not have to be entered
    /// again.
    pub refresh_token: Option<String>,
}

#[derive(Default)]
struct Session {
    account: Option<Account>,
    /// Access token and when to stop using it.
    access: Option<(String, Instant)>,
}

pub struct Google {
    http: reqwest::Client,
    endpoints: Endpoints,
    session: Mutex<Session>,
}

pub struct Agenda {
    pub account: String,
    pub events: Vec<Event>,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
    refresh_token: Option<String>,
    #[serde(default)]
    scope: String,
}

#[derive(Deserialize)]
struct TokenError {
    error: String,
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

impl Session {
    /// Keeps the client but forgets the sign-in, which is returned.
    fn end(&mut self) -> Option<String> {
        self.access = None;
        self.account.as_mut()?.refresh_token.take()
    }
}

impl Google {
    pub fn new() -> Self {
        Self::with(Endpoints::default())
    }

    fn with(endpoints: Endpoints) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .expect("HTTP client");
        Self {
            http,
            endpoints,
            session: Mutex::default(),
        }
    }

    pub async fn account(&self) -> Option<Account> {
        self.session.lock().await.account.clone()
    }

    pub async fn is_connected(&self) -> bool {
        self.account()
            .await
            .is_some_and(|account| account.refresh_token.is_some())
    }

    /// Resumes with the account of an earlier run.
    pub async fn resume(&self, account: Account) {
        *self.session.lock().await = Session {
            account: Some(account),
            access: None,
        };
    }

    /// Runs the whole sign-in. Returns the account to remember.
    pub async fn sign_in(
        &self,
        client: Client,
        open_browser: impl FnOnce(String) -> Result<(), String>,
    ) -> Result<Account, Error> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(other("Could not start sign-in"))?;
        let port = listener
            .local_addr()
            .map_err(other("Could not start sign-in"))?
            .port();
        let redirect = format!("http://127.0.0.1:{port}");
        let verifier = random_token();
        let state = random_token();

        let mut url = Url::parse(&self.endpoints.auth).expect("valid auth URL");
        url.query_pairs_mut().extend_pairs([
            ("client_id", client.id.as_str()),
            ("redirect_uri", &redirect),
            ("response_type", "code"),
            ("scope", SCOPE),
            ("code_challenge", &challenge(&verifier)),
            ("code_challenge_method", "S256"),
            ("state", &state),
        ]);
        open_browser(url.into())
            .map_err(|e| Error::Other(format!("Could not open the browser: {e}")))?;

        let code = tokio::time::timeout(SIGN_IN_TIMEOUT, wait_for_code(&listener, &state))
            .await
            .map_err(|_| Error::Other("Sign-in timed out.".into()))??;

        let token = self
            .request_token(
                &client,
                &[
                    ("grant_type", "authorization_code"),
                    ("code", &code),
                    ("code_verifier", &verifier),
                    ("redirect_uri", &redirect),
                ],
            )
            .await?;
        // Google lets people untick individual permissions.
        if !token.scope.split(' ').any(|s| s == SCOPE) {
            return Err(Error::Other(
                "Calendar access was not granted. Connect again and tick the calendar permission."
                    .into(),
            ));
        }
        let refresh_token = token
            .refresh_token
            .clone()
            .ok_or_else(|| Error::Other("Google did not return a lasting sign-in.".into()))?;
        let account = Account {
            client,
            refresh_token: Some(refresh_token),
        };
        *self.session.lock().await = Session {
            account: Some(account.clone()),
            access: Some(access(&token)),
        };
        Ok(account)
    }

    /// Ends the session and asks Google to revoke it. Being offline must not
    /// stop someone from disconnecting, so revoking is best effort.
    pub async fn sign_out(&self) {
        let token = self.session.lock().await.end();
        if let Some(token) = token {
            let _ = self
                .http
                .post(&self.endpoints.revoke)
                .timeout(Duration::from_secs(5))
                .form(&[("token", token)])
                .send()
                .await;
        }
    }

    /// Timed events of every calendar ticked in Google Calendar.
    pub async fn agenda(&self) -> Result<Agenda, Error> {
        let calendars: Vec<Calendar> = self
            .list(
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
            let raw: Option<Vec<RawEvent>> = self
                .list(&["calendars", &calendar.id, "events"], &query)
                .await?;
            events.extend(
                raw.unwrap_or_default()
                    .into_iter()
                    .filter_map(RawEvent::into_event),
            );
        }
        Ok(Agenda { account, events })
    }

    /// Fetches all pages of a list. `None` when it does not exist.
    async fn list<T: DeserializeOwned>(
        &self,
        path: &[&str],
        query: &[(&str, String)],
    ) -> Result<Option<Vec<T>>, Error> {
        let mut url = Url::parse(&self.endpoints.calendar).expect("valid calendar URL");
        url.path_segments_mut().expect("base URL").extend(path);
        let mut items = Vec::new();
        let mut page_token: Option<String> = None;
        loop {
            let mut request = self
                .http
                .get(url.clone())
                .bearer_auth(self.access_token().await?)
                .query(query);
            if let Some(token) = &page_token {
                request = request.query(&[("pageToken", token)]);
            }
            let response = request.send().await?;
            match response.status() {
                StatusCode::NOT_FOUND => return Ok(None),
                StatusCode::UNAUTHORIZED => {
                    // Fetch a new access token on the next sync.
                    self.session.lock().await.access = None;
                    return Err(Error::Other("Google rejected the request.".into()));
                }
                status if !status.is_success() => {
                    return Err(Error::Other(format!("Google Calendar answered {status}.")));
                }
                _ => {}
            }
            let page: Page<T> = response.json().await?;
            items.extend(page.items);
            page_token = page.next_page_token;
            if page_token.is_none() {
                return Ok(Some(items));
            }
        }
    }

    async fn access_token(&self) -> Result<String, Error> {
        let mut session = self.session.lock().await;
        let account = session.account.clone().ok_or(Error::NotConnected)?;
        let refresh_token = account.refresh_token.ok_or(Error::NotConnected)?;
        if let Some((token, expires)) = &session.access
            && Instant::now() < *expires
        {
            return Ok(token.clone());
        }
        let token = self
            .request_token(
                &account.client,
                &[
                    ("grant_type", "refresh_token"),
                    ("refresh_token", &refresh_token),
                ],
            )
            .await;
        match token {
            Ok(token) => {
                session.access = Some(access(&token));
                Ok(token.access_token)
            }
            Err(e) => {
                if e == Error::SignedOut {
                    session.end();
                }
                Err(e)
            }
        }
    }

    async fn request_token(
        &self,
        client: &Client,
        params: &[(&str, &str)],
    ) -> Result<TokenResponse, Error> {
        let mut form = params.to_vec();
        form.push(("client_id", &client.id));
        if !client.secret.is_empty() {
            form.push(("client_secret", &client.secret));
        }
        let response = self
            .http
            .post(&self.endpoints.token)
            .form(&form)
            .send()
            .await?;
        let status = response.status();
        if status.is_success() {
            return Ok(response.json().await?);
        }
        match response.json::<TokenError>().await {
            Ok(e) if e.error == "invalid_grant" => Err(Error::SignedOut),
            Ok(e) => Err(Error::Other(format!("Google sign-in failed: {}", e.error))),
            Err(_) => Err(Error::Other(format!("Google sign-in answered {status}."))),
        }
    }
}

fn access(token: &TokenResponse) -> (String, Instant) {
    let lifetime = Duration::from_secs(token.expires_in.saturating_sub(60));
    (token.access_token.clone(), Instant::now() + lifetime)
}

fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier))
}

/// Serves the loopback redirect until Google's answer arrives.
async fn wait_for_code(listener: &TcpListener, state: &str) -> Result<String, Error> {
    loop {
        let (mut stream, _) = listener.accept().await.map_err(other("Sign-in failed"))?;
        // Browsers also open idle connections and ask for a favicon.
        let read = tokio::time::timeout(Duration::from_secs(2), read_target(&mut stream)).await;
        let Ok(Some(target)) = read else { continue };
        let answer = parse_redirect(&target, state);
        let (status, text) = match &answer {
            Some(Ok(_)) => ("200 OK", "Connected! You can close this tab."),
            Some(Err(_)) => ("200 OK", "Not connected. You can close this tab."),
            None => ("404 Not Found", "Not found"),
        };
        let body = format!(
            "<!doctype html><meta charset=utf-8><title>Nudge Paw</title>\
             <body style=\"font:20px system-ui;text-align:center;margin-top:20vh\">{text}"
        );
        let _ = stream
            .write_all(
                format!(
                    "HTTP/1.1 {status}\r\nContent-Type: text/html\r\n\
                     Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            )
            .await;
        let _ = stream.shutdown().await;
        if let Some(answer) = answer {
            return answer;
        }
    }
}

/// Reads the request head and returns the path of `GET <path> HTTP/1.1`.
async fn read_target(stream: &mut TcpStream) -> Option<String> {
    let mut head = Vec::new();
    let mut chunk = [0u8; 2048];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = stream.read(&mut chunk).await.ok()?;
        if n == 0 || head.len() > 32 * 1024 {
            return None;
        }
        head.extend_from_slice(&chunk[..n]);
    }
    let head = String::from_utf8_lossy(&head);
    let mut words = head.split_whitespace();
    (words.next()? == "GET").then(|| words.next().map(Into::into))?
}

/// `None` when the request is not Google's answer to *this* sign-in.
fn parse_redirect(target: &str, state: &str) -> Option<Result<String, Error>> {
    let url = Url::parse("http://127.0.0.1").ok()?.join(target).ok()?;
    let param = |name| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };
    if param("state")? != state {
        return None;
    }
    if let Some(error) = param("error") {
        let message = match error.as_str() {
            "access_denied" => "Google access was declined.".into(),
            _ => format!("Google sign-in failed: {error}"),
        };
        return Some(Err(Error::Other(message)));
    }
    param("code").map(Ok)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex as StdMutex};

    #[test]
    fn pkce_challenge_matches_rfc_7636() {
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn redirect_must_carry_our_state() {
        assert_eq!(
            parse_redirect("/?state=s&code=4%2Fabc", "s"),
            Some(Ok("4/abc".into()))
        );
        assert_eq!(parse_redirect("/?state=evil&code=x", "s"), None);
        assert_eq!(parse_redirect("/favicon.ico", "s"), None);
        assert!(matches!(
            parse_redirect("/?state=s&error=access_denied", "s"),
            Some(Err(_))
        ));
    }

    fn account(refresh_token: Option<&str>) -> Account {
        Account {
            client: Client {
                id: "client".into(),
                secret: "s3cret".into(),
            },
            refresh_token: refresh_token.map(Into::into),
        }
    }

    /// A tiny stand-in for Google that records request heads and bodies.
    async fn fake_google() -> (Google, Arc<StdMutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let log = Arc::new(StdMutex::new(Vec::new()));
        let seen = log.clone();
        tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut request = String::new();
                let mut chunk = [0u8; 4096];
                loop {
                    let n = stream.read(&mut chunk).await.unwrap();
                    request.push_str(&String::from_utf8_lossy(&chunk[..n]));
                    let Some((head, body)) = request.split_once("\r\n\r\n") else {
                        continue;
                    };
                    let length = head
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length: ")
                                .map(|v| v.parse::<usize>().unwrap())
                        })
                        .unwrap_or(0);
                    if body.len() >= length {
                        break;
                    }
                }
                let soon = (Utc::now() + chrono::Duration::minutes(5)).to_rfc3339();
                let (status, body) = if request.contains("refresh_token=expired") {
                    ("400 Bad Request", r#"{"error":"invalid_grant"}"#.into())
                } else if request.starts_with("POST /token") {
                    (
                        "200 OK",
                        format!(
                            r#"{{"access_token":"at","expires_in":3600,"refresh_token":"rt","scope":"{SCOPE}"}}"#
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
                };
                seen.lock().unwrap().push(request);
                let reply = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(reply.as_bytes()).await.unwrap();
            }
        });
        let google = Google::with(Endpoints {
            auth: format!("{base}/auth"),
            token: format!("{base}/token"),
            revoke: format!("{base}/revoke"),
            calendar: format!("{base}/cal"),
        });
        (google, log)
    }

    #[tokio::test]
    async fn signs_in_and_reads_the_agenda() {
        let (google, log) = fake_google().await;
        // Plays the browser: follows the consent page's redirect.
        let browser = |url: String| {
            let url = Url::parse(&url).unwrap();
            let get = |name: &str| {
                url.query_pairs()
                    .find(|(k, _)| k == name)
                    .unwrap()
                    .1
                    .into_owned()
            };
            let answer = format!("{}/?state={}&code=c0de", get("redirect_uri"), get("state"));
            tokio::spawn(async move { reqwest::get(answer).await.unwrap() });
            Ok(())
        };
        let signed_in = google.sign_in(account(None).client, browser).await;
        assert_eq!(signed_in, Ok(account(Some("rt"))));

        let agenda = google.agenda().await.unwrap();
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
        assert_eq!(google.agenda().await.err(), Some(Error::SignedOut));
        assert!(!google.is_connected().await);
    }
}
