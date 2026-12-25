//! Operation `team.restore` (K-004): holt ein gelöschtes Team samt der Unter-Teams und Termine
//! zurück, die dieselbe Löschung erfasst hat (Teilbaum-Regel, PO 2026-12-23). Jedes Mitglied
//! darf löschen und damit wiederherstellen (M-002); Nichtmitglieder sehen denselben Fehler wie
//! bei einem unbekannten Team. Das Ereignis `team.restored` hat keinen Verbraucher: Das
//! Wiederherstellen benachrichtigt niemanden.

use chronos_core::schema::JsonSchema;
use chronos_core::{
    Change, Context, Error, ErrorCode, Event, Mode, Operation, Scope, register_operation,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{TeamId, is_member_including_deleted, lock_deleted_team};
use crate::appointments::restore_appointments_of_teams;

/// Ein zurückgeholtes Team.
struct RestoredTeam {
    id: TeamId,
    name: String,
}

/// Hebt den Löschzustand des Teams und aller Unter-Teams mit derselben Gruppenkennung auf,
/// Ebene für Ebene; ein früher einzeln gelöschtes Unter-Team samt Ast bleibt gelöscht, weil die
/// Rekursion nur durch Teams der Gruppe steigt. Das Team muss vom Aufrufer gesperrt sein.
async fn restore_team_tree(
    connection: &mut PgConnection,
    team: TeamId,
    group_id: Uuid,
) -> Result<Vec<RestoredTeam>, sqlx::Error> {
    let mut restored = Vec::new();
    let mut level: Vec<(Uuid, String)> = sqlx::query!(
        "UPDATE team SET deleted_at = NULL, deletion_group_id = NULL \
         WHERE id = $1 AND deletion_group_id = $2 RETURNING id, name",
        team.uuid(),
        group_id
    )
    .fetch_all(&mut *connection)
    .await?
    .into_iter()
    .map(|row| (row.id, row.name))
    .collect();
    while !level.is_empty() {
        let parents: Vec<Uuid> = level.iter().map(|(id, _)| *id).collect();
        restored.extend(level.into_iter().map(|(id, name)| RestoredTeam {
            id: TeamId::new(id),
            name,
        }));
        level = sqlx::query!(
            "UPDATE team SET deleted_at = NULL, deletion_group_id = NULL \
             WHERE deletion_group_id = $1 AND parent_team_id = ANY($2) RETURNING id, name",
            group_id,
            &parents
        )
        .fetch_all(&mut *connection)
        .await?
        .into_iter()
        .map(|row| (row.id, row.name))
        .collect();
    }
    Ok(restored)
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RestoreTeam {
    /// Identifier of the deleted team to restore together with its sub-teams and appointments.
    pub team_id: TeamId,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamRestored {
    pub id: TeamId,
    /// Number of teams restored, including the team itself.
    pub restored_teams: usize,
    /// Number of appointments restored with those teams.
    pub restored_appointments: usize,
}

pub struct TeamRestore;

impl Operation for TeamRestore {
    type Params = RestoreTeam;
    type Output = TeamRestored;
    const NAME: &'static str = "team.restore";
    const DESCRIPTION: &'static str = "Restores a deleted team together with the sub-teams and appointments that the same deletion took with it, within 30 days of deleting. Any member may restore, also through a sub-team. Fails with `validation_error` (`field: team`, `reason: parent_deleted`) while the parent team is still deleted. Non-members, unknown, living and expired teams all get the same `not_found`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RestoreTeam) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: RestoreTeam) -> Result<TeamRestored, Error> {
        let caller = ctx.principal().id();
        // Erst das Elternteil, dann das Team: `team.restore` auf das Elternteil sperrt zuerst
        // dessen Zeile und ändert dann die Kinder der Gruppe. Hielte das Kind seine Sperre
        // schon, während es auf das Elternteil wartet, verklemmten sich beide (40P01). Die
        // Kennung des Elternteils ändert sich nie, ein ungesperrtes Lesen genügt. Die
        // Mitgliedschaft kommt vorher, damit ein Nichtmitglied keine Sperre hält.
        let parent = sqlx::query_scalar!(
            "SELECT parent_team_id FROM team WHERE id = $1",
            params.team_id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .flatten();
        let parent_deleted = match parent {
            Some(parent)
                if is_member_including_deleted(ctx.db(), caller, params.team_id).await? =>
            {
                // Geteilte Sperre: Ein gleichzeitiges Löschen des Elternteils (`FOR UPDATE` in
                // `lock_member_team`) wartet, und diese Prüfung sieht danach `deleted_at`.
                sqlx::query_scalar!(
                    r#"SELECT deleted_at IS NOT NULL AS "deleted!" FROM team WHERE id = $1 FOR SHARE"#,
                    parent
                )
                .fetch_one(ctx.db())
                .await?
            }
            _ => false,
        };

        let deleted = lock_deleted_team(ctx.db(), caller, params.team_id)
            .await?
            .ok_or_else(Error::not_found)?;
        if parent_deleted {
            return Err(Error::new(ErrorCode::ValidationError)
                .with("field", "team")
                .with("reason", "parent_deleted"));
        }

        let teams = restore_team_tree(ctx.db(), params.team_id, deleted.deletion_group_id).await?;
        let team_ids: Vec<TeamId> = teams.iter().map(|team| team.id).collect();
        let appointments =
            restore_appointments_of_teams(ctx.db(), &team_ids, deleted.deletion_group_id).await?;

        for team in &teams {
            ctx.record_change(Change {
                bundle_id: Some(deleted.deletion_group_id),
                action: "team.restore".to_owned(),
                object_kind: "team".to_owned(),
                object_id: team.id.uuid(),
                previous_state: None,
                new_state: Some(json!({ "name": team.name })),
            })?;
        }
        ctx.emit(Event {
            name: "team.restored".to_owned(),
            payload: json!({
                "id": params.team_id,
                "name": deleted.name,
                "deletion_group_id": deleted.deletion_group_id,
                "team_ids": team_ids,
                "restored_appointments": appointments.len(),
            }),
        })?;
        Ok(TeamRestored {
            id: params.team_id,
            restored_teams: teams.len(),
            restored_appointments: appointments.len(),
        })
    }
}
register_operation!(TeamRestore);
