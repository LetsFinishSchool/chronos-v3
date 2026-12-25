//! Operation `team.remove_member`: entfernt ein Mitglied oder einen Team-Gast aus einem Team.
//! Das Entfernen und `team.leave` teilen sich [`remove_membership`], damit die Regel für das
//! letzte Mitglied an einer Stelle steht.

use chronos_core::register_operation;
use chronos_core::schema::JsonSchema;
use chronos_core::{
    ActorKind, Change, Context, Error, ErrorCode, Event, Mode, Operation, PersonId, Scope,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{TeamId, lock_member_team};

/// Parameters of `team.remove_member`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RemoveMember {
    /// Identifier of the team.
    pub team_id: TeamId,
    /// Identifier of the person or guest to remove.
    pub person_id: PersonId,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MemberRemoved {
    pub team_id: TeamId,
    pub person_id: PersonId,
}

pub struct TeamRemoveMember;

impl Operation for TeamRemoveMember {
    type Params = RemoveMember;
    type Output = MemberRemoved;
    const NAME: &'static str = "team.remove_member";
    const DESCRIPTION: &'static str = "Removes a member or a guest from a team. Any member of the team may remove any person with their own membership in exactly this team (also themselves). Non-members, guests, unknown identifiers and deleted teams get `not_found`. A person without a membership in this team gives a `validation_error` on field `person` with reason `not_direct`; removing the last person (not guest) of the team gives reason `last_member`; guests do not count as a replacement. Sub-teams and parent teams are not touched.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RemoveMember) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: RemoveMember) -> Result<MemberRemoved, Error> {
        let caller = ctx.principal().id();
        remove_membership(ctx, params.team_id, params.person_id).await?;
        ctx.record_change(member_change(
            params.team_id,
            params.person_id,
            "team.member_remove",
        ))?;
        ctx.emit(Event {
            name: "team.member_removed".to_owned(),
            payload: json!({
                "team_id": params.team_id,
                "person_id": params.person_id,
                "removed_by": caller,
            }),
        })?;
        Ok(MemberRemoved {
            team_id: params.team_id,
            person_id: params.person_id,
        })
    }
}
register_operation!(TeamRemoveMember);

/// Verlaufseintrag zu einer entfernten Mitgliedschaft; `previous_state` dient nur der Vorschau
/// des Probelaufs.
pub(super) fn member_change(team: TeamId, person: PersonId, action: &str) -> Change {
    Change {
        bundle_id: None,
        action: action.to_owned(),
        object_kind: "team".to_owned(),
        object_id: team.uuid(),
        previous_state: Some(json!({ "person_id": person })),
        new_state: None,
    }
}

fn person_error(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "person")
        .with("reason", reason)
}

/// Löscht die eigene Zeile der Person in `membership`. Der Aufrufer muss Mitglied sein, sonst
/// `not_found`; das Team ist bis zum Ende der Transaktion gesperrt, damit zwei gleichzeitige Entfernungen nicht beide eine zweite Person
/// vorfinden. Als „letztes Mitglied“ zählen nur Personen: Gäste können das Team nicht verwalten,
/// ein Team nur mit Gästen wäre verwaist.
pub(super) async fn remove_membership(
    ctx: &mut Context<'_>,
    team: TeamId,
    person: PersonId,
) -> Result<(), Error> {
    let caller = ctx.principal().id();
    lock_member_team(ctx.db(), caller, team)
        .await?
        .ok_or_else(Error::not_found)?;

    let kind = sqlx::query_scalar!(
        r#"SELECT person.kind AS "kind!"
           FROM membership
           JOIN person ON person.id = membership.person_id
           WHERE membership.team_id = $1 AND membership.person_id = $2"#,
        team.uuid(),
        person.uuid()
    )
    .fetch_optional(ctx.db())
    .await?
    .ok_or_else(|| person_error("not_direct"))?;

    if kind == ActorKind::Person.as_db() {
        let others = sqlx::query_scalar!(
            r#"SELECT count(*) AS "count!"
               FROM membership
               JOIN person ON person.id = membership.person_id AND person.kind = 'person'
               WHERE membership.team_id = $1 AND membership.person_id <> $2"#,
            team.uuid(),
            person.uuid()
        )
        .fetch_one(ctx.db())
        .await?;
        if others == 0 {
            return Err(person_error("last_member"));
        }
    }

    sqlx::query!(
        "DELETE FROM membership WHERE team_id = $1 AND person_id = $2",
        team.uuid(),
        person.uuid()
    )
    .execute(ctx.db())
    .await?;
    Ok(())
}
