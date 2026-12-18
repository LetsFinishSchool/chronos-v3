//! Zustellziele einer Person: E-Mail-Adresse für Benachrichtigungen und Push-Abos. Alle
//! Operationen wirken nur auf die eigene Person (K-002); die Bestätigung der Adresse folgt mit
//! #329, das Versenden mit den Zustellkanälen.

mod email;
mod targets;

pub use email::{ClearEmail, EMAIL_MAX_CHARS, EmailClear, EmailSet, SetEmail, validate_email};
pub use targets::{
    NotificationTargets, NotificationTargetsOf, PersonNotificationTargets, targets_of,
};
