//! Planer und Zustellziel der Bestätigungsmail (#329).
//!
//! Die Mail geht als Ausnahme von der Regel „nur bestätigte Adresse“ an die noch unbestätigte
//! Adresse, denn nur so lässt sie sich bestätigen (`ChannelPolicy::UnconfirmedEmail`). Push und
//! Rückfall gibt es für diese Art nicht.

use chronos_core::{Error, ErrorCode, OutboxEvent, PersonId};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::confirmation::CONFIRMATION_REQUESTED;
use crate::notifications::{ChannelPolicy, NotificationId, Planned, Planner};
use crate::register_planner;

/// Seite des Frontends (#332); das Token steht im Fragment, damit es nicht in Server-Logs landet.
const CONFIRMATION_PAGE: &str = "/profil/email-bestaetigen";

/// Name des Parameters mit dem Link, der das Token im Klartext enthält.
const LINK_PARAM: &str = "url";

pub struct ConfirmationPlanner;

impl Planner for ConfirmationPlanner {
    const EVENT: &'static str = CONFIRMATION_REQUESTED;
    const POLICY: ChannelPolicy = ChannelPolicy::UnconfirmedEmail;

    async fn plan(_: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        // Ohne Token wurde das Ereignis schon verarbeitet; die Zeile existiert dann bereits.
        let Some(token) = event.payload["secret_token"].as_str() else {
            return Ok(Vec::new());
        };
        let recipient = event.payload["id"]
            .as_str()
            .and_then(|id| id.parse().ok())
            .map(PersonId::new)
            .ok_or_else(|| Error::new(ErrorCode::Internal))?;
        Ok(vec![Planned {
            recipient,
            params: json!({
                "confirmation": event.payload["confirmation"],
                LINK_PARAM: format!("{CONFIRMATION_PAGE}#token={token}"),
            }),
        }])
    }
}
register_planner!(ConfirmationPlanner);

/// Parameter ohne den Link, für Zeilen, die nie versandt werden.
pub(crate) fn without_confirmation_link(params: &Value) -> Value {
    let mut params = params.clone();
    if let Some(object) = params.as_object_mut() {
        object.remove(LINK_PARAM);
    }
    params
}

/// Überschreibt den Link mit dem Token, sobald die Zustellung endgültig ist. Gilt nur für die
/// Bestätigungsmail.
pub(crate) async fn scrub_link(
    connection: &mut PgConnection,
    id: NotificationId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE notification SET params = params - $3::text WHERE id = $1 AND kind = $2",
        id.get(),
        CONFIRMATION_REQUESTED,
        LINK_PARAM
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// Die unbestätigte Adresse der Person, aber nur, solange die Bestätigung offen ist und noch zu
/// ihr gehört. Sonst gäbe es ein totes Token an eine neue Adresse.
pub(crate) async fn pending_address(
    connection: &mut PgConnection,
    recipient: PersonId,
    params: &Value,
) -> Result<Option<String>, sqlx::Error> {
    let Some(confirmation) = params["confirmation"]
        .as_str()
        .and_then(|id| Uuid::parse_str(id).ok())
    else {
        return Ok(None);
    };
    sqlx::query_scalar!(
        r#"SELECT p.notify_email AS "email!" FROM email_confirmation c
           JOIN person p ON p.id = c.person AND p.notify_email = c.email
           WHERE c.id = $1 AND c.person = $2 AND c.used_at IS NULL
             AND p.notify_email_confirmed_at IS NULL"#,
        confirmation,
        recipient.uuid()
    )
    .fetch_optional(connection)
    .await
}
