//! Sitzungen, Verschlüsselung der Refresh-Tokens und Anspruch auf deren Erneuerung
//! (ADR-008 Abschnitt 1, #156).
//!
//! Nur [`SessionStore::resolve`] erzeugt Personen-Principals aus Sitzungen; der Konstruktor
//! von `Principal` bleibt außerhalb des Crates unzugänglich.

mod keys;
mod refresh;
mod store;
mod token;

pub use keys::{CryptoError, KEY_LEN, SessionKeys, SessionKeysError};
pub use refresh::RefreshClaim;
pub use store::{
    DEFAULT_OPERATOR_ROLE, IDLE_TIMEOUT, LAST_SEEN_RESOLUTION, REFRESH_INTERVAL, SessionError,
    SessionStore,
};
pub use token::SessionToken;
