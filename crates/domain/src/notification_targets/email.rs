//! Operationen `person.set_email` und `person.clear_email`. Die Adresse ist unbestätigt, bis die
//! Person sie bestätigt (`confirmation.rs`); jede Änderung setzt die Bestätigung zurück und
//! löst die Bestätigungsmail aus.

use chronos_core::schema::JsonSchema;
use chronos_core::{
    Change, Context, Error, ErrorCode, Event, Mode, Operation, PersonId, Scope, register_operation,
};
use serde::Deserialize;
use serde_json::json;

use super::targets::{NotificationTargets, targets_of};

/// Höchstlänge einer Adresse in Unicode-Zeichen (RFC 5321); dieselbe Grenze erzwingt die
/// Datenbank.
pub const EMAIL_MAX_CHARS: usize = 254;

/// Prüft eine Adresse und gibt sie getrimmt zurück: nicht leer, höchstens
/// [`EMAIL_MAX_CHARS`] Zeichen, ohne Leer- und Steuerzeichen, genau ein `@` mit Text davor und danach. Ob die Adresse
/// zustellbar ist, zeigt erst die Bestätigung.
pub fn validate_email(email: &str) -> Result<&str, Error> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Err(email_error("empty"));
    }
    if trimmed.chars().count() > EMAIL_MAX_CHARS {
        return Err(email_error("too_long").with("max", EMAIL_MAX_CHARS.to_string()));
    }
    // Whitespace und Steuerzeichen im Innern könnten beim Versand Kopfzeilen einschleusen.
    if trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(email_error("invalid"));
    }
    match trimmed.split_once('@') {
        Some((local, domain))
            if !local.is_empty() && !domain.is_empty() && !domain.contains('@') =>
        {
            Ok(trimmed)
        }
        _ => Err(email_error("invalid")),
    }
}

fn email_error(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "email")
        .with("reason", reason)
}

/// Setzt die Adresse von `person`, setzt die Bestätigung zurück und fordert die Bestätigungsmail
/// an. Gemeinsam für `person.set_email` und `guest.set_email`; `action` ist der Name im Verlauf.
pub(super) async fn set(
    ctx: &mut Context<'_>,
    person: PersonId,
    action: &str,
    address: &str,
) -> Result<NotificationTargets, Error> {
    let email = validate_email(address)?;
    sqlx::query!(
        "UPDATE person SET notify_email = $1, notify_email_confirmed_at = NULL WHERE id = $2",
        email,
        person.uuid()
    )
    .execute(ctx.db())
    .await?;
    ctx.record_change(Change {
        bundle_id: None,
        action: action.to_owned(),
        object_kind: "person".to_owned(),
        object_id: person.uuid(),
        previous_state: None,
        new_state: Some(json!({ "changed": ["email"] })),
    })?;
    // Ohne Adresse: der Verbraucher liest sie aus `person`, die Outbox bleibt frei davon.
    ctx.emit(Event {
        name: "person.email_changed".to_owned(),
        payload: json!({ "id": person }),
    })?;
    super::confirmation::request(ctx, person).await?;
    Ok(targets_of(ctx.db(), person).await?)
}

/// Entfernt Adresse und Bestätigung von `person`; ohne Adresse weder Verlauf noch Änderung.
pub(super) async fn clear(
    ctx: &mut Context<'_>,
    person: PersonId,
    action: &str,
) -> Result<NotificationTargets, Error> {
    let cleared = sqlx::query!(
        "UPDATE person SET notify_email = NULL, notify_email_confirmed_at = NULL \
         WHERE id = $1 AND notify_email IS NOT NULL",
        person.uuid()
    )
    .execute(ctx.db())
    .await?
    .rows_affected();
    if cleared > 0 {
        ctx.record_change(Change {
            bundle_id: None,
            action: action.to_owned(),
            object_kind: "person".to_owned(),
            object_id: person.uuid(),
            previous_state: None,
            new_state: Some(json!({ "changed": ["email"] })),
        })?;
    }
    Ok(targets_of(ctx.db(), person).await?)
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct SetEmail {
    /// Address for notifications, at most 254 characters after trimming, exactly one `@`.
    pub email: String,
}

pub struct EmailSet;

impl Operation for EmailSet {
    type Params = SetEmail;
    type Output = NotificationTargets;
    const NAME: &'static str = "person.set_email";
    const DESCRIPTION: &'static str = "Sets the notification address of the calling person and resets its confirmation, even if the address stays the same. Emits `person.email_changed` and requests the confirmation mail like `person.request_email_confirmation`, so it fails with `validation_error` (reason `rate_limited`) when 5 confirmations are already open within the hour and then changes nothing. The history never contains the address.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &SetEmail) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: SetEmail) -> Result<NotificationTargets, Error> {
        let caller = ctx.principal().id();
        set(ctx, caller, "person.set_email", &params.email).await
    }
}
register_operation!(EmailSet);

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ClearEmail {}

pub struct EmailClear;

impl Operation for EmailClear {
    type Params = ClearEmail;
    type Output = NotificationTargets;
    const NAME: &'static str = "person.clear_email";
    const DESCRIPTION: &'static str = "Removes the notification address and its confirmation of the calling person; a no-op without an address.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &ClearEmail) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, _: ClearEmail) -> Result<NotificationTargets, Error> {
        let caller = ctx.principal().id();
        clear(ctx, caller, "person.clear_email").await
    }
}
register_operation!(EmailClear);
