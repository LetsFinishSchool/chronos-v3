//! Operation `team.create`: legt ein Wurzel-Team an und macht die aufrufende Person zum
//! Mitglied. Transaktion, Verlauf und Outbox trägt der Rahmen.

use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, Event, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{TeamId, add_member, create_team, validate_name};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CreateTeam {
    /// Team name, at most 32 characters after trimming.
    pub name: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamCreated {
    pub id: TeamId,
    pub name: String,
}

pub struct TeamCreate;

impl Operation for TeamCreate {
    type Params = CreateTeam;
    type Output = TeamCreated;
    const NAME: &'static str = "team.create";
    const DESCRIPTION: &'static str =
        "Creates a root team and makes the calling person its first member.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &CreateTeam) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: CreateTeam) -> Result<TeamCreated, Error> {
        let name = validate_name(&params.name)?;
        let team = create_team(ctx.db(), name, None).await?;
        let caller = ctx.principal().id();
        add_member(ctx.db(), team.id, caller).await?;
        ctx.record_change(Change {
            action: "team.create".to_owned(),
            object_kind: "team".to_owned(),
            object_id: team.id.uuid(),
            previous_state: None,
            new_state: Some(json!({ "name": team.name })),
        })?;
        ctx.emit(Event {
            name: "team.created".to_owned(),
            payload: json!({ "id": team.id, "name": team.name }),
        })?;
        Ok(TeamCreated {
            id: team.id,
            name: team.name,
        })
    }
}
register_operation!(TeamCreate);
