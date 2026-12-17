//! Löschzustand für Termine (K-004): markiert einen einzelnen Termin ([`delete_appointment`])
//! oder alle Termine einiger Teams ([`delete_appointments_of_teams`]) als gelöscht. Die
//! Operationen darauf (`appointment.delete`, Löschen mit dem Team) folgen in eigenen Tasks.

use sqlx::PgConnection;
use uuid::Uuid;

use super::AppointmentId;
use crate::teams::TeamId;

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
