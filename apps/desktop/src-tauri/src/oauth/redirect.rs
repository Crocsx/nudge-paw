//! The small local web server that a calendar service sends the browser back to.

use std::time::Duration;

use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};
use url::Url;

use super::{Error, other};
use crate::config::APP_NAME;

/// Serves the loopback redirect until the service's answer arrives.
pub async fn wait_for_code(
    listener: &TcpListener,
    state: &str,
    service: &str,
) -> Result<String, Error> {
    loop {
        let (mut stream, _) = listener.accept().await.map_err(other("Sign-in failed"))?;
        // Browsers also open idle connections and ask for a favicon.
        let read = tokio::time::timeout(Duration::from_secs(2), read_target(&mut stream)).await;
        let Ok(Some(target)) = read else { continue };
        let answer = parse_redirect(&target, state, service);
        let (status, text) = match &answer {
            Some(Ok(_)) => ("200 OK", "Connected! You can close this tab."),
            Some(Err(_)) => ("200 OK", "Not connected. You can close this tab."),
            None => ("404 Not Found", "Not found"),
        };
        let body = format!(
            "<!doctype html><meta charset=utf-8><title>{APP_NAME}</title>\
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

/// `None` when the request is not the service's answer to *this* sign-in.
fn parse_redirect(target: &str, state: &str, service: &str) -> Option<Result<String, Error>> {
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
            "access_denied" => format!("{service} access was declined."),
            _ => format!("{service} sign-in failed: {error}"),
        };
        return Some(Err(Error::Other(message)));
    }
    param("code").map(Ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirect_must_carry_our_state() {
        assert_eq!(
            parse_redirect("/?state=s&code=4%2Fabc", "s", "Google"),
            Some(Ok("4/abc".into()))
        );
        assert_eq!(parse_redirect("/?state=evil&code=x", "s", "Google"), None);
        assert_eq!(parse_redirect("/favicon.ico", "s", "Google"), None);
        assert!(matches!(
            parse_redirect("/?state=s&error=access_denied", "s", "Google"),
            Some(Err(_))
        ));
    }
}
