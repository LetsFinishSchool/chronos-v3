//! Bestätigung der Benachrichtigungsadresse (#329): `person.request_email_confirmation` und
//! `person.confirm_email`. Erst nach der Bestätigung gilt die Adresse für Benachrichtigungen.
//!
//! Das Token steht nur gehasht in `email_confirmation`. Im Klartext steckt es allein im Ereignis
//! `person.email_confirmation_requested` (als `secret_token`, das der Rahmen beim Verarbeiten
//! aus der Outbox entfernt) und danach in `notification.params` bis zum Versand.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chronos_core::schema::JsonSchema;
use chronos_core::{
    Change, Context, Error, ErrorCode, Event, Mode, Operation, PersonId, Scope, register_operation,
};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use super::targets::{NotificationTargets, targets_of};

/// Ereignis, das die Bestätigungsmail auslöst.
pub const CONFIRMATION_REQUESTED: &str = "person.email_confirmation_requested";

/// Wie viele Bestätigungen je Person und Stunde offen sein dürfen.
pub const MAX_OPEN_PER_HOUR: i64 = 5;

const TOKEN_BYTES: usize = 32;

/// Eine Bestätigung gilt 24 Stunden.
const VALIDITY_HOURS: i32 = 24;

fn error(field: &str, reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", reason)
}

pub(super) fn hash(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

fn new_token() -> Result<String, Error> {
    let mut bytes = [0; TOKEN_BYTES];
    getrandom::fill(&mut bytes).map_err(|_| Error::new(ErrorCode::Internal))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// Legt eine Bestätigung für die aktuelle, unbestätigte Adresse der Person an und meldet das
/// Ereignis für die Mail. `person.set_email` nutzt denselben Weg wie das erneute Senden.
pub(super) async fn request(ctx: &mut Context<'_>, person: PersonId) -> Result<(), Error> {
    // Die Sperre auf die Personenzeile serialisiert gleichzeitige Anfragen derselben Person,
    // sonst überschreiten zwei parallele die Grenze.
    let current = sqlx::query!(
        r#"SELECT notify_email AS "email?", (notify_email_confirmed_at IS NOT NULL) AS "confirmed!"
           FROM person WHERE id = $1 FOR UPDATE"#,
        person.uuid()
    )
    .fetch_one(ctx.db())
    .await?;
    let Some(email) = current.email else {
        return Err(error("email", "missing"));
    };
    if current.confirmed {
        return Err(error("email", "already_confirmed"));
    }
    let open = sqlx::query_scalar!(
        r#"SELECT count(*) AS "open!" FROM email_confirmation
           WHERE person = $1 AND used_at IS NULL AND created_at > now() - interval '1 hour'"#,
        person.uuid()
    )
    .fetch_one(ctx.db())
    .await?;
    if open >= MAX_OPEN_PER_HOUR {
        return Err(error("email", "rate_limited").with("max", MAX_OPEN_PER_HOUR.to_string()));
    }

    let token = new_token()?;
    let id = sqlx::query_scalar!(
        "INSERT INTO email_confirmation (person, email, token_hash, expires_at) \
         VALUES ($1, $2, $3, now() + make_interval(hours => $4)) RETURNING id",
        person.uuid(),
        email,
        &hash(&token)[..],
        VALIDITY_HOURS
    )
    .fetch_one(ctx.db())
    .await?;
    ctx.record_change(Change {
        bundle_id: None,
        action: "person.request_email_confirmation".to_owned(),
        object_kind: "person".to_owned(),
        object_id: person.uuid(),
        previous_state: None,
        new_state: Some(json!({ "changed": ["email_confirmation"] })),
    })?;
    ctx.emit(Event {
        name: CONFIRMATION_REQUESTED.to_owned(),
        payload: json!({ "id": person, "confirmation": id, "secret_token": token }),
    })?;
    Ok(())
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RequestEmailConfirmation {}

pub struct EmailConfirmationRequest;

impl Operation for EmailConfirmationRequest {
    type Params = RequestEmailConfirmation;
    type Output = NotificationTargets;
    const NAME: &'static str = "person.request_email_confirmation";
    const DESCRIPTION: &'static str = "Sends the confirmation mail for the unconfirmed notification address of the calling person again (a new link, valid for 24 hours; at most 5 open confirmations per person and hour). Without an address or with a confirmed one it is a `validation_error`. Emits `person.email_confirmation_requested`; the history never contains the token.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RequestEmailConfirmation) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        _: RequestEmailConfirmation,
    ) -> Result<NotificationTargets, Error> {
        let caller = ctx.principal().id();
        request(ctx, caller).await?;
        Ok(targets_of(ctx.db(), caller).await?)
    }
}
register_operation!(EmailConfirmationRequest);

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ConfirmEmail {
    /// Token from the link of the confirmation mail.
    pub token: String,
}

pub struct EmailConfirm;

impl Operation for EmailConfirm {
    type Params = ConfirmEmail;
    type Output = NotificationTargets;
    const NAME: &'static str = "person.confirm_email";
    const DESCRIPTION: &'static str = "Confirms the notification address with the token of the confirmation mail. A token that is unknown or belongs to another person is `not_found`; an expired or used token, or one for an address that was changed since, is a `validation_error` with the reason `expired`, `used` or `address_changed`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &ConfirmEmail) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: ConfirmEmail,
    ) -> Result<NotificationTargets, Error> {
        let caller = ctx.principal().id();
        // Gleiche Sperrreihenfolge wie `request`: erst die Person, dann die Bestätigung.
        let address = sqlx::query_scalar!(
            r#"SELECT notify_email AS "email?" FROM person WHERE id = $1 FOR UPDATE"#,
            caller.uuid()
        )
        .fetch_one(ctx.db())
        .await?;
        let found = sqlx::query!(
            r#"SELECT id, email, used_at IS NOT NULL AS "used!", expires_at <= now() AS "expired!"
               FROM email_confirmation WHERE token_hash = $1 AND person = $2 FOR UPDATE"#,
            &hash(&params.token)[..],
            caller.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;
        if found.used {
            return Err(error("token", "used"));
        }
        if found.expired {
            return Err(error("token", "expired"));
        }
        if address.as_deref() != Some(found.email.as_str()) {
            return Err(error("token", "address_changed"));
        }
        sqlx::query!(
            "UPDATE email_confirmation SET used_at = now() WHERE id = $1",
            found.id
        )
        .execute(ctx.db())
        .await?;
        sqlx::query!(
            "UPDATE person SET notify_email_confirmed_at = COALESCE(notify_email_confirmed_at, now()) \
             WHERE id = $1",
            caller.uuid()
        )
        .execute(ctx.db())
        .await?;
        ctx.record_change(Change {
            bundle_id: None,
            action: "person.confirm_email".to_owned(),
            object_kind: "person".to_owned(),
            object_id: caller.uuid(),
            previous_state: None,
            new_state: Some(json!({ "changed": ["email_confirmed"] })),
        })?;
        Ok(targets_of(ctx.db(), caller).await?)
    }
}
register_operation!(EmailConfirm);
