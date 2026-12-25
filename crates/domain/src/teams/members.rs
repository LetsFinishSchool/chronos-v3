//! Operation `team.members`: die Mitgliederliste eines Teams. Nur Mitglieder dürfen sie lesen
//! (M-002); Nichtmitglieder sehen denselben Fehler wie bei einem unbekannten Team.

use chronos_core::invite_links::LINK_LIFETIME_DAYS;
use chronos_core::schema::JsonSchema;
use chronos_core::schema::schemars::{Schema, SchemaGenerator, json_schema};
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{TeamId, is_member};

/// Höchstzahl der Einträge; darüber hinaus setzt die Antwort `truncated`.
const MEMBERS_LIMIT: i64 = 500;

// Das Feld steht immer in der Antwort, auch als `null`; `#[schemars(required)]` allein ließe
// das `null` aus dem Schema fallen.
fn nullable_string(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<String>(), { "type": "null" }] })
}

/// Parameters of `team.members`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListMembers {
    /// Identifier of the team.
    pub team_id: TeamId,
}

/// A member of the team.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamMember {
    /// Identifier of the person.
    pub person_id: Uuid,
    /// Display name; `null` if the person has none, the interface then shows a replacement.
    #[schemars(required, schema_with = "nullable_string")]
    pub name: Option<String>,
    /// Whether the member is a guest (joined through a team link without an account).
    pub guest: bool,
    /// Whether this is the caller.
    #[serde(rename = "self")]
    pub is_self: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MembersListed {
    /// At most 500 members, sorted by name (case-insensitive, people without a name last),
    /// then by identifier.
    pub members: Vec<TeamMember>,
    /// Whether there are more members than listed.
    pub truncated: bool,
}

pub struct TeamMembers;

impl Operation for TeamMembers {
    type Params = ListMembers;
    type Output = MembersListed;
    const NAME: &'static str = "team.members";
    const DESCRIPTION: &'static str = "Lists the members of a team: people with their own membership in exactly this team and guests whose link is still valid. Membership is not inherited between teams, so members of sub-teams or parent teams are not listed. Every member of the team may read it; non-members, guests, unknown identifiers and deleted teams all get the same `not_found`. Sorted by name, at most 500 entries, `truncated` tells whether there are more. No e-mail addresses.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &ListMembers) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: ListMembers) -> Result<MembersListed, Error> {
        let caller = ctx.principal().id();
        if !is_member(ctx.db(), caller, params.team_id).await? {
            return Err(Error::not_found());
        }
        let mut members = member_rows(ctx.db(), params.team_id)
            .await?
            .into_iter()
            .map(|row| TeamMember {
                is_self: row.person_id == caller.uuid(),
                person_id: row.person_id,
                name: row.display_name,
                guest: row.guest,
            })
            .collect::<Vec<_>>();
        let truncated = i64::try_from(members.len()).unwrap_or(i64::MAX) > MEMBERS_LIMIT;
        members.truncate(usize::try_from(MEMBERS_LIMIT).unwrap_or(usize::MAX));
        Ok(MembersListed { members, truncated })
    }
}
register_operation!(TeamMembers);

struct MemberRow {
    person_id: Uuid,
    display_name: Option<String>,
    guest: bool,
}

/// Die Mitglieder mit eigener Zeile im lebenden Team, eines mehr als [`MEMBERS_LIMIT`], damit
/// der Aufrufer `truncated` erkennt. Gäste nur mit gültigem Link; die Bedingung folgt
/// `chronos_core::invite_links` (nicht widerrufen, Team-Link nicht abgelaufen, Ziel lebt,
/// Termin-Link bis Terminende plus [`LINK_LIFETIME_DAYS`]).
async fn member_rows(
    connection: &mut PgConnection,
    team: TeamId,
) -> Result<Vec<MemberRow>, sqlx::Error> {
    sqlx::query_as!(
        MemberRow,
        r#"SELECT person.id AS "person_id!", person.display_name,
                  person.kind = 'guest' AS "guest!"
           FROM membership
           JOIN team ON team.id = membership.team_id AND team.deleted_at IS NULL
           JOIN person ON person.id = membership.person_id
           LEFT JOIN guest ON guest.person_id = person.id
           LEFT JOIN invite_link l ON l.id = guest.link_id
           LEFT JOIN team link_team ON link_team.id = l.team_id
           LEFT JOIN appointment a ON a.id = l.appointment_id
           WHERE membership.team_id = $1
             AND (person.kind = 'person'
                  OR (person.kind = 'guest' AND l.id IS NOT NULL AND l.revoked_at IS NULL
                      AND CASE l.kind
                            WHEN 'team' THEN link_team.deleted_at IS NULL AND l.expires_at > now()
                            ELSE a.deleted_at IS NULL AND a.ends_at IS NOT NULL
                                 AND a.ends_at + $3::bigint * interval '1 hour' > now()
                          END))
           ORDER BY lower(person.display_name) NULLS LAST, person.id
           LIMIT $2"#,
        team.uuid(),
        MEMBERS_LIMIT + 1,
        LINK_LIFETIME_DAYS * 24,
    )
    .fetch_all(connection)
    .await
}
