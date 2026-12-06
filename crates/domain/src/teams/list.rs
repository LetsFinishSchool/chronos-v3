//! Operation `team.list`: die Teams, in denen die aufrufende Person Mitglied ist.

use chronos_core::schema::JsonSchema;
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};

use super::{Team, TeamId, teams_of};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListTeams {}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamEntry {
    pub id: TeamId,
    pub name: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamsListed {
    /// Teams of the calling person, sorted by name.
    pub teams: Vec<TeamEntry>,
}

impl From<Team> for TeamEntry {
    fn from(team: Team) -> Self {
        Self {
            id: team.id,
            name: team.name,
        }
    }
}

pub struct TeamList;

impl Operation for TeamList {
    type Params = ListTeams;
    type Output = TeamsListed;
    const NAME: &'static str = "team.list";
    const DESCRIPTION: &'static str =
        "Lists the teams the calling person or guest is a member of, sorted by name.";
    const MODE: Mode = Mode::Read;

    // Gäste sind nach M-002 Mitglied ihres konkreten Teams und dürfen die Operation aufrufen.
    // Der Rahmen kennt keinen Bereich „nur der Aufrufer“; die Abfrage begrenzt das Ergebnis
    // selbst auf den Aufrufer, die Operation hat keinen Parameter für eine fremde Person.
    fn scope(_: &ListTeams) -> Scope {
        Scope::Public
    }

    async fn run(ctx: &mut Context<'_>, _: ListTeams) -> Result<TeamsListed, Error> {
        let caller = ctx.principal().id();
        let teams = teams_of(ctx.db(), caller).await?;
        Ok(TeamsListed {
            teams: teams.into_iter().map(TeamEntry::from).collect(),
        })
    }
}
register_operation!(TeamList);
