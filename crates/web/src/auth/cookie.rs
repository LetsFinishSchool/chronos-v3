//! Lesen und Schreiben der beiden Cookies. Beide tragen das Präfix `__Host-`: Der Browser nimmt
//! sie nur mit `Secure`, `Path=/` und ohne `Domain` an, eine Nachbar-Subdomain kann sie nicht
//! überschreiben (ADR-008).

use std::time::Duration;

use axum::http::{HeaderMap, HeaderValue, header::COOKIE};

pub(super) const SESSION: &str = "__Host-chronos_session";
pub(crate) const GUEST: &str = "__Host-chronos_guest";
pub(super) const LOGIN_STATE: &str = "__Host-chronos_login";

/// Wert des Cookies `name`; bei mehreren Köpfen oder gleichnamigen Cookies gilt das erste.
pub(crate) fn read(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .flat_map(|header| header.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_owned())
}

/// `Set-Cookie` für einen Wert aus `A–Z a–z 0–9 - _ .`; jeder andere Wert wäre ein Fehler im
/// Aufrufer und liefert `None`.
pub(crate) fn set(name: &str, value: &str, max_age: Duration) -> Option<HeaderValue> {
    let safe = value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
    safe.then(|| header(name, value, max_age.as_secs()))
        .flatten()
}

/// `Set-Cookie`, das den Cookie im Browser löscht.
pub(super) fn clear(name: &str) -> HeaderValue {
    header(name, "", 0).expect("a fixed cookie name is a valid header value")
}

fn header(name: &str, value: &str, max_age_secs: u64) -> Option<HeaderValue> {
    HeaderValue::from_str(&format!(
        "{name}={value}; Max-Age={max_age_secs}; Path=/; Secure; HttpOnly; SameSite=Lax"
    ))
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(values: &[&str]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for value in values {
            headers.append(COOKIE, HeaderValue::from_str(value).unwrap());
        }
        headers
    }

    #[test]
    fn reads_a_cookie_among_others_and_over_several_headers() {
        let headers = headers(&["a=1; __Host-x=two;b=3", "c=4"]);
        assert_eq!(read(&headers, "__Host-x").as_deref(), Some("two"));
        assert_eq!(read(&headers, "c").as_deref(), Some("4"));
        assert_eq!(read(&headers, "missing"), None);
    }

    #[test]
    fn the_first_of_two_equally_named_cookies_wins_and_names_match_exactly() {
        let headers = headers(&["x=first; x=second; xx=other"]);
        assert_eq!(read(&headers, "x").as_deref(), Some("first"));
        assert_eq!(read(&headers, "x2"), None);
    }

    #[test]
    fn set_carries_every_attribute_of_a_host_cookie_and_no_domain() {
        let value = set(SESSION, "abc-_.", Duration::from_secs(600)).unwrap();
        assert_eq!(
            value.to_str().unwrap(),
            "__Host-chronos_session=abc-_.; Max-Age=600; Path=/; Secure; HttpOnly; SameSite=Lax"
        );
        assert!(!value.to_str().unwrap().contains("Domain"));
    }

    #[test]
    fn set_refuses_values_that_need_quoting() {
        for value in ["a b", "a;b", "a\"b", "ä", "a\r\nSet-Cookie: x=y"] {
            assert!(set(SESSION, value, Duration::ZERO).is_none(), "{value:?}");
        }
    }

    #[test]
    fn clear_expires_the_cookie_with_the_same_attributes() {
        assert_eq!(
            clear(LOGIN_STATE).to_str().unwrap(),
            "__Host-chronos_login=; Max-Age=0; Path=/; Secure; HttpOnly; SameSite=Lax"
        );
    }
}
