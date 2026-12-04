//! Sitzungs-Token: Zufallswert im Cookie, in der Datenbank nur sein Hash.

use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

const TOKEN_BYTES: usize = 32;

/// Wert des Sitzungs-Cookies. Das Token ist ein Geheimnis und steht deshalb nie in `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct SessionToken(String);

impl SessionToken {
    /// Erzeugt ein neues Token aus 256 Bit Zufall des Betriebssystems, URL-sicher kodiert.
    pub(crate) fn generate() -> Result<Self, getrandom::Error> {
        let mut bytes = [0; TOKEN_BYTES];
        getrandom::fill(&mut bytes)?;
        Ok(Self(URL_SAFE_NO_PAD.encode(bytes)))
    }

    /// Für den Wert aus dem Cookie (#158). Ob er zu einer Sitzung gehört, klärt erst die Suche.
    pub fn from_cookie_value(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn hash(&self) -> [u8; 32] {
        Sha256::digest(self.0.as_bytes()).into()
    }
}

impl fmt::Debug for SessionToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SessionToken(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_tokens_are_url_safe_and_at_least_128_bit() {
        let token = SessionToken::generate().unwrap();
        assert!(
            token
                .as_str()
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        );
        let decoded = URL_SAFE_NO_PAD.decode(token.as_str()).unwrap();
        assert!(decoded.len() * 8 >= 128);
    }

    #[test]
    fn generated_tokens_differ() {
        assert_ne!(
            SessionToken::generate().unwrap(),
            SessionToken::generate().unwrap()
        );
    }

    #[test]
    fn debug_hides_the_value() {
        let token = SessionToken::from_cookie_value("secret-value");
        assert!(!format!("{token:?}").contains("secret-value"));
    }
}
