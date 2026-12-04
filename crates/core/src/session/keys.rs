//! Schlüssel für die Verschlüsselung der Refresh-Tokens (ADR-008 Abschnitt 1).

use std::collections::BTreeMap;
use std::fmt;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};

pub const KEY_LEN: usize = 32;
pub(crate) const NONCE_LEN: usize = 12;

/// Konfiguration der Sitzungsschlüssel: Kennung → 32 Byte, dazu die aktuelle Kennung.
/// Neue Tokens nutzen die aktuelle Kennung, ältere Kennungen entschlüsseln weiter (Rotation).
/// Das Laden aus der Umgebung gehört zu #158.
#[derive(Clone)]
pub struct SessionKeys {
    current: String,
    keys: BTreeMap<String, [u8; KEY_LEN]>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SessionKeysError {
    /// Die aktuelle Kennung steht nicht unter den Schlüsseln.
    UnknownCurrentKey(String),
}

impl fmt::Display for SessionKeysError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCurrentKey(id) => {
                write!(f, "current session key id `{id}` is not configured")
            }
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

    #[test]
    fn debug_output_hides_key_material() {
        let text = format!("{:?}", keys("k1", &["k1"]));
        assert!(!text.contains("[1, 1"));
    }
}
