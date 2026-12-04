//! Fachbereich „Teams und Mitglieder“: Typen und Abfragen für `team` und `membership`
//! (M-001, K-001). Die Funktionen laufen auf der Verbindung des Kontexts (`Context::db`).

use chronos_core::PersonId;
use sqlx::PgConnection;
use uuid::Uuid;

/// Höchstlänge eines Teamnamens in Unicode-Zeichen; dieselbe Grenze erzwingt die Datenbank.
pub const TEAM_NAME_MAX_CHARS: usize = 32;

/// Identifier of a team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

pub async fn create_team(connection: &mut PgConnection, name: &str) -> Result<Team, sqlx::Error> {
    let row = sqlx::query!(
        "INSERT INTO team (name) VALUES ($1) RETURNING id, name, parent_team_id",
        name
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
        "SELECT id, name, parent_team_id FROM team WHERE id = $1",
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

/// Legt die Mitgliedschaft an. Gibt `false` zurück, wenn die Person schon Mitglied ist.
pub async fn add_member(
    connection: &mut PgConnection,
    team: TeamId,
    person: PersonId,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "INSERT INTO membership (person_id, team_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        person.uuid(),
        team.uuid()
    )
    .execute(connection)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn members_of(
    connection: &mut PgConnection,
    team: TeamId,
) -> Result<Vec<PersonId>, sqlx::Error> {
    let rows = sqlx::query_scalar!(
        "SELECT person_id FROM membership WHERE team_id = $1 ORDER BY person_id",
        team.uuid()
    )
    .fetch_all(connection)
    .await?;
    Ok(rows.into_iter().map(PersonId::new).collect())
}
