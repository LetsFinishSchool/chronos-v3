//! Prüfungen an der Grenze zum Browser: wohin zurückgeleitet wird und welche Adresse gilt.

use url::Url;

/// Ziel nach der Anmeldung, wenn `return_to` fehlt oder nicht zulässig ist.
pub(super) const HOME: &str = "/";

/// Nur ein Pfad auf dieser Seite ist ein zulässiges Ziel: Er beginnt mit `/`, aber nicht mit
/// `//`. Ein Backslash und Steuerzeichen (Tabulator, Zeilenumbruch) sind ebenfalls verboten,
/// weil Browser sie ignorieren oder wie `/` lesen und aus `/\evil.example` so ein fremdes Ziel
/// würde.
pub(super) fn safe_return_to(requested: Option<&str>) -> &str {
    match requested {
        Some(path)
            if path.starts_with('/')
                && !path.starts_with("//")
                && !path.bytes().any(|b| b == b'\\' || b.is_ascii_control()) =>
        {
            path
        }
        _ => HOME,
    }
}

/// Aus der öffentlichen Adresse wird nur die Herkunft gebraucht (`https://host[:port]`).
pub(super) fn origin_of(public_url: &str) -> Option<String> {
    let url = Url::parse(public_url).ok()?;
    let supported = matches!(url.scheme(), "http" | "https") && url.host_str().is_some();
    supported.then(|| url.origin().ascii_serialization())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_paths_pass() {
        for path in ["/", "/teams", "/teams/1?tab=a#x", "/a//b", "/%2F%2Fevil"] {
            assert_eq!(safe_return_to(Some(path)), path);
        }
    }

    #[test]
    fn everything_else_becomes_the_start_page() {
        for path in [
            "https://evil.example",
            "//evil.example",
            "//",
            "/\\evil.example",
            "/\t/evil.example",
            "/a\r\nSet-Cookie: x=y",
            "evil.example",
            "javascript:alert(1)",
            "",
            "teams",
        ] {
            assert_eq!(safe_return_to(Some(path)), HOME, "{path:?}");
        }
        assert_eq!(safe_return_to(None), HOME);
    }

    #[test]
    fn origin_of_drops_path_and_default_port() {
        assert_eq!(
            origin_of("https://chronos.example/").as_deref(),
            Some("https://chronos.example")
        );
        assert_eq!(
            origin_of("https://chronos.example:443/x?y").as_deref(),
            Some("https://chronos.example")
        );
        assert_eq!(
            origin_of("http://localhost:8080").as_deref(),
            Some("http://localhost:8080")
        );
        for invalid in ["", "chronos.example", "ftp://chronos.example", "https://"] {
            assert_eq!(origin_of(invalid), None, "{invalid}");
        }
    }
}
