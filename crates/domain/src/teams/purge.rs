//! Endgültiges Entfernen gelöschter Teams nach der Aufbewahrungsfrist (K-004, K-008) durch den
//! Worker. Die Operation `team.purge_expired` ruft je Objektart eine Funktion auf; spätere
//! Objektarten (#200 bis #202) hängen ihre Bereinigung an derselben Stelle ein.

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

/// Termine abgelaufener Teams (Fremdschlüssel `appointment.team_id`) und einzeln gelöschte
/// Termine nach Ablauf der Frist, samt ihren Rückmeldungen, Erinnerungen, Nachrichten und Verlaufseinträgen.
/// Zuerst, weil `appointment.team_id` auf das Team zeigt. Die Zeilen werden vorher in
/// Kennungsreihenfolge gesperrt, wie bei den Teams.
async fn purge_appointments(
    connection: &mut PgConnection,
    teams: &[Uuid],
) -> Result<u64, sqlx::Error> {
    let appointments = sqlx::query_scalar!(
        "SELECT id FROM appointment \
         WHERE team_id = ANY($1) OR deleted_at < now() - make_interval(days => $2) \
         ORDER BY id FOR UPDATE",
        teams,
        DELETION_RETENTION_DAYS
    )
    .fetch_all(&mut *connection)
    .await?;
    if appointments.is_empty() {
        return Ok(0);
    }
    sqlx::query!(
        "DELETE FROM response WHERE appointment_id = ANY($1)",
        &appointments
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query!(
        "DELETE FROM response_reminder WHERE appointment_id = ANY($1)",
        &appointments
    )
    .execute(&mut *connection)
    .await?;
    // Meldungen und Verlauf zuerst: Beide zeigen auf die Nachrichten (Fremdschlüssel bzw.
    // Kennung), die gleich verschwinden.
    sqlx::query!(
        "DELETE FROM message_report WHERE message_id IN \
         (SELECT id FROM message WHERE appointment_id = ANY($1))",
        &appointments
    )
    .execute(&mut *connection)
    .await?;
    // Der Verlauf der Nachrichten hängt an der Kennung der Nachricht (`messages/post.rs`) und
    // muss vor den Nachrichten gehen, danach fehlt die Zuordnung zum Termin.
    sqlx::query!(
        "DELETE FROM history WHERE object_kind = 'message' AND object_id IN \
         (SELECT id FROM message WHERE appointment_id = ANY($1))",
        &appointments
    )
    .execute(&mut *connection)
    .await?;
    sqlx::query!(
        "DELETE FROM message WHERE appointment_id = ANY($1)",
        &appointments
    )
    .execute(&mut *connection)
    .await?;
    // Der Verlauf der Antworten hängt an der Kennung des Termins (`responses/set.rs`).
    sqlx::query!(
        "DELETE FROM history \
         WHERE object_kind IN ('appointment', 'response') AND object_id = ANY($1)",
        &appointments
    )
    .execute(&mut *connection)
    .await?;
    let removed = sqlx::query!("DELETE FROM appointment WHERE id = ANY($1)", &appointments)
        .execute(connection)
        .await?;
    Ok(removed.rows_affected())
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
    /// Number of appointments removed for good, including those of removed teams.
    pub purged_appointments: u64,
}

pub struct TeamPurgeExpired;

impl Operation for TeamPurgeExpired {
    type Params = PurgeExpiredTeams;
    type Output = TeamsPurged;
    const NAME: &'static str = "team.purge_expired";
    const DESCRIPTION: &'static str = "Removes teams and appointments deleted more than 30 days ago for good, with sub-teams, memberships, appointments of removed teams and history entries; reserved for the rule actor.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &PurgeExpiredTeams) -> Scope {
        Scope::Rule
    }

    // Meldet weder Änderung noch Ereignis: ein Verlaufseintrag würde die entfernten
    // Kennungen wieder festhalten.
    async fn run(ctx: &mut Context<'_>, _: PurgeExpiredTeams) -> Result<TeamsPurged, Error> {
        let teams = lock_expired_teams(ctx.db()).await?;
        let purged_appointments = purge_appointments(ctx.db(), &teams).await?;
        let purged_teams = if teams.is_empty() {
            0
        } else {
            purge_memberships(ctx.db(), &teams).await?;
            purge_teams(ctx.db(), &teams).await?
        };
        Ok(TeamsPurged {
            purged_teams,
            purged_appointments,
        })
    }
}
register_operation!(TeamPurgeExpired);
