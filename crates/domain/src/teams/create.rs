//! Operation `team.create`: legt ein Wurzel-Team oder ein Unter-Team an und macht die aufrufende
//! Person zum Mitglied. Für ein Unter-Team muss sie im Elternteam Mitglied sein (M-002, auch durch
//! Vererbung). Transaktion, Verlauf und Outbox trägt der Rahmen.

use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, Event, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{TeamId, add_member, create_team, lock_member_team_shared, validate_name};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CreateTeam {
    /// Team name, at most 32 characters after trimming.
    pub name: String,
    /// Parent team; the caller must be a member of it. Omitted: a root team is created.
    pub parent_team_id: Option<TeamId>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamCreated {
    pub id: TeamId,
    pub name: String,
    /// Parent team, `null` for a root team.
    pub parent_team_id: Option<TeamId>,
}

pub struct TeamCreate;

impl Operation for TeamCreate {
    type Params = CreateTeam;
    type Output = TeamCreated;
    const NAME: &'static str = "team.create";
    const DESCRIPTION: &'static str = "Creates a team and makes the calling person its first member. Without parent_team_id it is a root team; with it, a sub-team of a team the caller is a member of (directly or through a sub-team).";
    const MODE: Mode = Mode::Write;

    fn scope(_: &CreateTeam) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: CreateTeam) -> Result<TeamCreated, Error> {
        let caller = ctx.principal().id();
        // Die Mitgliedschaft im Elternteam wird vor der Namensprüfung verlangt, damit
        // Nichtmitglieder nichts über das Team erfahren.
        if let Some(parent) = params.parent_team_id
            && !lock_member_team_shared(ctx.db(), caller, parent).await?
        {
            return Err(Error::not_found());
        }
        let name = validate_name(&params.name)?;
        let team = create_team(ctx.db(), name, params.parent_team_id).await?;
        add_member(ctx.db(), team.id, caller).await?;
        ctx.record_change(Change {
            bundle_id: None,
            action: "team.create".to_owned(),
            object_kind: "team".to_owned(),
            object_id: team.id.uuid(),
            previous_state: None,
            new_state: Some(json!({ "name": team.name, "parent_team_id": team.parent_team_id })),
        })?;
        ctx.emit(Event {
            name: "team.created".to_owned(),
            payload: json!({
                "id": team.id,
                "name": team.name,
                "parent_team_id": team.parent_team_id,
            }),
        })?;
        Ok(TeamCreated {
            id: team.id,
            name: team.name,
            parent_team_id: team.parent_team_id,
        })
    }
}
register_operation!(TeamCreate);
