//! Löschzustand für Teams (K-004): markiert ein Team samt Unter-Teams als gelöscht
//! ([`delete_team_tree`]) und die Operation `team.delete`, die darauf aufsetzt und die Termine
//! dieser Teams mit derselben Gruppenkennung mitlöscht. Nur Mitglieder
//! dürfen löschen (M-002); Nichtmitglieder sehen denselben Fehler wie bei einem unbekannten
//! Team. Transaktion, Verlauf und Outbox trägt der Rahmen.

use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, Event, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{TeamId, lock_member_team};
use crate::appointments::delete_appointments_of_teams;

/// Ergebnis von [`delete_team_tree`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeletedTeams {
    /// Gemeinsame Kennung aller in diesem Aufruf gelöschten Teams. Ist `team_ids` leer, wurde
    /// nichts gelöscht und die Kennung ist ungenutzt.
    pub group_id: Uuid,
    /// Neu gelöschte Teams, das angegebene Team zuerst, danach Ebene für Ebene.
    pub team_ids: Vec<TeamId>,
}

/// Markiert das Team und alle lebenden Unter-Teams mit derselben Gruppenkennung und der Zeit
/// der Transaktion. Der Aufruf gehört in eine Transaktion, sonst tragen die Ebenen verschiedene
/// Zeiten. Bereits gelöschte Teams, auch ein bereits gelöschter Unterast, bleiben
/// unverändert, ein erneuter Aufruf ändert daher nichts.
///
/// Die Unter-Teams werden ebenenweise markiert statt mit einer einzigen Rekursion: Ein
/// gleichzeitig angelegtes Unter-Team (`team.create` sperrt das Elternteam mit `FOR SHARE`,
/// #188) sieht die nächste Ebenenabfrage unter READ COMMITTED noch, eine einzige Rekursion mit
/// ihrem früheren Snapshot nicht.
pub async fn delete_team_tree(
    connection: &mut PgConnection,
    team: TeamId,
) -> Result<DeletedTeams, sqlx::Error> {
    let group_id: Uuid = sqlx::query_scalar!(r#"SELECT gen_random_uuid() AS "id!""#)
        .fetch_one(&mut *connection)
        .await?;

    let mut team_ids: Vec<TeamId> = sqlx::query_scalar!(
        "UPDATE team SET deleted_at = now(), deletion_group_id = $1 \
         WHERE id = $2 AND deleted_at IS NULL RETURNING id",
        group_id,
        team.uuid()
    )
    .fetch_all(&mut *connection)
    .await?
    .into_iter()
    .map(TeamId::new)
    .collect();
    if team_ids.is_empty() {
        return Ok(DeletedTeams { group_id, team_ids });
    }

    loop {
        let level = sqlx::query_scalar!(
            "UPDATE team SET deleted_at = now(), deletion_group_id = $1 \
             WHERE deleted_at IS NULL \
               AND parent_team_id IN (SELECT id FROM team WHERE deletion_group_id = $1) \
             RETURNING id",
            group_id
        )
        .fetch_all(&mut *connection)
        .await?;
        if level.is_empty() {
            return Ok(DeletedTeams { group_id, team_ids });
        }
        team_ids.extend(level.into_iter().map(TeamId::new));
    }
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct DeleteTeam {
    /// Identifier of the team to delete together with all its sub-teams.
    pub team_id: TeamId,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamDeleted {
    pub id: TeamId,
    /// Number of teams deleted, including the team itself.
    pub deleted_teams: usize,
    /// Number of living appointments of those teams that were deleted with them.
    pub deleted_appointments: usize,
}

pub struct TeamDelete;

impl Operation for TeamDelete {
    type Params = DeleteTeam;
    type Output = TeamDeleted;
    const NAME: &'static str = "team.delete";
    const DESCRIPTION: &'static str = "Deletes a team together with all its sub-teams and their appointments (soft delete, restorable for 30 days). Any member of the team may delete, also through a sub-team.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &DeleteTeam) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: DeleteTeam) -> Result<TeamDeleted, Error> {
        let caller = ctx.principal().id();
        let name = lock_member_team(ctx.db(), caller, params.team_id)
            .await?
            .ok_or_else(Error::not_found)?;
        let deleted = delete_team_tree(ctx.db(), params.team_id).await?;
        // Termine bekommen beim Löschen mit dem Team keinen eigenen Verlaufseintrag (wie
        // Mitgliedschaften); die Gruppenkennung bindet sie an die Löschung.
        let deleted_appointments =
            delete_appointments_of_teams(ctx.db(), &deleted.team_ids, deleted.group_id).await?;

        let names = sqlx::query!(
            "SELECT id, name FROM team WHERE id = ANY($1)",
            &deleted
                .team_ids
                .iter()
                .map(|id| id.uuid())
                .collect::<Vec<_>>()
        )
        .fetch_all(ctx.db())
        .await?;
        for team in &deleted.team_ids {
            let team_name = names
                .iter()
                .find(|row| row.id == team.uuid())
                .map(|row| row.name.as_str());
            ctx.record_change(Change {
                bundle_id: Some(deleted.group_id),
                action: "team.delete".to_owned(),
                object_kind: "team".to_owned(),
                object_id: team.uuid(),
                previous_state: Some(json!({ "name": team_name })),
                new_state: None,
            })?;
        }
        ctx.emit(Event {
            name: "team.deleted".to_owned(),
            payload: json!({
                "id": params.team_id,
                "name": name,
                "deletion_group_id": deleted.group_id,
                "team_ids": deleted.team_ids,
                "deleted_appointments": deleted_appointments.len(),
            }),
        })?;
        Ok(TeamDeleted {
            id: params.team_id,
            deleted_teams: deleted.team_ids.len(),
            deleted_appointments: deleted_appointments.len(),
        })
    }
}
register_operation!(TeamDelete);
