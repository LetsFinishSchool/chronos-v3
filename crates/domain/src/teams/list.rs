//! Operation `team.list`: der Team-Baum der aufrufenden Person.

use chronos_core::schema::JsonSchema;
use chronos_core::schema::schemars::{Schema, SchemaGenerator, json_schema};
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};

use super::membership::inherits_membership;
use super::tree::forest_of;
use super::{TeamId, TeamNode, teams_of};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListTeams {}

// Das Feld steht immer in der Antwort, auch als `null`; `#[schemars(required)]` allein ließe
// das `null` aus dem Schema fallen.
fn nullable_team_id(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<TeamId>(), { "type": "null" }] })
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamEntry {
    pub id: TeamId,
    pub name: String,
    /// Parent team, only if it is part of this response; `null` for the roots of the list.
    #[schemars(required, schema_with = "nullable_team_id")]
    pub parent_team_id: Option<TeamId>,
    /// Whether the calling person is a member (directly or through a sub-team); `false` for
    /// sub-teams that are only visible because a parent team is.
    pub member: bool,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamsListed {
    /// Forest of teams in depth-first order: roots by name, each followed by its sub-teams
    /// (sorted the same way).
    pub teams: Vec<TeamEntry>,
}

impl From<TeamNode> for TeamEntry {
    fn from(node: TeamNode) -> Self {
        Self {
            id: node.id,
            name: node.name,
            parent_team_id: node.parent_team_id,
            member: node.member,
        }
    }
}

pub struct TeamList;

impl Operation for TeamList {
    type Params = ListTeams;
    type Output = TeamsListed;
    const NAME: &'static str = "team.list";
    const DESCRIPTION: &'static str = "Lists the team tree of the calling person: the teams they are a member of (directly or through a sub-team) and all sub-teams of those, each flagged with whether they are a member, flat in depth-first order. Guests get only their own teams.";
    const MODE: Mode = Mode::Read;

    // Gäste sind nach M-002 Mitglied ihres konkreten Teams und dürfen die Operation aufrufen.
    // Der Rahmen kennt keinen Bereich „nur der Aufrufer“; die Abfrage begrenzt das Ergebnis
    // selbst auf den Aufrufer, die Operation hat keinen Parameter für eine fremde Person.
    fn scope(_: &ListTeams) -> Scope {
        Scope::Public
    }

    async fn run(ctx: &mut Context<'_>, _: ListTeams) -> Result<TeamsListed, Error> {
        let principal = ctx.principal();
        let member_teams = teams_of(ctx.db(), principal.id()).await?;
        let nodes = if inherits_membership(principal.kind()) {
            let ids: Vec<_> = member_teams.iter().map(|team| team.id).collect();
            forest_of(ctx.db(), &ids).await?
        } else {
            // Gäste sehen nur ihre konkreten Teams, ohne Unter-Teams und ohne Baumbezug.
            member_teams
                .into_iter()
                .map(|team| TeamNode {
                    id: team.id,
                    name: team.name,
                    parent_team_id: None,
                    member: true,
                })
                .collect()
        };
        Ok(TeamsListed {
            teams: nodes.into_iter().map(TeamEntry::from).collect(),
        })
    }
}
register_operation!(TeamList);
