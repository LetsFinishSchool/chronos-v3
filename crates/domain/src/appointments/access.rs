//! Zugriff auf einen Termin. [`may_access`] ist die einzige Stelle der Regel (K-002, M-002);
//! Operationen prüfen nicht selbst.
//! Darunter der Termin-Zugang einer Person (#531): Ein Konto behält nach `guest.claim` Zugang zu genau einem
//! Termin, ohne Mitglied des Teams zu sein. Der Zugang erlaubt das Lesen der Terminseite und das
//! Setzen der eigenen Antwort, nichts am Termin selbst und nichts am Team.
//!
//! Er gilt wie der Termin-Gastlink bis Terminende plus [`LINK_LIFETIME_DAYS`] und nur für einen
//! lebenden Termin in einem lebenden Team. Ein Termin ohne Ende hat keinen Zugang.

use chronos_core::invite_links::{InviteLinkTarget, LINK_LIFETIME_DAYS, find_valid_by_id};
use chronos_core::{PersonId, Principal};
use sqlx::PgConnection;

use super::AppointmentId;
use crate::teams::{TeamId, is_member};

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

/// Darf der Akteur die Terminseite sehen und darauf antworten? Der Termin und sein Team müssen
/// leben. Dann gilt eines von drei: Mitglied des Termin-Teams (für Gäste flach und nur mit
/// gültigem Link, siehe [`is_member`]), Konto mit Termin-Zugang aus der Übernahme (#531), oder
/// Gast mit gültigem Termin-Link genau dieses Termins.
pub async fn may_access(
    connection: &mut PgConnection,
    principal: &Principal,
    appointment: AppointmentId,
) -> Result<bool, sqlx::Error> {
    let team = sqlx::query_scalar!(
        r#"SELECT a.team_id
           FROM appointment a
           JOIN team ON team.id = a.team_id
           WHERE a.id = $1 AND a.deleted_at IS NULL AND team.deleted_at IS NULL"#,
        appointment.uuid()
    )
    .fetch_optional(&mut *connection)
    .await?;
    let Some(team) = team else {
        return Ok(false);
    };
    if linked_appointment(&mut *connection, principal).await? == Some(appointment) {
        return Ok(true);
    }
    Ok(
        is_member(&mut *connection, principal.id(), TeamId::new(team)).await?
            || has_appointment_access(connection, principal.id(), appointment).await?,
    )
}

/// Der Termin, auf den der gültige Termin-Link des Gastes zeigt.
pub(super) async fn linked_appointment(
    connection: &mut PgConnection,
    principal: &Principal,
) -> Result<Option<AppointmentId>, sqlx::Error> {
    let Some(link) = principal.guest_link() else {
        return Ok(None);
    };
    Ok(
        match find_valid_by_id(connection, link).await?.map(|l| l.target) {
            Some(InviteLinkTarget::Appointment(id)) => Some(AppointmentId::new(id)),
            _ => None,
        },
    )
}
