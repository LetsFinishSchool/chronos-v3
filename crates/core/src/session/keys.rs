//! Schlüssel für die Verschlüsselung der Refresh-Tokens (ADR-008 Abschnitt 1).

use std::collections::BTreeMap;
use std::fmt;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

pub const KEY_LEN: usize = 32;
pub(crate) const NONCE_LEN: usize = 12;

/// Konfiguration der Sitzungsschlüssel: Kennung → 32 Byte, dazu die aktuelle Kennung.
/// Neue Tokens nutzen die aktuelle Kennung, ältere Kennungen entschlüsseln weiter (Rotation).
#[derive(Clone)]
pub struct SessionKeys {
    current: String,
    keys: BTreeMap<String, [u8; KEY_LEN]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionKeysError {
    /// Die aktuelle Kennung steht nicht unter den Schlüsseln.
    UnknownCurrentKey(String),
    /// Die Angabe enthält keinen Schlüssel.
    NoKeys,
    /// Eintrag `position` (ab 1) hat nicht die Form `kennung:schlüssel` mit einer Kennung aus
    /// Buchstaben, Ziffern, `-` und `_` und einem Base64-Schlüssel von 32 Byte. Der Wert selbst
    /// steht nie in der Meldung.
    InvalidEntry { position: usize },
    /// Zwei Einträge tragen dieselbe Kennung.
    DuplicateKeyId(String),
}

impl fmt::Display for SessionKeysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCurrentKey(id) => {
                write!(f, "current session key id `{id}` is not configured")
            }
            Self::NoKeys => f.write_str("no session key is configured"),
            Self::InvalidEntry { position } => write!(
                f,
                "session key entry {position} must be `id:base64` with a 32 byte key"
            ),
            Self::DuplicateKeyId(id) => write!(f, "session key id `{id}` is configured twice"),
        }
    }
}

impl std::error::Error for SessionKeysError {}

/// Warum ein Refresh-Token nicht ver- oder entschlüsselt werden konnte.
#[derive(Debug, PartialEq, Eq)]
pub enum CryptoError {
    /// Die Zeile nennt eine Schlüsselkennung, die nicht mehr konfiguriert ist.
    UnknownKey(String),
    /// Chiffrat, Nonce oder zugehörige Daten wurden verändert, oder der Schlüssel passt nicht.
    Rejected,
    /// Das Betriebssystem lieferte keinen Zufall.
    NoRandomness,
}

impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownKey(id) => write!(f, "session key id `{id}` is not configured"),
            Self::Rejected => f.write_str("refresh token ciphertext was rejected"),
            Self::NoRandomness => f.write_str("no randomness from the operating system"),
        }
    }
}

impl std::error::Error for CryptoError {}

pub(crate) struct Sealed {
    pub ciphertext: Vec<u8>,
    pub nonce: [u8; NONCE_LEN],
    pub key_id: String,
}

impl SessionKeys {
    pub fn new(
        current: impl Into<String>,
        keys: impl IntoIterator<Item = (String, [u8; KEY_LEN])>,
    ) -> Result<Self, SessionKeysError> {
        let current = current.into();
        let keys: BTreeMap<_, _> = keys.into_iter().collect();
        if !keys.contains_key(&current) {
            return Err(SessionKeysError::UnknownCurrentKey(current));
        }
        Ok(Self { current, keys })
    }

    /// Liest die Angabe aus der Umgebung: `kennung:schlüssel,kennung:schlüssel`, Schlüssel als
    /// Base64 von 32 Byte. Der **erste** Eintrag ist der aktuelle; alle weiteren entschlüsseln
    /// nur noch (Rotation: neuen Schlüssel vorn eintragen, den alten dahinter lassen).
    pub fn from_spec(spec: &str) -> Result<Self, SessionKeysError> {
        if spec.trim().is_empty() {
            return Err(SessionKeysError::NoKeys);
        }
        let mut current = None;
        let mut keys = BTreeMap::new();
        for (index, entry) in spec.split(',').enumerate() {
            let invalid = SessionKeysError::InvalidEntry {
                position: index + 1,
            };
            let (id, encoded) = entry
                .trim()
                .split_once(':')
                .ok_or_else(|| invalid.clone())?;
            let valid_id = !id.is_empty()
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
            let key: [u8; KEY_LEN] = STANDARD
                .decode(encoded)
                .ok()
                .and_then(|bytes| bytes.try_into().ok())
                .filter(|_| valid_id)
                .ok_or(invalid)?;
            if keys.insert(id.to_owned(), key).is_some() {
                return Err(SessionKeysError::DuplicateKeyId(id.to_owned()));
            }
            current.get_or_insert_with(|| id.to_owned());
        }
        let current = current.ok_or(SessionKeysError::NoKeys)?;
        Ok(Self { current, keys })
    }

    fn cipher(&self, key_id: &str) -> Result<Aes256Gcm, CryptoError> {
        let key = self
            .keys
            .get(key_id)
            .ok_or_else(|| CryptoError::UnknownKey(key_id.to_owned()))?;
        Ok(Aes256Gcm::new(&(*key).into()))
    }

    /// `associated_data` bindet das Chiffrat an seine Zeile (Hash des Sitzungs-Tokens), damit
    /// es sich nicht in eine andere Sitzung kopieren lässt.
    pub(crate) fn seal(
        &self,
        plaintext: &[u8],
        associated_data: &[u8],
    ) -> Result<Sealed, CryptoError> {
        let cipher = self.cipher(&self.current)?;
        let mut nonce = [0; NONCE_LEN];
        getrandom::fill(&mut nonce).map_err(|_| CryptoError::NoRandomness)?;
        let ciphertext = cipher
            .encrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: plaintext,
                    aad: associated_data,
                },
            )
            .map_err(|_| CryptoError::Rejected)?;
        Ok(Sealed {
            ciphertext,
            nonce,
            key_id: self.current.clone(),
        })
    }

    /// Verschlüsselt `plaintext` für einen Wert, der beim Browser liegt (Cookie): mit dem
    /// aktuellen Schlüssel und demselben Verfahren wie das Refresh-Token. Das Ergebnis besteht
    /// nur aus `A–Z a–z 0–9 - _ .` und ist damit ohne Kodierung als Cookie-Wert zulässig.
    /// `purpose` bindet das Chiffrat an seinen Zweck, ein Wert lässt sich nicht für einen
    /// anderen Cookie wiederverwenden.
    pub fn seal_text(&self, plaintext: &[u8], purpose: &str) -> Result<String, CryptoError> {
        let sealed = self.seal(plaintext, purpose.as_bytes())?;
        Ok(format!(
            "{}.{}.{}",
            URL_SAFE_NO_PAD.encode(sealed.nonce),
            URL_SAFE_NO_PAD.encode(sealed.ciphertext),
            sealed.key_id
        ))
    }

    /// Gegenstück zu [`Self::seal_text`]; jede Abweichung (Form, Schlüssel, Zweck, Inhalt) ist
    /// `Rejected` oder `UnknownKey`.
    pub fn open_text(&self, value: &str, purpose: &str) -> Result<Vec<u8>, CryptoError> {
        let mut parts = value.splitn(3, '.');
        let (Some(nonce), Some(ciphertext), Some(key_id)) =
            (parts.next(), parts.next(), parts.next())
        else {
            return Err(CryptoError::Rejected);
        };
        let nonce = URL_SAFE_NO_PAD
            .decode(nonce)
            .map_err(|_| CryptoError::Rejected)?;
        let ciphertext = URL_SAFE_NO_PAD
            .decode(ciphertext)
            .map_err(|_| CryptoError::Rejected)?;
        self.open(key_id, &nonce, &ciphertext, purpose.as_bytes())
    }

    pub(crate) fn open(
        &self,
        key_id: &str,
        nonce: &[u8],
        ciphertext: &[u8],
        associated_data: &[u8],
    ) -> Result<Vec<u8>, CryptoError> {
        let cipher = self.cipher(key_id)?;
        let nonce: [u8; NONCE_LEN] = nonce.try_into().map_err(|_| CryptoError::Rejected)?;
        cipher
            .decrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: ciphertext,
                    aad: associated_data,
                },
            )
            .map_err(|_| CryptoError::Rejected)
    }
}

impl fmt::Debug for SessionKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionKeys")
            .field("current", &self.current)
            .field("key_ids", &self.keys.keys().collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(current: &str, ids: &[&str]) -> SessionKeys {
        SessionKeys::new(
            current,
            ids.iter()
                .enumerate()
                .map(|(i, id)| ((*id).to_owned(), [i as u8 + 1; KEY_LEN])),
        )
        .unwrap()
    }

    #[test]
    fn round_trips_and_uses_the_current_key_id() {
        let keys = keys("k1", &["k1"]);
        let sealed = keys.seal(b"refresh", b"row").unwrap();
        assert_eq!(sealed.key_id, "k1");
        assert_ne!(sealed.ciphertext, b"refresh");
        let plain = keys
            .open(&sealed.key_id, &sealed.nonce, &sealed.ciphertext, b"row")
            .unwrap();
        assert_eq!(plain, b"refresh");
    }

    #[test]
    fn rejects_a_modified_ciphertext() {
        let keys = keys("k1", &["k1"]);
        let mut sealed = keys.seal(b"refresh", b"row").unwrap();
        sealed.ciphertext[0] ^= 1;
        let result = keys.open("k1", &sealed.nonce, &sealed.ciphertext, b"row");
        assert_eq!(result, Err(CryptoError::Rejected));
    }

    #[test]
    fn rejects_other_associated_data() {
        let keys = keys("k1", &["k1"]);
        let sealed = keys.seal(b"refresh", b"row-a").unwrap();
        let result = keys.open("k1", &sealed.nonce, &sealed.ciphertext, b"row-b");
        assert_eq!(result, Err(CryptoError::Rejected));
    }

    #[test]
    fn old_key_still_decrypts_after_rotation() {
        let before = keys("k1", &["k1"]);
        let sealed = before.seal(b"refresh", b"row").unwrap();

        let after = keys("k2", &["k1", "k2"]);
        assert_eq!(after.seal(b"x", b"row").unwrap().key_id, "k2");
        let plain = after
            .open(&sealed.key_id, &sealed.nonce, &sealed.ciphertext, b"row")
            .unwrap();
        assert_eq!(plain, b"refresh");
    }

    #[test]
    fn removed_key_is_reported_by_id() {
        let sealed = keys("k1", &["k1"]).seal(b"refresh", b"row").unwrap();
        let result = keys("k2", &["k2"]).open("k1", &sealed.nonce, &sealed.ciphertext, b"row");
        assert_eq!(result, Err(CryptoError::UnknownKey("k1".to_owned())));
    }

    #[test]
    fn current_key_must_be_configured() {
        let result = SessionKeys::new("missing", [("k1".to_owned(), [0; KEY_LEN])]);
        assert_eq!(
            result.unwrap_err(),
            SessionKeysError::UnknownCurrentKey("missing".to_owned())
        );
    }

    fn spec_key(byte: u8) -> String {
        STANDARD.encode([byte; KEY_LEN])
    }

    #[test]
    fn spec_takes_the_first_entry_as_current_and_keeps_the_others() {
        let spec = format!("new:{},old_1:{}", spec_key(2), spec_key(1));
        let keys = SessionKeys::from_spec(&spec).unwrap();
        assert_eq!(keys.seal(b"x", b"row").unwrap().key_id, "new");
        let old = SessionKeys::from_spec(&format!("old_1:{}", spec_key(1)))
            .unwrap()
            .seal(b"x", b"row")
            .unwrap();
        assert_eq!(
            keys.open("old_1", &old.nonce, &old.ciphertext, b"row")
                .unwrap(),
            b"x"
        );
    }

    #[test]
    fn spec_rejects_bad_entries_without_echoing_them() {
        let secret = "c2VjcmV0LXNlY3JldC1zZWNyZXQ=";
        for spec in [
            "".to_owned(),
            "   ".to_owned(),
            format!("k1:{}", spec_key(1)) + ",",
            "no-colon".to_owned(),
            ":".to_owned(),
            format!(":{}", spec_key(1)),
            format!("bad id:{}", spec_key(1)),
            format!("k.1:{}", spec_key(1)),
            format!("k1:{secret}"),
            format!("k1:{}", STANDARD.encode([1; 31])),
            format!("k1:{}", STANDARD.encode([1; 33])),
            "k1:***".to_owned(),
            format!("k1:{},k1:{}", spec_key(1), spec_key(2)),
        ] {
            let error = SessionKeys::from_spec(&spec).unwrap_err();
            let message = error.to_string();
            assert!(!message.contains(secret), "{spec}: {message}");
            assert!(!message.contains(&spec_key(1)), "{spec}: {message}");
        }
        assert_eq!(
            SessionKeys::from_spec("").unwrap_err(),
            SessionKeysError::NoKeys
        );
        assert_eq!(
            SessionKeys::from_spec(&format!("a:{},b:short", spec_key(1))).unwrap_err(),
            SessionKeysError::InvalidEntry { position: 2 }
        );
        assert_eq!(
            SessionKeys::from_spec(&format!("k1:{},k1:{}", spec_key(1), spec_key(2))).unwrap_err(),
            SessionKeysError::DuplicateKeyId("k1".to_owned())
        );
    }

    #[test]
    fn sealed_text_is_cookie_safe_and_round_trips() {
        let keys = keys("k1", &["k1"]);
        let value = keys.seal_text(b"state=abc; nonce=\"x\"", "login").unwrap();
        assert!(
            value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.')),
            "{value}"
        );
        assert!(!value.contains("state"));
        assert_eq!(
            keys.open_text(&value, "login").unwrap(),
            b"state=abc; nonce=\"x\""
        );
    }

    #[test]
    fn sealed_text_is_bound_to_its_purpose_and_rejects_tampering() {
        let keys = keys("k1", &["k1"]);
        let value = keys.seal_text(b"payload", "login").unwrap();
        assert_eq!(keys.open_text(&value, "other"), Err(CryptoError::Rejected));
        let (head, tail) = value.split_at(value.find('.').unwrap() + 2);
        let flipped = if tail.starts_with('A') { 'B' } else { 'A' };
        let tampered = format!("{head}{flipped}{}", &tail[1..]);
        assert_eq!(
            keys.open_text(&tampered, "login"),
            Err(CryptoError::Rejected)
        );
        for malformed in ["", "a", "a.b", "!!.!!.k1", "AAAA.AAAA.k1"] {
            assert!(keys.open_text(malformed, "login").is_err(), "{malformed}");
        }
    }

    #[test]
    fn sealed_text_of_a_removed_key_is_reported_by_id() {
        let value = keys("k1", &["k1"]).seal_text(b"x", "login").unwrap();
        assert_eq!(
            keys("k2", &["k2"]).open_text(&value, "login"),
            Err(CryptoError::UnknownKey("k1".to_owned()))
        );
    }

    #[test]
    fn debug_output_hides_key_material() {
        let text = format!("{:?}", keys("k1", &["k1"]));
        assert!(!text.contains("[1, 1"));
    }
}
