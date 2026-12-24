//! Operation `appointment.cancel`: sagt einen geplanten Termin ab (M-003, geplant → abgesagt).
//! Mitglied des Teams ist, wer dort oder in einem Unter-Team Mitglied ist (M-002). Transaktion,
//! Verlauf und Outbox trägt der Rahmen.

use chronos_core::register_operation;
use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, Event, Mode, Operation, Scope};
use serde::Deserialize;
use serde_json::json;

use super::entry::get_row;
use super::{AppointmentDetail, AppointmentId};
use crate::teams::{TeamId, lock_member_team};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CancelAppointment {
    /// Identifier of the appointment to cancel.
    pub id: AppointmentId,
}

pub struct AppointmentCancel;

impl Operation for AppointmentCancel {
    type Params = CancelAppointment;
    type Output = AppointmentDetail;
    const NAME: &'static str = "appointment.cancel";
    const DESCRIPTION: &'static str = "Cancels a planned appointment, meeting or deadline. Members of the team (directly or through a sub-team) may cancel; non-members, unknown identifiers and appointments of deleted teams all get the same `not_found`. Cancelling an appointment that is already cancelled returns it unchanged.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &CancelAppointment) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: CancelAppointment,
    ) -> Result<AppointmentDetail, Error> {
        let caller = ctx.principal().id();
        let id = params.id;
        let team_id = sqlx::query_scalar!(
            "SELECT team_id FROM appointment WHERE id = $1 AND deleted_at IS NULL",
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .map(TeamId::new)
        .ok_or_else(Error::not_found)?;
        // Erst das Team, dann der Termin: Dieselbe Reihenfolge nutzen die Operationen, die ein
        // Team ändern, damit sich keine zwei gegenseitig aussperren.
        lock_member_team(ctx.db(), caller, team_id)
            .await?
            .ok_or_else(Error::not_found)?;
        let status = sqlx::query_scalar!(
            "SELECT status FROM appointment WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;

        if status != "cancelled" {
            sqlx::query!(
                "UPDATE appointment SET status = 'cancelled' WHERE id = $1",
                id.uuid()
            )
            .execute(ctx.db())
            .await?;
            ctx.record_change(Change {
                bundle_id: None,
                action: "appointment.cancel".to_owned(),
                object_kind: "appointment".to_owned(),
                object_id: id.uuid(),
                previous_state: Some(json!({ "status": status })),
                new_state: Some(json!({ "status": "cancelled" })),
            })?;
            ctx.emit(Event {
                name: "appointment.cancelled".to_owned(),
                payload: json!({ "id": id, "team_id": team_id }),
            })?;
        }

        let caller = ctx.principal().id();
        let (appointment, description) = get_row(ctx.db(), caller, id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)?
            .into_entry()?;
        Ok(AppointmentDetail {
            appointment,
            description: description.unwrap_or_default(),
        })
    }
}
register_operation!(AppointmentCancel);
