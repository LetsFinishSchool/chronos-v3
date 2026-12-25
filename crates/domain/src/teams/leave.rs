//! Operation `team.leave`: die aufrufende Person verlässt ein Team. Dieselben Regeln und
//! dieselbe Sperre wie `team.remove_member`.

use chronos_core::register_operation;
use chronos_core::schema::JsonSchema;
use chronos_core::{Context, Error, Event, Mode, Operation, Scope};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::TeamId;
use super::remove_member::{member_change, remove_membership};

/// Parameters of `team.leave`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct LeaveTeam {
    /// Identifier of the team to leave.
    pub team_id: TeamId,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamLeft {
    pub team_id: TeamId,
}

pub struct TeamLeave;

impl Operation for TeamLeave {
    type Params = LeaveTeam;
    type Output = TeamLeft;
    const NAME: &'static str = "team.leave";
    const DESCRIPTION: &'static str = "Leaves a team: removes the calling person's own membership in exactly this team. Non-members, guests, unknown identifiers and deleted teams get `not_found`. The last person (not guest) of a team cannot leave: `validation_error` on field `person` with reason `last_member`. Sub-teams and parent teams are not touched.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &LeaveTeam) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: LeaveTeam) -> Result<TeamLeft, Error> {
        let caller = ctx.principal().id();
        remove_membership(ctx, params.team_id, caller).await?;
        ctx.record_change(member_change(params.team_id, caller, "team.member_leave"))?;
        ctx.emit(Event {
            name: "team.member_left".to_owned(),
            payload: json!({ "team_id": params.team_id, "person_id": caller }),
        })?;
        Ok(TeamLeft {
            team_id: params.team_id,
        })
    }
}
register_operation!(TeamLeave);
