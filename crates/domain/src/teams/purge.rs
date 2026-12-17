//! Endgültiges Entfernen gelöschter Teams nach der Aufbewahrungsfrist (K-004, K-008) durch den
//! Worker. Die Operation `team.purge_expired` ruft je Objektart eine Funktion auf; spätere
//! Objektarten (#198 bis #202) hängen ihre Bereinigung an derselben Stelle ein.

use chronos_core::schema::JsonSchema;
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

/// Tage zwischen Löschen und endgültigem Entfernen (K-008).
pub const DELETION_RETENTION_DAYS: i32 = 30;

/// Sperrt die abgelaufenen Teams in Kennungsreihenfolge, damit zwei Worker sich nicht
/// gegenseitig blockieren; der zweite wartet und sieht danach nichts mehr.
async fn lock_expired_teams(connection: &mut PgConnection) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT id FROM team \
         WHERE deleted_at < now() - make_interval(days => $1) \
         ORDER BY id FOR UPDATE",
        DELETION_RETENTION_DAYS
    )
    .fetch_all(connection)
    .await
}

/// Termine samt ihren Verlaufseinträgen. Zuerst, weil `appointment.team_id` auf das Team zeigt.
async fn purge_appointments(
    connection: &mut PgConnection,
    teams: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM history WHERE object_kind = 'appointment' \
         AND object_id IN (SELECT id FROM appointment WHERE team_id = ANY($1))",
        teams
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query!("DELETE FROM appointment WHERE team_id = ANY($1)", teams)
        .execute(connection)
        .await?;
    Ok(())
}

async fn purge_memberships(
    connection: &mut PgConnection,
    teams: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM membership WHERE team_id = ANY($1)", teams)
        .execute(connection)
        .await?;
    Ok(())
}

/// Verlauf der Teams und die Teams selbst, in einem `DELETE`: PostgreSQL prüft die
/// Fremdschlüssel auf `parent_team_id` am Ende der Anweisung.
async fn purge_teams(connection: &mut PgConnection, teams: &[Uuid]) -> Result<u64, sqlx::Error> {
    sqlx::query!(
        "DELETE FROM history WHERE object_kind = 'team' AND object_id = ANY($1)",
        teams
    )
    .execute(&mut *connection)
    .await?;
    let removed = sqlx::query!("DELETE FROM team WHERE id = ANY($1)", teams)
        .execute(connection)
        .await?;
    Ok(removed.rows_affected())
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PurgeExpiredTeams {}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamsPurged {
    /// Number of teams removed for good.
    pub purged_teams: u64,
}

pub struct TeamPurgeExpired;

impl Operation for TeamPurgeExpired {
    type Params = PurgeExpiredTeams;
    type Output = TeamsPurged;
    const NAME: &'static str = "team.purge_expired";
    const DESCRIPTION: &'static str = "Removes teams deleted more than 30 days ago for good, with their sub-teams, memberships, appointments and history entries; reserved for the rule actor.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &PurgeExpiredTeams) -> Scope {
        Scope::Rule
    }

    // Meldet weder Änderung noch Ereignis: ein Verlaufseintrag würde die entfernten
    // Kennungen wieder festhalten.
    async fn run(ctx: &mut Context<'_>, _: PurgeExpiredTeams) -> Result<TeamsPurged, Error> {
        let teams = lock_expired_teams(ctx.db()).await?;
        if teams.is_empty() {
            return Ok(TeamsPurged { purged_teams: 0 });
        }
        purge_appointments(ctx.db(), &teams).await?;
        purge_memberships(ctx.db(), &teams).await?;
        let purged_teams = purge_teams(ctx.db(), &teams).await?;
        Ok(TeamsPurged { purged_teams })
    }
}
register_operation!(TeamPurgeExpired);
