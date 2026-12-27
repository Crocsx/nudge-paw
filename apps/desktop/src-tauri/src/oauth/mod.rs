//! Signing in to a calendar service (OAuth for desktop apps: system browser,
//! loopback redirect, PKCE) and staying signed in. What differs between services
//! is in their [`Provider`].

mod redirect;

use std::time::{Duration, Instant};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::{RequestBuilder, StatusCode};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use tokio::{
    net::TcpListener,
    sync::{Mutex, Notify},
};
use url::Url;

use self::redirect::wait_for_code;

use crate::{
    calendar::Event,
    config::{ACCOUNT_TIMEOUT, SIGN_IN_TIMEOUT},
    secrets,
    utils::random_token,
};

#[derive(Debug, PartialEq)]
pub enum Error {
    /// There is no session (any more), e.g. the user just disconnected.
    NotConnected,
    /// The named service no longer accepts our sign-in; the user has to connect
    /// again.
    SignedOut(&'static str),
    Other(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotConnected => f.write_str("Not connected."),
            Self::SignedOut(name) => write!(f, "{name} sign-in expired. Please connect again."),
            Self::Other(message) => f.write_str(message),
        }
    }
}

fn other(context: &str) -> impl Fn(std::io::Error) -> Error {
    move |e| Error::Other(format!("{context}: {e}"))
}

/// A service whose calendars can be read after signing in.
pub trait Provider: Send + Sync + Sized + 'static {
    /// The account's name in the scheduler and in the keyring.
    const KEY: &'static str;
    /// What people call the service.
    const NAME: &'static str;
    /// The name of this computer in the redirect. The port is added to it.
    const REDIRECT_HOST: &'static str;

    /// The app as registered with the service.
    type Client: Clone + PartialEq + Serialize + DeserializeOwned + Send + Sync;

    /// The client this build came with, if any.
    fn built_in() -> Option<Self::Client>;

    /// The consent page, without what is specific to one sign-in.
    fn auth_url(&self, client: &Self::Client) -> Url;

    fn token_url(&self, client: &Self::Client) -> Url;

    /// What identifies the client when asking for a token.
    fn token_params(client: &Self::Client) -> Vec<(&str, &str)>;

    /// Whether the user allowed what we need.
    fn check_scope(_granted: &str) -> Result<(), Error> {
        Ok(())
    }

    /// Where to withdraw a sign-in, if the service has such a thing.
    fn revoke_url(&self) -> Option<&str> {
        None
    }

    /// The timed events of the near future.
    fn agenda(connection: &Connection<Self>) -> impl Future<Output = Result<Agenda, Error>> + Send;
}

pub struct Agenda {
    pub account: String,
    pub events: Vec<Event>,
}

/// What is remembered between runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account<C> {
    pub client: C,
    /// Missing after disconnecting, so the client does not have to be entered
    /// again.
    pub refresh_token: Option<String>,
}

struct Session<C> {
    account: Option<Account<C>>,
    /// Access token and when to stop using it.
    access: Option<(String, Instant)>,
    /// Whether the account differs from the one in the keyring.
    unsaved: bool,
}

impl<C> Session<C> {
    /// Keeps the client but forgets the sign-in, which is returned.
    fn end(&mut self) -> Option<String> {
        self.access = None;
        let token = self.account.as_mut()?.refresh_token.take();
        self.unsaved |= token.is_some();
        token
    }
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
    refresh_token: Option<String>,
    #[serde(default)]
    scope: String,
}

impl TokenResponse {
    fn access(&self) -> (String, Instant) {
        let lifetime = Duration::from_secs(self.expires_in.saturating_sub(60));
        (self.access_token.clone(), Instant::now() + lifetime)
    }
}

#[derive(Deserialize)]
struct TokenError {
    error: String,
}

/// The user's account with one service.
pub struct Connection<P: Provider> {
    pub provider: P,
    pub http: reqwest::Client,
    /// Asks for a sync without waiting for the next one.
    pub sync_now: Notify,
    /// Gives up on a sign-in the user abandoned.
    pub cancel: Notify,
    session: Mutex<Session<P::Client>>,
}

impl<P: Provider> Connection<P> {
    pub fn new(provider: P) -> Self {
        let http = reqwest::Client::builder()
            .timeout(ACCOUNT_TIMEOUT)
            .build()
            .expect("HTTP client");
        Self {
            provider,
            http,
            sync_now: Notify::new(),
            cancel: Notify::new(),
            session: Mutex::new(Session {
                account: None,
                access: None,
                unsaved: false,
            }),
        }
    }

    pub async fn account(&self) -> Option<Account<P::Client>> {
        self.session.lock().await.account.clone()
    }

    pub async fn is_connected(&self) -> bool {
        self.account()
            .await
            .is_some_and(|account| account.refresh_token.is_some())
    }

    /// Resumes with the account of an earlier run.
    pub async fn resume(&self, account: Account<P::Client>) {
        *self.session.lock().await = Session {
            account: Some(account),
            access: None,
            unsaved: false,
        };
    }

    /// Puts the account in the keyring if it changed. The session stays locked
    /// meanwhile, so an older account can never overwrite a newer one.
    pub async fn save(&self) -> Result<(), String> {
        let mut session = self.session.lock().await;
        if !session.unsaved {
            return Ok(());
        }
        let json = serde_json::to_string(&session.account).map_err(|e| e.to_string())?;
        secrets::save(P::KEY, json).await?;
        session.unsaved = false;
        Ok(())
    }

    /// Runs the whole sign-in.
    pub async fn sign_in(
        &self,
        client: P::Client,
        open_browser: impl FnOnce(String) -> Result<(), String>,
    ) -> Result<(), Error> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(other("Could not start sign-in"))?;
        let port = listener
            .local_addr()
            .map_err(other("Could not start sign-in"))?
            .port();
        let redirect = format!("http://{}:{port}", P::REDIRECT_HOST);
        let verifier = random_token();
        let state = random_token();

        let mut url = self.provider.auth_url(&client);
        url.query_pairs_mut().extend_pairs([
            ("redirect_uri", redirect.as_str()),
            ("response_type", "code"),
            ("code_challenge", &challenge(&verifier)),
            ("code_challenge_method", "S256"),
            ("state", &state),
        ]);
        open_browser(url.into())
            .map_err(|e| Error::Other(format!("Could not open the browser: {e}")))?;

        let code = tokio::time::timeout(SIGN_IN_TIMEOUT, wait_for_code(&listener, &state, P::NAME))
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
        P::check_scope(&token.scope)?;
        let access = token.access();
        let refresh_token = token.refresh_token.ok_or_else(|| {
            Error::Other(format!("{} did not return a lasting sign-in.", P::NAME))
        })?;
        *self.session.lock().await = Session {
            account: Some(Account {
                client,
                refresh_token: Some(refresh_token),
            }),
            access: Some(access),
            unsaved: true,
        };
        Ok(())
    }

    /// Ends the session and asks the service to revoke it. Being offline must
    /// not stop someone from disconnecting, so revoking is best effort.
    pub async fn sign_out(&self) {
        let token = self.session.lock().await.end();
        if let (Some(token), Some(url)) = (token, self.provider.revoke_url()) {
            let _ = self
                .http
                .post(url)
                .timeout(Duration::from_secs(5))
                .form(&[("token", token)])
                .send()
                .await;
        }
    }

    /// Sends a request as the user. `None` when what it asks for does not exist.
    pub async fn fetch<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
    ) -> Result<Option<T>, Error> {
        let token = self.access_token().await?;
        let response = request
            .bearer_auth(token)
            .send()
            .await
            .map_err(Self::unreachable)?;
        match response.status() {
            StatusCode::NOT_FOUND => Ok(None),
            StatusCode::UNAUTHORIZED => {
                // Fetch a new access token on the next sync.
                self.session.lock().await.access = None;
                Err(Error::Other(format!("{} rejected the request.", P::NAME)))
            }
            status if !status.is_success() => Err(Error::Other(format!(
                "{} Calendar answered {status}.",
                P::NAME
            ))),
            _ => response.json().await.map(Some).map_err(Self::unreachable),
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
                session.access = Some(token.access());
                // Some services replace the refresh token every time.
                if let Some(new) = token.refresh_token
                    && new != refresh_token
                {
                    session.account = Some(Account {
                        client: account.client,
                        refresh_token: Some(new),
                    });
                    session.unsaved = true;
                }
                Ok(token.access_token)
            }
            Err(e) => {
                if matches!(e, Error::SignedOut(_)) {
                    session.end();
                }
                Err(e)
            }
        }
    }

    async fn request_token(
        &self,
        client: &P::Client,
        params: &[(&str, &str)],
    ) -> Result<TokenResponse, Error> {
        let mut form = params.to_vec();
        form.extend(P::token_params(client));
        let response = self
            .http
            .post(self.provider.token_url(client))
            .form(&form)
            .send()
            .await
            .map_err(Self::unreachable)?;
        let status = response.status();
        if status.is_success() {
            return response.json().await.map_err(Self::unreachable);
        }
        Err(match response.json::<TokenError>().await {
            Ok(e) if ["invalid_grant", "interaction_required"].contains(&e.error.as_str()) => {
                Error::SignedOut(P::NAME)
            }
            Ok(e) => Error::Other(format!("{} sign-in failed: {}", P::NAME, e.error)),
            Err(_) => Error::Other(format!("{} sign-in answered {status}.", P::NAME)),
        })
    }

    fn unreachable(e: reqwest::Error) -> Error {
        // The URL can contain calendar ids, so keep it out of messages.
        Error::Other(format!("Could not reach {}: {}", P::NAME, e.without_url()))
    }
}

fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::{Arc, Mutex as StdMutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn pkce_challenge_matches_rfc_7636() {
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    /// The requests a [`fake_service`] got: heads and bodies.
    pub type Log = Arc<StdMutex<Vec<String>>>;

    /// A tiny stand-in for a calendar service. `answer` gets its address and the
    /// request, and returns a status and a JSON body.
    pub async fn fake_service(answer: fn(&str, &str) -> (&'static str, String)) -> (String, Log) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let log = Log::default();
        let (address, seen) = (base.clone(), log.clone());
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
                let (status, body) = answer(&address, &request);
                seen.lock().unwrap().push(request);
                let reply = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream.write_all(reply.as_bytes()).await.unwrap();
            }
        });
        (base, log)
    }

    /// Plays the browser: follows the consent page's redirect.
    pub fn consent(url: String) -> Result<(), String> {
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
    }
}
