//! Operation `team.delete_preview`: nennt vor dem Löschen, was das Löschen eines Teams mitnimmt.
//! Der Probelauf (`Run::DryRun`) ist über HTTP nicht erreichbar, die Bestätigung braucht die
//! Zahl aber vorher; der Assistent (RB-011) fragt über dieselbe Operation zurück.

use chronos_core::schema::JsonSchema;
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{TeamId, descendants_of, find_team, is_member};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PreviewTeamDelete {
    /// Identifier of the team that would be deleted.
    pub team_id: TeamId,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamDeletePreview {
    pub id: TeamId,
    pub name: String,
    /// Number of living sub-teams of any depth that deleting the team takes with it.
    pub sub_teams: u32,
    /// Number of living appointments of the team and its living sub-teams that deleting takes with it.
    pub appointments: u32,
}

pub struct TeamDeletePreviewOperation;

impl Operation for TeamDeletePreviewOperation {
    type Params = PreviewTeamDelete;
    type Output = TeamDeletePreview;
    const NAME: &'static str = "team.delete_preview";
    const DESCRIPTION: &'static str = "Counts what deleting a team takes with it: the living \
         sub-teams of any depth and the living appointments of the team and those sub-teams. Any member may ask, also through a sub-team.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &PreviewTeamDelete) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: PreviewTeamDelete,
    ) -> Result<TeamDeletePreview, Error> {
        let caller = ctx.principal().id();
        // Keine Zeilensperre (`lock_member_team`): Lesen läuft in einer schreibgeschützten
        // Transaktion.
        if !is_member(ctx.db(), caller, params.team_id).await? {
            return Err(Error::not_found());
        }
        let team = find_team(ctx.db(), params.team_id)
            .await?
            .ok_or_else(Error::not_found)?;
        let descendants = descendants_of(ctx.db(), params.team_id).await?;
        let affected: Vec<Uuid> = descendants
            .iter()
            .chain([&params.team_id])
            .map(|team| team.uuid())
            .collect();
        let appointments = sqlx::query_scalar!(
            r#"SELECT count(*) AS "count!" FROM appointment
               WHERE team_id = ANY($1) AND deleted_at IS NULL"#,
            &affected
        )
        .fetch_one(ctx.db())
        .await?;
        Ok(TeamDeletePreview {
            id: params.team_id,
            name: team.name,
            sub_teams: u32::try_from(descendants.len()).unwrap_or(u32::MAX),
            appointments: u32::try_from(appointments).unwrap_or(u32::MAX),
        })
    }
}
register_operation!(TeamDeletePreviewOperation);
