//! Operation `appointment.restore`: stellt einen einzeln gelöschten Termin wieder her (K-004,
//! K-008). Ein Termin, der mit seinem Team gelöscht wurde, kommt nur mit dem Team zurück.

use chronos_core::register_operation;
use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, Event, Mode, Operation, Scope};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::AppointmentId;
use crate::teams::{DELETION_RETENTION_DAYS, TeamId, lock_member_team};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RestoreAppointment {
    /// Identifier of the deleted appointment to restore.
    pub id: AppointmentId,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AppointmentRestored {
    pub id: AppointmentId,
    /// Title of the restored appointment, for the confirmation message.
    pub title: String,
}

pub struct AppointmentRestore;

impl Operation for AppointmentRestore {
    type Params = RestoreAppointment;
    type Output = AppointmentRestored;
    const NAME: &'static str = "appointment.restore";
    const DESCRIPTION: &'static str = "Restores a deleted appointment within 30 days of its deletion, with its status and all answers unchanged. Members of the team (directly or through a sub-team) may restore; non-members, unknown identifiers, appointments that are not deleted, appointments whose retention period is over and appointments of deleted teams (they only return together with their team) all get the same `not_found`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RestoreAppointment) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: RestoreAppointment,
    ) -> Result<AppointmentRestored, Error> {
        let caller = ctx.principal().id();
        let id = params.id;
        let team_id = sqlx::query_scalar!(
            "SELECT team_id FROM appointment \
             WHERE id = $1 AND deleted_at >= now() - make_interval(days => $2)",
            id.uuid(),
            DELETION_RETENTION_DAYS
        )
        .fetch_optional(ctx.db())
        .await?
        .map(TeamId::new)
        .ok_or_else(Error::not_found)?;
        // Erst das Team, dann der Termin, wie in `delete`. Ein gelöschtes Team ergibt hier
        // `not_found`: Der Termin kommt nur mit ihm zurück.
        lock_member_team(ctx.db(), caller, team_id)
            .await?
            .ok_or_else(Error::not_found)?;
        let row = sqlx::query!(
            "SELECT title, deletion_group_id FROM appointment \
             WHERE id = $1 AND deleted_at >= now() - make_interval(days => $2) FOR UPDATE",
            id.uuid(),
            DELETION_RETENTION_DAYS
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;
        let group_id = row.deletion_group_id.ok_or(sqlx::Error::RowNotFound)?;

        sqlx::query!(
            "UPDATE appointment SET deleted_at = NULL, deletion_group_id = NULL WHERE id = $1",
            id.uuid()
        )
        .execute(ctx.db())
        .await?;
        ctx.record_change(Change {
            bundle_id: Some(group_id),
            action: "appointment.restore".to_owned(),
            object_kind: "appointment".to_owned(),
            object_id: id.uuid(),
            previous_state: None,
            new_state: Some(json!({ "title": row.title })),
        })?;
        // Niemand wird benachrichtigt, das Ereignis hat keinen Verbraucher (PO 2026-12-23).
        ctx.emit(Event {
            name: "appointment.restored".to_owned(),
            payload: json!({
                "id": id,
                "team_id": team_id,
                "deletion_group_id": group_id,
            }),
        })?;
        Ok(AppointmentRestored {
            id,
            title: row.title,
        })
    }
}
register_operation!(AppointmentRestore);
