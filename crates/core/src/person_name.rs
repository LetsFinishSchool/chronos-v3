//! Namensregel für Personen und Gäste: getrimmt, nicht leer, höchstens
//! [`PERSON_NAME_MAX_CHARS`] Unicode-Zeichen.

use crate::error::{Error, ErrorCode};

/// Höchstlänge eines Anzeigenamens in Unicode-Zeichen.
pub const PERSON_NAME_MAX_CHARS: usize = 64;

/// Prüft einen Namen und gibt ihn getrimmt zurück. `field` benennt das Eingabefeld im
/// `validation_error` (`display_name` im Profil, `name` beim Gast).
pub fn validate_person_name<'a>(name: &'a str, field: &str) -> Result<&'a str, Error> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(field_error(field, "empty"));
    }
    if trimmed.chars().count() > PERSON_NAME_MAX_CHARS {
        return Err(field_error(field, "too_long").with("max", PERSON_NAME_MAX_CHARS.to_string()));
    }
    Ok(trimmed)
}

fn field_error(field: &str, reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", reason)
}
