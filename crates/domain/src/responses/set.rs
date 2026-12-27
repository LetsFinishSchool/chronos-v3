//! Operation `response.set`: die handelnde Person sagt zu einem Termin ihres Teams zu oder ab
//! und ändert die Antwort bis zum Beginn (M-003). Mitglied des Teams ist, wer dort eine eigene
//! Zeile hat (M-002). Transaktion, Verlauf und Outbox trägt der Rahmen.

use chronos_core::schema::JsonSchema;
use chronos_core::{
    Change, Context, Error, ErrorCode, Event, Mode, Operation, Scope, register_operation,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{ResponseStatus, upsert_response};
use crate::appointments::{AppointmentId, may_access};
use crate::teams::TeamId;

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct SetResponse {
    /// Identifier of the appointment to respond to.
    pub appointment_id: AppointmentId,
    /// `accepted` or `declined`. A response cannot be set back to open.
    pub status: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ResponseSet {
    pub appointment_id: AppointmentId,
    pub status: ResponseStatus,
}

pub struct ResponseSetOperation;

impl Operation for ResponseSetOperation {
    type Params = SetResponse;
    type Output = ResponseSet;
    const NAME: &'static str = "response.set";
    const DESCRIPTION: &'static str = "Sets or changes the caller's own response (`accepted` or `declined`) to an appointment the caller may see: of a team the caller is a member of, one the caller has access to after taking over answers from a guest link, or, for guests, the one appointment their link is for or an appointment of the team they are a guest member of. Possible until the appointment starts. Appointments without an end (deadlines), cancelled and started appointments refuse a response with `validation_error` on `appointment`. Everyone else, unknown identifiers and appointments of deleted teams all get the same `not_found`. Setting the same status again changes nothing.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &SetResponse) -> Scope {
        Scope::Participant
    }

    async fn run(ctx: &mut Context<'_>, params: SetResponse) -> Result<ResponseSet, Error> {
        let principal = ctx.principal();
        let caller = principal.id();
        let id = params.appointment_id;
        let team_id = sqlx::query_scalar!(
            "SELECT team_id FROM appointment WHERE id = $1 AND deleted_at IS NULL",
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .map(TeamId::new)
        .ok_or_else(Error::not_found)?;
        if !may_access(ctx.db(), &principal, id).await? {
            return Err(Error::not_found());
        }
        // Erst das Team, dann der Termin, wie in `cancel` und `delete`: Absagen und Löschen
        // warten auf diese geteilte Sperre. Der Zugriff wird danach noch einmal geprüft, damit
        // ein gleichzeitiger Widerruf des Links oder Löschen des Teams nicht durchrutscht.
        let locked = sqlx::query_scalar!(
            "SELECT id FROM team WHERE id = $1 AND deleted_at IS NULL FOR SHARE OF team",
            team_id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?;
        if locked.is_none() || !may_access(ctx.db(), &principal, id).await? {
            return Err(Error::not_found());
        }
        let status = parse_status(&params.status)?;
        let appointment = sqlx::query!(
            r#"SELECT kind, status, starts_at <= now() AS "started!"
               FROM appointment WHERE id = $1 AND deleted_at IS NULL FOR SHARE"#,
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;
        if appointment.kind == "deadline" {
            return Err(invalid("no_response"));
        }
        if appointment.status == "cancelled" {
            return Err(invalid("cancelled"));
        }
        if appointment.started {
            return Err(invalid("started"));
        }

        // Eine vorhandene Zeile wird gesperrt, damit zwei gleichzeitige Änderungen derselben Person
        // den Vorher-Status nicht beide als gleich lesen. Fehlt die Zeile noch, sperrt das nichts:
        // Zwei parallele Erstantworten schreiben dann beide Verlauf und Ereignis.
        let previous = sqlx::query_scalar!(
            "SELECT status FROM response WHERE appointment_id = $1 AND person_id = $2 FOR UPDATE",
            id.uuid(),
            caller.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .map(|value| ResponseStatus::from_db(&value))
        .transpose()?;

        if previous != Some(status) {
            upsert_response(ctx.db(), id, caller, status).await?;
            ctx.record_change(Change {
                bundle_id: None,
                action: history_action(status).to_owned(),
                object_kind: "response".to_owned(),
                object_id: id.uuid(),
                previous_state: previous.map(|previous| json!({ "status": previous })),
                new_state: Some(json!({ "status": status })),
            })?;
            ctx.emit(Event {
                name: "response.set".to_owned(),
                payload: json!({
                    "appointment_id": id,
                    "team_id": team_id,
                    "person_id": caller.uuid(),
                    "status": status,
                    "previous_status": previous,
                }),
            })?;
        }
        Ok(ResponseSet {
            appointment_id: id,
            status,
        })
    }
}
register_operation!(ResponseSetOperation);

/// Der Aktionsname trägt den Wert, damit der Verlauf ohne Spalte für Zustände auskommt (K-004).
/// Das Ereignis heißt weiterhin `response.set`.
const fn history_action(status: ResponseStatus) -> &'static str {
    match status {
        ResponseStatus::Accepted => "response.accepted",
        ResponseStatus::Declined => "response.declined",
    }
}

fn parse_status(value: &str) -> Result<ResponseStatus, Error> {
    match value {
        "accepted" => Ok(ResponseStatus::Accepted),
        "declined" => Ok(ResponseStatus::Declined),
        _ => Err(Error::new(ErrorCode::ValidationError)
            .with("field", "status")
            .with("reason", "unknown")),
    }
}

fn invalid(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "appointment")
        .with("reason", reason)
}
