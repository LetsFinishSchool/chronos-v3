//! Operation `message.report`: Eine Person meldet die Nutzernachricht eines anderen Mitglieds
//! mit kurzer Begründung. Die Meldung hält den Text zum Zeitpunkt der Meldung fest; sie löst
//! weder Ereignis noch Benachrichtigung aus und blendet nichts aus (PO 2026-12-23).

use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, ErrorCode, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::MessageId;
use crate::teams::{TeamId, lock_member_team_shared};

/// Höchstlänge der Begründung in Unicode-Zeichen; dieselbe Grenze erzwingt die Datenbank.
pub const REASON_MAX_CHARS: usize = 500;

/// Parameters of `message.report`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ReportMessage {
    /// Identifier of the message to report.
    pub message_id: MessageId,
    /// Short reason, 1 to 500 characters after trimming.
    pub reason: String,
}

/// Result of `message.report`.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MessageReported {
    /// Always `true`: the message is reported by the caller.
    pub reported: bool,
    /// `true` if the caller had reported the message before; nothing changed then.
    pub already_reported: bool,
}

pub struct MessageReport;

impl Operation for MessageReport {
    type Params = ReportMessage;
    type Output = MessageReported;
    const NAME: &'static str = "message.report";
    const DESCRIPTION: &'static str = "Reports a user message of an appointment of a team the caller is a member of (directly or through a sub-team), with a short reason of 1 to 500 characters. A copy of the text is kept with the report. Possible after the appointment ended or was cancelled. System messages, deleted messages and the caller's own messages are refused with `validation_error` on `message` (`reason` `system`, `deleted` or `own`). Non-members, unknown identifiers and messages of deleted appointments or teams all get the same `not_found`. Reporting again changes nothing and answers `already_reported`. No notification and no event; the message stays visible.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &ReportMessage) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: ReportMessage) -> Result<MessageReported, Error> {
        let caller = ctx.principal().id();
        let id = params.message_id;
        let team = sqlx::query_scalar!(
            r#"SELECT a.team_id
               FROM message m
               JOIN appointment a ON a.id = m.appointment_id
               WHERE m.id = $1 AND a.deleted_at IS NULL"#,
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .map(TeamId::new)
        .ok_or_else(Error::not_found)?;
        // Die geteilte Sperre auf das Team lässt ein gleichzeitiges `team.delete` warten; die
        // Prüfung danach sieht dessen Ergebnis, es entsteht keine Meldung zu einem gelöschten Termin.
        if !lock_member_team_shared(ctx.db(), caller, team).await? {
            return Err(Error::not_found());
        }
        // Zeilensperre, damit die Textkopie zu dem Stand gehört, den die Regeln prüfen.
        let message = sqlx::query!(
            r#"SELECT m.kind, m.author_id, m.body, m.deleted_at IS NOT NULL AS "deleted!"
               FROM message m
               JOIN appointment a ON a.id = m.appointment_id
               WHERE m.id = $1 AND a.deleted_at IS NULL
               FOR SHARE OF m"#,
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;

        if message.kind != "user" {
            return Err(refused("system"));
        }
        let Some(body) = message.body.filter(|_| !message.deleted) else {
            return Err(refused("deleted"));
        };
        if message.author_id == caller.uuid() {
            return Err(refused("own"));
        }
        let reason = validate_reason(&params.reason)?;

        let inserted = sqlx::query_scalar!(
            "INSERT INTO message_report (message_id, reporter_id, reason, body_copy) \
             VALUES ($1, $2, $3, $4) \
             ON CONFLICT (message_id, reporter_id) DO NOTHING RETURNING id",
            id.uuid(),
            caller.uuid(),
            reason,
            body,
        )
        .fetch_optional(ctx.db())
        .await?;
        if inserted.is_some() {
            ctx.record_change(Change {
                action: "message.report".to_owned(),
                object_kind: "message".to_owned(),
                object_id: id.uuid(),
                bundle_id: None,
                previous_state: None,
                new_state: Some(json!({ "reported": true })),
            })?;
        }
        Ok(MessageReported {
            reported: true,
            already_reported: inserted.is_none(),
        })
    }
}
register_operation!(MessageReport);

/// Trimmt die Begründung und prüft ihre Länge in Unicode-Zeichen wie `char_length`.
pub fn validate_reason(reason: &str) -> Result<&str, Error> {
    let trimmed = reason.trim();
    if trimmed.is_empty() {
        return Err(reason_error("empty"));
    }
    if trimmed.chars().count() > REASON_MAX_CHARS {
        return Err(reason_error("too_long").with("max", REASON_MAX_CHARS.to_string()));
    }
    Ok(trimmed)
}

fn reason_error(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "reason")
        .with("reason", reason)
}

fn refused(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "message")
        .with("reason", reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reason_is_trimmed_and_must_not_be_empty() {
        assert_eq!(validate_reason("  Spam \n").unwrap(), "Spam");
        for reason in ["", " \t\n "] {
            let error = validate_reason(reason).unwrap_err();
            assert_eq!(error.params["field"], "reason");
            assert_eq!(error.params["reason"], "empty");
        }
    }

    #[test]
    fn reason_limit_counts_characters() {
        for unit in ["a", "ä", "😀"] {
            assert!(validate_reason(&unit.repeat(REASON_MAX_CHARS)).is_ok());
            let error = validate_reason(&unit.repeat(REASON_MAX_CHARS + 1)).unwrap_err();
            assert_eq!(error.params["reason"], "too_long");
            assert_eq!(error.params["max"], "500");
        }
    }
}
