//! Termin-Zugang einer Person (#531): Ein Konto hat Zugang zu genau einem Termin, ohne Mitglied
//! des Teams zu sein. Der Zugang hängt an der Person, nicht an einer Gast-Identität: Er entsteht
//! in `guest.claim` (#463), auch für ein Konto, das nie als Gast geantwortet hat. Der Zugang erlaubt das Lesen der Terminseite und das
//! Setzen der eigenen Antwort, nichts am Termin selbst und nichts am Team.
//!
//! Er gilt wie der Termin-Gastlink bis Terminende plus [`LINK_LIFETIME_DAYS`] und nur für einen
//! lebenden Termin in einem lebenden Team. Ein Termin ohne Ende hat keinen Zugang.

use chronos_core::PersonId;
use chronos_core::invite_links::LINK_LIFETIME_DAYS;
use sqlx::PgConnection;

use super::AppointmentId;
use crate::teams::TeamId;

/// Gibt der Person Zugang zum Termin. Wiederholen ändert nichts. Nur `guest.claim` ruft das
/// auf; es gibt keine öffentliche Operation dafür.
pub async fn grant_appointment_access(
    connection: &mut PgConnection,
    person: PersonId,
    appointment: AppointmentId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO appointment_access (person_id, appointment_id) VALUES ($1, $2) \
         ON CONFLICT DO NOTHING",
        person.uuid(),
        appointment.uuid()
    )
    .execute(connection)
    .await?;
    Ok(())
}

/// Hat die Person jetzt gültigen Zugang zum Termin? Zeit ist die der Datenbank.
pub async fn has_appointment_access(
    connection: &mut PgConnection,
    person: PersonId,
    appointment: AppointmentId,
) -> Result<bool, sqlx::Error> {
    Ok(access_team(connection, person, appointment)
        .await?
        .is_some())
}

/// Wie [`has_appointment_access`], sperrt aber zusätzlich die Zeile des Teams geteilt
/// (`FOR SHARE`) und gibt das Team zurück. Für Schreiber unter dem Team, die wie bei Mitgliedern
/// (`lock_member_team_shared`) auf ein gleichzeitiges Löschen des Teams warten müssen; nach der
/// Sperre wird der Zugang erneut geprüft und sieht dann `deleted_at`.
pub async fn lock_appointment_access_shared(
    connection: &mut PgConnection,
    person: PersonId,
    appointment: AppointmentId,
) -> Result<Option<TeamId>, sqlx::Error> {
    let Some(team) = access_team(&mut *connection, person, appointment).await? else {
        return Ok(None);
    };
    sqlx::query_scalar!(
        "SELECT id FROM team WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
        team.uuid()
    )
    .fetch_optional(&mut *connection)
    .await?;
    access_team(connection, person, appointment).await
}

async fn access_team(
    connection: &mut PgConnection,
    person: PersonId,
    appointment: AppointmentId,
) -> Result<Option<TeamId>, sqlx::Error> {
    // Stunden statt Tage, aus demselben Grund wie in `chronos_core::invite_links`.
    let lifetime_hours = LINK_LIFETIME_DAYS * 24;
    let team = sqlx::query_scalar!(
        r#"SELECT a.team_id
           FROM appointment_access acc
           JOIN appointment a ON a.id = acc.appointment_id
           JOIN team ON team.id = a.team_id
           WHERE acc.person_id = $1 AND acc.appointment_id = $2
             AND a.deleted_at IS NULL AND team.deleted_at IS NULL
             AND a.ends_at IS NOT NULL
             AND a.ends_at + $3::bigint * interval '1 hour' > now()"#,
        person.uuid(),
        appointment.uuid(),
        lifetime_hours
    )
    .fetch_optional(connection)
    .await?;
    Ok(team.map(TeamId::new))
}
