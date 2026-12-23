//! Fachbereich „Person“: das eigene Profil (Anzeigename und Sprache) lesen und ändern.
//! Die Operationen arbeiten immer auf der Person des Principals; es gibt keine Eingabe, mit der
//! man ein fremdes Profil wählen könnte.

use chronos_core::schema::JsonSchema;
use chronos_core::schema::schemars::{Schema, SchemaGenerator, json_schema};
use chronos_core::{Context, Error, ErrorCode};
use serde::Serialize;

mod get;
mod update;

pub use get::{GetProfile, PersonGetProfile};
pub use update::{PersonUpdateProfile, UpdateProfile};

/// Höchstlänge eines Anzeigenamens in Unicode-Zeichen.
pub const PERSON_NAME_MAX_CHARS: usize = 64;

const LANGUAGE_MIN_CHARS: usize = 2;
const LANGUAGE_MAX_CHARS: usize = 35;

// Beide Felder stehen immer in der Antwort, auch als `null`; `#[schemars(required)]` allein ließe
// das `null` aus dem Schema fallen.
fn nullable_string(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "type": ["string", "null"] })
}

/// The profile of the signed-in person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct Profile {
    /// Display name; `null` while none is set.
    #[schemars(required, schema_with = "nullable_string")]
    pub display_name: Option<String>,
    /// Chosen language as a BCP-47-like tag; `null` means the browser language applies.
    #[schemars(required, schema_with = "nullable_string")]
    pub language: Option<String>,
}

/// Prüft einen Anzeigenamen und gibt ihn getrimmt zurück. Gezählt werden Unicode-Zeichen.
pub fn validate_display_name(name: &str) -> Result<&str, Error> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(field_error("display_name", "empty"));
    }
    if trimmed.chars().count() > PERSON_NAME_MAX_CHARS {
        return Err(
            field_error("display_name", "too_long").with("max", PERSON_NAME_MAX_CHARS.to_string())
        );
    }
    Ok(trimmed)
}

/// Prüft nur die Form eines Sprach-Tags. `domain` kennt die Kataloge nicht; ein unbekanntes Tag
/// fällt beim Verwenden auf `de` zurück.
pub fn validate_language(language: Option<&str>) -> Result<Option<&str>, Error> {
    let Some(tag) = language else {
        return Ok(None);
    };
    let well_formed = (LANGUAGE_MIN_CHARS..=LANGUAGE_MAX_CHARS).contains(&tag.chars().count())
        && tag.starts_with(|c: char| c.is_ascii_alphabetic())
        && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if well_formed {
        Ok(Some(tag))
    } else {
        Err(field_error("language", "invalid"))
    }
}

fn field_error(field: &str, reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", reason)
}

async fn read_profile(ctx: &mut Context<'_>, lock: bool) -> Result<Profile, Error> {
    let person = ctx.principal().id().uuid();
    let row = if lock {
        sqlx::query!(
            "SELECT display_name, language FROM person WHERE id = $1 FOR UPDATE",
            person
        )
        .fetch_optional(ctx.db())
        .await?
        .map(|row| (row.display_name, row.language))
    } else {
        sqlx::query!(
            "SELECT display_name, language FROM person WHERE id = $1",
            person
        )
        .fetch_optional(ctx.db())
        .await?
        .map(|row| (row.display_name, row.language))
    };
    let (display_name, language) = row.ok_or_else(Error::not_found)?;
    Ok(Profile {
        display_name,
        language,
    })
}
