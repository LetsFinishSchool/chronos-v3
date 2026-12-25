//! Fachbereich „Teams und Mitglieder“: Typen und Abfragen für `team` und `membership`
//! (M-001, K-001). Die Funktionen laufen auf der Verbindung des Kontexts (`Context::db`).

use chronos_core::schema::JsonSchema;
use chronos_core::{Error, ErrorCode, PersonId};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

mod add_member;
mod create;
mod delete;
mod delete_preview;
mod leave;
mod list;
mod members;
mod membership;
mod purge;
mod remove_member;
mod rename;
mod restore;
mod tree;

pub use add_member::{
    AddCandidate, AddCandidatesListed, AddMember, ListAddCandidates, MemberAdded,
    TeamAddCandidates, TeamAddMember,
};
pub use create::{CreateTeam, TeamCreate, TeamCreated};
pub use delete::{DeleteTeam, DeletedTeams, TeamDelete, TeamDeleted, delete_team_tree};
pub use delete_preview::{PreviewTeamDelete, TeamDeletePreview, TeamDeletePreviewOperation};
pub use leave::{LeaveTeam, TeamLeave, TeamLeft};
pub use list::{ListTeams, TeamEntry, TeamList, TeamsListed};
pub use members::{ListMembers, MembersListed, TeamMember, TeamMembers};
pub use membership::{
    LockedDeletedTeam, is_member, is_member_including_deleted, lock_deleted_team, lock_member_team,
    lock_member_team_shared, person_members_of, teams_of,
};
pub use purge::{DELETION_RETENTION_DAYS, PurgeExpiredTeams, TeamPurgeExpired, TeamsPurged};
pub use remove_member::{MemberRemoved, RemoveMember, TeamRemoveMember};
pub use rename::{RenameTeam, TeamRename, TeamRenamed};
pub use restore::{RestoreTeam, TeamRestore, TeamRestored};
pub use tree::{ancestors_of, descendants_of};

/// Höchstlänge eines Teamnamens in Unicode-Zeichen; dieselbe Grenze erzwingt die Datenbank.
pub const TEAM_NAME_MAX_CHARS: usize = 32;

/// Prüft einen Teamnamen und gibt ihn getrimmt zurück. Gezählt werden Unicode-Zeichen wie bei
/// `char_length` in PostgreSQL.
pub fn validate_name(name: &str) -> Result<&str, Error> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(name_error("empty"));
    }
    if trimmed.chars().count() > TEAM_NAME_MAX_CHARS {
        return Err(name_error("too_long").with("max", TEAM_NAME_MAX_CHARS.to_string()));
    }
    Ok(trimmed)
}

fn name_error(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "name")
        .with("reason", reason)
}

/// Identifier of a team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamId(Uuid);

impl TeamId {
    pub const fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn uuid(self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Team {
    pub id: TeamId,
    pub name: String,
    pub parent_team_id: Option<TeamId>,
}

/// Ein Team im Wald einer Person (`team.list`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TeamNode {
    pub id: TeamId,
    pub name: String,
    pub parent_team_id: Option<TeamId>,
}

/// Legt ein Team an, ohne `parent` als Wurzel-Team. Ob das Elternteam existiert und der
/// Aufrufer dort Mitglied ist, prüft der Aufrufer (siehe [`lock_member_team_shared`]).
pub async fn create_team(
    connection: &mut PgConnection,
    name: &str,
    parent: Option<TeamId>,
) -> Result<Team, sqlx::Error> {
    let row = sqlx::query!(
        "INSERT INTO team (name, parent_team_id) VALUES ($1, $2) \
         RETURNING id, name, parent_team_id",
        name,
        parent.map(TeamId::uuid)
    )
    .fetch_one(connection)
    .await?;
    Ok(Team {
        id: TeamId(row.id),
        name: row.name,
        parent_team_id: row.parent_team_id.map(TeamId),
    })
}

pub async fn find_team(
    connection: &mut PgConnection,
    id: TeamId,
) -> Result<Option<Team>, sqlx::Error> {
    let row = sqlx::query!(
        "SELECT id, name, parent_team_id FROM team WHERE id = $1 AND deleted_at IS NULL",
        id.uuid()
    )
    .fetch_optional(connection)
    .await?;
    Ok(row.map(|row| Team {
        id: TeamId(row.id),
        name: row.name,
        parent_team_id: row.parent_team_id.map(TeamId),
    }))
}

/// Legt die Mitgliedschaft an. Gibt `false` zurück, wenn die Person schon Mitglied ist. Bei einem
/// gelöschten Team schlägt der Aufruf mit `sqlx::Error::RowNotFound` fehl.
pub async fn add_member(
    connection: &mut PgConnection,
    team: TeamId,
    person: PersonId,
) -> Result<bool, sqlx::Error> {
    // FOR SHARE hält das Team bis zum Ende der Transaktion am Leben: `delete_team_tree` würde
    // sonst zwischen Prüfung und Einfügen löschen.
    sqlx::query_scalar!(
        "SELECT id FROM team WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
        team.uuid()
    )
    .fetch_one(&mut *connection)
    .await?;
    let result = sqlx::query!(
        "INSERT INTO membership (person_id, team_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        person.uuid(),
        team.uuid()
    )
    .execute(connection)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Rohe Mitgliedszeilen des Teams. Anders als [`is_member`] zählt das auch Gäste, deren Link
/// widerrufen oder abgelaufen ist; wer wissen will, wer gerade Mitglied ist, fragt `is_member`.
pub async fn members_of(
    connection: &mut PgConnection,
    team: TeamId,
) -> Result<Vec<PersonId>, sqlx::Error> {
    let rows = sqlx::query_scalar!(
        "SELECT membership.person_id FROM membership \
         JOIN team ON team.id = membership.team_id \
         WHERE membership.team_id = $1 AND team.deleted_at IS NULL \
         ORDER BY membership.person_id",
        team.uuid()
    )
    .fetch_all(connection)
    .await?;
    Ok(rows.into_iter().map(PersonId::new).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reason(name: &str) -> String {
        let error = validate_name(name).unwrap_err();
        assert_eq!(error.code, ErrorCode::ValidationError);
        assert_eq!(error.params["field"], "name");
        error.params["reason"].clone()
    }

    #[test]
    fn trims_surrounding_whitespace() {
        assert_eq!(validate_name("  Jugendchor \t").unwrap(), "Jugendchor");
    }

    #[test]
    fn rejects_empty_and_whitespace_only_names() {
        assert_eq!(reason(""), "empty");
        assert_eq!(reason(" \t\n "), "empty");
    }

    #[test]
    fn rejects_33_characters() {
        let error = validate_name(&"a".repeat(33)).unwrap_err();
        assert_eq!(error.params["reason"], "too_long");
        assert_eq!(error.params["max"], "32");
    }

    #[test]
    fn accepts_32_characters_including_multibyte() {
        assert!(validate_name(&"a".repeat(32)).is_ok());
        assert!(validate_name(&"ä".repeat(32)).is_ok());
        assert!(validate_name(&"😀".repeat(32)).is_ok());
        assert_eq!(reason(&"😀".repeat(33)), "too_long");
    }

    #[test]
    fn counts_characters_after_trimming() {
        assert!(validate_name(&format!(" {} ", "a".repeat(32))).is_ok());
    }
}
