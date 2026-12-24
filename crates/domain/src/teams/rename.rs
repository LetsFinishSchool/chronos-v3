//! Operation `team.rename`: benennt ein Team um. Nur Mitglieder dürfen (M-002); Nichtmitglieder
//! sehen denselben Fehler wie bei einem unbekannten Team. Transaktion, Verlauf und Outbox trägt
//! der Rahmen.

use chronos_core::register_operation;
use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, Event, Mode, Operation, Scope};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{TeamId, lock_member_team, validate_name};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RenameTeam {
    /// Identifier of the team to rename.
    pub team_id: TeamId,
    /// New team name, at most 32 characters after trimming.
    pub name: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamRenamed {
    pub id: TeamId,
    pub name: String,
}

pub struct TeamRename;

impl Operation for TeamRename {
    type Params = RenameTeam;
    type Output = TeamRenamed;
    const NAME: &'static str = "team.rename";
    const DESCRIPTION: &'static str =
        "Renames a team. Any member may rename; a no-op if the name stays the same.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RenameTeam) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: RenameTeam) -> Result<TeamRenamed, Error> {
        let caller = ctx.principal().id();
        // Die Mitgliedschaft wird vor der Namensprüfung verlangt, damit Nichtmitglieder
        // nichts über das Team erfahren.
        let previous_name = lock_member_team(ctx.db(), caller, params.team_id)
            .await?
            .ok_or_else(Error::not_found)?;
        let name = validate_name(&params.name)?;
        if name == previous_name {
            return Ok(TeamRenamed {
                id: params.team_id,
                name: previous_name,
            });
        }

        sqlx::query!(
            "UPDATE team SET name = $1 WHERE id = $2",
            name,
            params.team_id.uuid()
        )
        .execute(ctx.db())
        .await?;
        ctx.record_change(Change {
            bundle_id: None,
            action: "team.rename".to_owned(),
            object_kind: "team".to_owned(),
            object_id: params.team_id.uuid(),
            previous_state: Some(json!({ "name": previous_name })),
            new_state: Some(json!({ "name": name })),
        })?;
        ctx.emit(Event {
            name: "team.renamed".to_owned(),
            payload: json!({
                "id": params.team_id,
                "name": name,
                "previous_name": previous_name,
            }),
        })?;
        Ok(TeamRenamed {
            id: params.team_id,
            name: name.to_owned(),
        })
    }
}
register_operation!(TeamRename);
