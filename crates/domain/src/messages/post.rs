//! Operation `message.post`: Mitglieder schreiben eine Nachricht an einem geplanten, noch nicht
//! vorbeigegangenen Termin ihres Teams. Mitglied des Teams ist, wer dort oder in einem Unter-Team
//! Mitglied ist (M-002). Transaktion, Verlauf und Outbox trägt der Rahmen.

use chronos_core::register_operation;
use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, ErrorCode, Event, Mode, Operation, Scope};
use serde::Deserialize;
use serde_json::json;
use std::collections::{HashMap, HashSet};

use super::list::entry;
use super::{MessageEntry, NewMessage, insert_message, validate_body};
use crate::appointments::AppointmentId;
use crate::teams::{TeamId, lock_member_team_shared};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PostMessage {
    /// Identifier of the appointment to write to.
    pub appointment_id: AppointmentId,
    /// Plain text, 1 to 2000 characters after trimming. Line breaks are kept, markup is not
    /// interpreted.
    pub body: String,
}

pub struct MessagePost;

impl Operation for MessagePost {
    type Params = PostMessage;
    type Output = MessageEntry;
    const NAME: &'static str = "message.post";
    const DESCRIPTION: &'static str = "Posts a message to a planned appointment that has not ended yet. Members of the team (directly or through a sub-team) may write; non-members, unknown identifiers, deleted appointments and appointments of deleted teams all get the same `not_found`. Cancelled and ended appointments (end, or start for a deadline, is in the past) refuse with `validation_error` on `appointment` (`cancelled` or `ended`). The text is trimmed and must have 1 to 2000 characters, otherwise `validation_error` on `body` (`empty` or `too_long`). Returns the created message; the history and the event `message.posted` do not contain the text.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &PostMessage) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: PostMessage) -> Result<MessageEntry, Error> {
        let caller = ctx.principal().id();
        let id = params.appointment_id;
        let team_id = sqlx::query_scalar!(
            "SELECT team_id FROM appointment WHERE id = $1 AND deleted_at IS NULL",
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .map(TeamId::new)
        .ok_or_else(Error::not_found)?;
        // Erst das Team, dann der Termin, wie bei `response.set`: Absagen und Löschen warten auf
        // diese geteilte Sperre, und die Prüfung unten sieht danach ihr Ergebnis.
        if !lock_member_team_shared(ctx.db(), caller, team_id).await? {
            return Err(Error::not_found());
        }
        let appointment = sqlx::query!(
            r#"SELECT status, COALESCE(ends_at, starts_at) < now() AS "ended!"
               FROM appointment WHERE id = $1 AND deleted_at IS NULL FOR SHARE"#,
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;
        if appointment.status == "cancelled" {
            return Err(invalid("cancelled"));
        }
        if appointment.ended {
            return Err(invalid("ended"));
        }
        let body = validate_body(&params.body)?;

        let message = insert_message(
            ctx.db(),
            &NewMessage::User {
                appointment_id: id,
                author_id: caller,
                body: body.to_owned(),
            },
        )
        .await?
        .ok_or(sqlx::Error::RowNotFound)?;
        let display_name = sqlx::query_scalar!(
            "SELECT display_name FROM person WHERE id = $1",
            caller.uuid()
        )
        .fetch_one(ctx.db())
        .await?;

        // Weder Verlauf noch Ereignis tragen den Text: Die Empfänger leitet der Planer beim
        // Planen ab (K-003), und der Verlauf bleibt datensparsam.
        ctx.record_change(Change {
            bundle_id: None,
            action: "message.post".to_owned(),
            object_kind: "message".to_owned(),
            object_id: message.id.uuid(),
            previous_state: None,
            new_state: Some(json!({ "appointment_id": id })),
        })?;
        ctx.emit(Event {
            name: "message.posted".to_owned(),
            payload: json!({ "id": message.id, "appointment_id": id, "team_id": team_id }),
        })?;
        let names = HashMap::from([(caller.uuid(), display_name)]);
        // Die eigene Nachricht lässt sich nicht melden, die neue also auch nicht gemeldet sein.
        Ok(entry(message, caller.uuid(), &names, &HashSet::new()))
    }
}
register_operation!(MessagePost);

fn invalid(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "appointment")
        .with("reason", reason)
}
