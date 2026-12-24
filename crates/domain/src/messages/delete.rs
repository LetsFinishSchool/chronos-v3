//! Operation `message.delete`: Die Autorin oder der Autor entfernt den Text der eigenen
//! Nachricht, der Platzhalter bleibt an der Stelle.

use chronos_core::schema::JsonSchema;
use chronos_core::{
    Change, Context, Error, ErrorCode, Event, Mode, Operation, Scope, register_operation,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{MessageId, MessageKind};
use crate::teams::{TeamId, lock_member_team_shared};

/// Parameters of `message.delete`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct DeleteMessage {
    /// Identifier of the message to delete.
    pub message_id: MessageId,
}

/// Result of `message.delete`.
#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MessageDeleted {
    /// Identifier of the deleted message.
    pub id: MessageId,
}

pub struct MessageDelete;

impl Operation for MessageDelete {
    type Params = DeleteMessage;
    type Output = MessageDeleted;
    const NAME: &'static str = "message.delete";
    const DESCRIPTION: &'static str = "Deletes the text of the caller's own message; the message stays in place as a placeholder (`deleted`, no `body`). Allowed even after the appointment has ended or been cancelled. Repeating it changes nothing and gives the same result. Only members of the team (directly or through a sub-team) may delete; non-members, unknown identifiers, messages of others, deleted appointments and appointments of deleted teams all get the same `not_found`. A system message cannot be deleted (`validation_error`, `field = message`, `reason = system`).";
    const MODE: Mode = Mode::Write;

    fn scope(_: &DeleteMessage) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: DeleteMessage) -> Result<MessageDeleted, Error> {
        let caller = ctx.principal().id();
        let id = params.message_id;
        let (appointment_id, team_id) = appointment_of(ctx.db(), id)
            .await?
            .ok_or_else(Error::not_found)?;
        // Erst das Team, dann die Nachricht, wie in den Terminoperationen: Löschen des Teams
        // oder des Termins wartet auf diese Sperre.
        if !lock_member_team_shared(ctx.db(), caller, team_id).await? {
            return Err(Error::not_found());
        }
        let message = sqlx::query!(
            r#"SELECT message.kind, message.author_id, message.deleted_at IS NOT NULL AS "deleted!"
               FROM message JOIN appointment ON appointment.id = message.appointment_id
               WHERE message.id = $1 AND appointment.deleted_at IS NULL
               FOR UPDATE OF message"#,
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;
        if MessageKind::from_db(&message.kind)? == MessageKind::System {
            return Err(Error::new(ErrorCode::ValidationError)
                .with("field", "message")
                .with("reason", "system"));
        }
        if message.author_id != caller.uuid() {
            return Err(Error::not_found());
        }
        if message.deleted {
            return Ok(MessageDeleted { id });
        }

        sqlx::query!(
            "UPDATE message SET body = NULL, deleted_at = now() WHERE id = $1",
            id.uuid()
        )
        .execute(ctx.db())
        .await?;
        // Weder Verlauf noch Ereignis tragen den Text: Er soll nach dem Löschen nirgends
        // mehr stehen (Datenschutz).
        ctx.record_change(Change {
            action: "message.delete".to_owned(),
            object_kind: "message".to_owned(),
            object_id: id.uuid(),
            previous_state: None,
            new_state: None,
        })?;
        // Niemand wird benachrichtigt, das Ereignis hat keinen Verbraucher.
        ctx.emit(Event {
            name: "message.deleted".to_owned(),
            payload: json!({ "id": id, "appointment_id": appointment_id }),
        })?;
        Ok(MessageDeleted { id })
    }
}
register_operation!(MessageDelete);

/// Termin und Team einer Nachricht, solange der Termin lebt.
async fn appointment_of(
    connection: &mut PgConnection,
    id: MessageId,
) -> Result<Option<(Uuid, TeamId)>, sqlx::Error> {
    Ok(sqlx::query!(
        "SELECT appointment.id, appointment.team_id FROM message \
         JOIN appointment ON appointment.id = message.appointment_id \
         WHERE message.id = $1 AND appointment.deleted_at IS NULL",
        id.uuid()
    )
    .fetch_optional(connection)
    .await?
    .map(|row| (row.id, TeamId::new(row.team_id))))
}
