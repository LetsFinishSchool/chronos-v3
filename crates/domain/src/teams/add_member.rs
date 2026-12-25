//! Operationen `team.add_candidates` und `team.add_member` (#460): Mitglieder des Oberteams direkt
//! einem Unter-Team hinzufügen. Direktes Hinzufügen gibt es nur für Unter-Teams und nur für
//! Personen (keine Gäste), die selbst Mitglied des direkten Oberteams sind; Wurzel-Teams
//! bekommen Mitglieder nur über einen Link. Der Aufrufer muss Mitglied des Unter-Teams selbst
//! sein, die Mitgliedschaft wird nicht zwischen Teams vererbt (M-002).

use chronos_core::schema::JsonSchema;
use chronos_core::schema::schemars::{Schema, SchemaGenerator, json_schema};
use chronos_core::{
    Change, Context, Error, ErrorCode, Event, Mode, Operation, PersonId, Scope, register_operation,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{TeamId, lock_member_team_shared};

/// Höchstzahl der Kandidaten; darüber hinaus setzt die Antwort `truncated`.
const CANDIDATES_LIMIT: i64 = 200;

fn nullable_string(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<String>(), { "type": "null" }] })
}

fn field_error(field: &str, reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", reason)
}

/// Sperrt das Team geteilt und liefert sein Elternteil. `not_found` für Nichtmitglieder,
/// Gäste, unbekannte und gelöschte Teams; `no_parent` für ein Wurzel-Team.
async fn parent_of_member_team(ctx: &mut Context<'_>, team: TeamId) -> Result<TeamId, Error> {
    let caller = ctx.principal().id();
    if !lock_member_team_shared(ctx.db(), caller, team).await? {
        return Err(Error::not_found());
    }
    let parent = sqlx::query_scalar!(
        "SELECT parent_team_id FROM team WHERE id = $1 AND deleted_at IS NULL",
        team.uuid()
    )
    .fetch_optional(ctx.db())
    .await?
    .ok_or_else(Error::not_found)?;
    parent
        .map(TeamId::new)
        .ok_or_else(|| field_error("team_id", "no_parent"))
}

/// Parameters of `team.add_candidates`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListAddCandidates {
    /// Identifier of the sub-team the people would be added to.
    pub team_id: TeamId,
    /// Optional search text: part of the display name, case-insensitive.
    #[serde(default)]
    pub query: Option<String>,
}

/// A person who can be added.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AddCandidate {
    /// Identifier of the person.
    pub person_id: Uuid,
    /// Display name; `null` if the person has none, the interface then shows a replacement.
    #[schemars(required, schema_with = "nullable_string")]
    pub name: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AddCandidatesListed {
    /// At most 200 people, sorted by name (case-insensitive, people without a name last), then
    /// by identifier.
    pub candidates: Vec<AddCandidate>,
    /// Whether there are more candidates than listed.
    pub truncated: bool,
}

pub struct TeamAddCandidates;

impl Operation for TeamAddCandidates {
    type Params = ListAddCandidates;
    type Output = AddCandidatesListed;
    const NAME: &'static str = "team.add_candidates";
    const DESCRIPTION: &'static str = "Lists the people who can be added directly to a sub-team: members (people, never guests) of its direct parent team who do not have their own membership in the sub-team yet. Only for sub-teams: a root team gives a `validation_error` on field `team_id` with reason `no_parent`. Every member of the sub-team itself may call it; non-members, guests, unknown identifiers and deleted teams all get the same `not_found`. Optional `query` filters by part of the display name, ignoring case. Sorted by name, at most 200 entries, `truncated` tells whether there are more. No e-mail addresses.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &ListAddCandidates) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: ListAddCandidates,
    ) -> Result<AddCandidatesListed, Error> {
        let caller = ctx.principal().id();
        if !super::is_member(ctx.db(), caller, params.team_id).await? {
            return Err(Error::not_found());
        }
        let parent = sqlx::query_scalar!(
            "SELECT parent_team_id FROM team WHERE id = $1 AND deleted_at IS NULL",
            params.team_id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?
        .ok_or_else(|| field_error("team_id", "no_parent"))?;
        let query = params.query.as_deref().map(str::trim).unwrap_or_default();
        let mut candidates = candidate_rows(ctx.db(), params.team_id, TeamId::new(parent), query)
            .await?
            .into_iter()
            .map(|(person_id, name)| AddCandidate { person_id, name })
            .collect::<Vec<_>>();
        let limit = usize::try_from(CANDIDATES_LIMIT).unwrap_or(usize::MAX);
        let truncated = candidates.len() > limit;
        candidates.truncate(limit);
        Ok(AddCandidatesListed {
            candidates,
            truncated,
        })
    }
}
register_operation!(TeamAddCandidates);

/// Personen mit eigener Zeile im lebenden Elternteil, ohne eigene Zeile im Team, eine mehr als
/// [`CANDIDATES_LIMIT`]. Ein leerer Suchtext trifft alle; `position` statt `LIKE`, damit `%` und
/// `_` im Suchtext keine Platzhalter sind.
async fn candidate_rows(
    connection: &mut PgConnection,
    team: TeamId,
    parent: TeamId,
    query: &str,
) -> Result<Vec<(Uuid, Option<String>)>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT person.id AS "person_id!", person.display_name
           FROM membership
           JOIN team ON team.id = membership.team_id AND team.deleted_at IS NULL
           JOIN person ON person.id = membership.person_id AND person.kind = 'person'
           WHERE membership.team_id = $2
             AND NOT EXISTS (SELECT 1 FROM membership own
                             WHERE own.team_id = $1 AND own.person_id = person.id)
             AND ($3 = '' OR position(lower($3) IN lower(coalesce(person.display_name, ''))) > 0)
           ORDER BY lower(person.display_name) NULLS LAST, person.id
           LIMIT $4"#,
        team.uuid(),
        parent.uuid(),
        query,
        CANDIDATES_LIMIT + 1,
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.person_id, row.display_name))
        .collect())
}

/// Parameters of `team.add_member`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AddMember {
    /// Identifier of the sub-team.
    pub team_id: TeamId,
    /// Identifier of the person to add; must be a member of the parent team.
    pub person_id: PersonId,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MemberAdded {
    pub team_id: TeamId,
    pub person_id: PersonId,
    /// `false` if the person already had their own membership in the team; nothing changed then.
    pub added: bool,
}

pub struct TeamAddMember;

impl Operation for TeamAddMember {
    type Params = AddMember;
    type Output = MemberAdded;
    const NAME: &'static str = "team.add_member";
    const DESCRIPTION: &'static str = "Adds a person directly to a sub-team. Only for sub-teams (a root team gives a `validation_error` on field `team_id` with reason `no_parent`; root teams are joined by link only) and only people who are members of the direct parent team: any other person, a guest or an unknown identifier gives a `validation_error` on field `person` with reason `not_in_parent`. The caller must have their own membership in the sub-team; non-members, guests, unknown identifiers and deleted teams get `not_found`. Adding a person who is already a member changes nothing and answers `added: false`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &AddMember) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: AddMember) -> Result<MemberAdded, Error> {
        let caller = ctx.principal().id();
        let parent = parent_of_member_team(ctx, params.team_id).await?;

        // Die Mitgliedschaft im Oberteam bleibt bis zum Ende der Transaktion bestehen:
        // `team.remove_member` und `team.leave` löschen die Zeile erst nach dem Warten.
        let in_parent = sqlx::query_scalar!(
            r#"SELECT EXISTS (
                   SELECT 1 FROM (
                       SELECT membership.person_id
                       FROM membership
                       JOIN person ON person.id = membership.person_id AND person.kind = 'person'
                       WHERE membership.team_id = $1 AND membership.person_id = $2
                       FOR SHARE OF membership
                   ) locked
               ) AS "in_parent!""#,
            parent.uuid(),
            params.person_id.uuid()
        )
        .fetch_one(ctx.db())
        .await?;
        if !in_parent {
            return Err(field_error("person", "not_in_parent"));
        }

        let added = super::add_member(ctx.db(), params.team_id, params.person_id).await?;
        if added {
            ctx.record_change(Change {
                bundle_id: None,
                action: "team.member_add".to_owned(),
                object_kind: "team".to_owned(),
                object_id: params.team_id.uuid(),
                previous_state: None,
                new_state: Some(json!({ "person_id": params.person_id })),
            })?;
            ctx.emit(Event {
                name: "team.member_added".to_owned(),
                payload: json!({
                    "team_id": params.team_id,
                    "person_id": params.person_id,
                    "via": "direct",
                    "added_by": caller,
                }),
            })?;
        }
        Ok(MemberAdded {
            team_id: params.team_id,
            person_id: params.person_id,
            added,
        })
    }
}
register_operation!(TeamAddMember);
