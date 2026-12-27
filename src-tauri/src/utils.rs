//! Helpers that know nothing about the app.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use url::Url;

/// 256 random bits, safe to use in URLs.
pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("system randomness");
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Between 0 and 1.
pub fn random_fraction() -> f64 {
    let mut bytes = [0u8; 4];
    getrandom::fill(&mut bytes).expect("system randomness");
    f64::from(u32::from_le_bytes(bytes)) / f64::from(u32::MAX)
}

/// Moves towards `to` by at most `step`.
pub fn approach(from: f64, to: f64, step: f64) -> f64 {
    from + (to - from).clamp(-step, step)
}

pub fn https_url(text: &str) -> Option<Url> {
    Url::parse(text).ok().filter(|url| url.scheme() == "https")
}

/// The https links in a text, which may be HTML.
pub fn https_links(text: &str) -> impl Iterator<Item = Url> {
    text.split(|c: char| c.is_whitespace() || "<>\"'".contains(c))
        .filter_map(|word| https_url(word.trim_end_matches([',', ';', '.', ')'])))
}

/// Whether the URL is on the site or one of its subdomains.
pub fn is_on_site(url: &Url, site: &str) -> bool {
    url.host_str()
        .and_then(|host| host.strip_suffix(site))
        .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

pub fn log_error<T, E: std::fmt::Display>(result: Result<T, E>) {
    if let Err(e) = result {
        eprintln!("{e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_https_links() {
        let links: Vec<String> = https_links("<a href=\"https://a.example/x\">, http://b.example")
            .map(Into::into)
            .collect();
        assert_eq!(links, ["https://a.example/x"]);
    }

    #[test]
    fn a_similar_host_is_another_site() {
        let on_zoom = |url: &str| is_on_site(&Url::parse(url).unwrap(), "zoom.us");
        assert!(on_zoom("https://zoom.us/j/1"));
        assert!(on_zoom("https://acme.zoom.us/j/1"));
        assert!(!on_zoom("https://notzoom.us/j/1"));
    }

    #[test]
    fn approaches_without_overshooting() {
        assert_eq!(approach(0.0, 10.0, 4.0), 4.0);
        assert_eq!(approach(8.0, 10.0, 4.0), 10.0);
        assert_eq!(approach(8.0, 0.0, 4.0), 4.0);
    }
}
