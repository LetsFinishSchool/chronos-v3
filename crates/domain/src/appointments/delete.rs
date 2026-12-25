//! Löschzustand für Termine (K-004): markiert einen einzelnen Termin ([`delete_appointment`])
//! oder alle Termine einiger Teams ([`delete_appointments_of_teams`]) als gelöscht, dazu die
//! Operation `appointment.delete`. Das Löschen mit dem Team leistet `team.delete`.

use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, Event, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::AppointmentId;
use crate::teams::{TeamId, lock_member_team};

/// Ergebnis von [`delete_appointment`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeletedAppointment {
    /// Kennung der Löschung, nur für diesen Termin.
    pub group_id: Uuid,
}

/// Markiert einen lebenden Termin mit einer neuen Gruppenkennung und der Zeit der Transaktion.
/// Ein bereits gelöschter oder unbekannter Termin bleibt unverändert (`None`).
pub async fn delete_appointment(
    connection: &mut PgConnection,
    id: AppointmentId,
) -> Result<Option<DeletedAppointment>, sqlx::Error> {
    let group_id = sqlx::query_scalar!(
        "UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() \
         WHERE id = $1 AND deleted_at IS NULL RETURNING deletion_group_id",
        id.uuid()
    )
    .fetch_optional(connection)
    .await?
    .flatten();
    Ok(group_id.map(|group_id| DeletedAppointment { group_id }))
}

/// Markiert alle lebenden Termine der Teams mit der übergebenen Gruppenkennung, damit sie
/// zusammen mit dem Team (dieselbe Kennung wie [`crate::teams::delete_team_tree`]) wieder
/// auftauchen können. Früher gelöschte Termine behalten ihre Gruppe.
pub async fn delete_appointments_of_teams(
    connection: &mut PgConnection,
    teams: &[TeamId],
    group_id: Uuid,
) -> Result<Vec<AppointmentId>, sqlx::Error> {
    let teams: Vec<Uuid> = teams.iter().map(|team| team.uuid()).collect();
    let ids = sqlx::query_scalar!(
        "UPDATE appointment SET deleted_at = now(), deletion_group_id = $2 \
         WHERE team_id = ANY($1) AND deleted_at IS NULL RETURNING id",
        &teams,
        group_id
    )
    .fetch_all(connection)
    .await?;
    Ok(ids.into_iter().map(AppointmentId::new).collect())
}

/// Gegenstück zu [`delete_appointments_of_teams`]: holt die Termine der Teams zurück, die
/// die Gruppenkennung der Löschung tragen. Einzeln früher gelöschte Termine (andere Gruppe)
/// bleiben gelöscht, der Status (auch `cancelled`) bleibt unverändert.
pub async fn restore_appointments_of_teams(
    connection: &mut PgConnection,
    teams: &[TeamId],
    group_id: Uuid,
) -> Result<Vec<AppointmentId>, sqlx::Error> {
    let teams: Vec<Uuid> = teams.iter().map(|team| team.uuid()).collect();
    let ids = sqlx::query_scalar!(
        "UPDATE appointment SET deleted_at = NULL, deletion_group_id = NULL \
         WHERE team_id = ANY($1) AND deletion_group_id = $2 AND deleted_at IS NOT NULL \
         RETURNING id",
        &teams,
        group_id
    )
    .fetch_all(connection)
    .await?;
    Ok(ids.into_iter().map(AppointmentId::new).collect())
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct DeleteAppointment {
    /// Identifier of the appointment to delete.
    pub id: AppointmentId,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AppointmentDeleted {
    pub id: AppointmentId,
    /// Title of the deleted appointment, for the confirmation message.
    pub title: String,
}

pub struct AppointmentDelete;

impl Operation for AppointmentDelete {
    type Params = DeleteAppointment;
    type Output = AppointmentDeleted;
    const NAME: &'static str = "appointment.delete";
    const DESCRIPTION: &'static str = "Deletes a planned or cancelled appointment (soft delete, restorable for 30 days). Members of the team may delete; non-members, unknown identifiers, appointments of deleted teams and already deleted appointments all get the same `not_found`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &DeleteAppointment) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: DeleteAppointment,
    ) -> Result<AppointmentDeleted, Error> {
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
        // Erst das Team, dann der Termin, wie in `cancel` und `update`.
        lock_member_team(ctx.db(), caller, team_id)
            .await?
            .ok_or_else(Error::not_found)?;
        let title = sqlx::query_scalar!(
            "SELECT title FROM appointment WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;

        let deleted = delete_appointment(ctx.db(), id)
            .await?
            .ok_or_else(Error::not_found)?;
        ctx.record_change(Change {
            bundle_id: Some(deleted.group_id),
            action: "appointment.delete".to_owned(),
            object_kind: "appointment".to_owned(),
            object_id: id.uuid(),
            previous_state: Some(json!({ "title": title })),
            new_state: None,
        })?;
        // Niemand wird benachrichtigt, das Ereignis hat keinen Verbraucher (PO 2026-12-17).
        ctx.emit(Event {
            name: "appointment.deleted".to_owned(),
            payload: json!({
                "id": id,
                "team_id": team_id,
                "deletion_group_id": deleted.group_id,
            }),
        })?;
        Ok(AppointmentDeleted { id, title })
    }
}
register_operation!(AppointmentDelete);
