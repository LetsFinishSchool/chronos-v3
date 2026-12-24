//! Operation `history.list`: der Änderungsverlauf eines Teams oder eines Termins für alle
//! Mitglieder des Teams.

use chronos_core::schema::JsonSchema;
use chronos_core::schema::schemars::{Schema, SchemaGenerator, json_schema};
use chronos_core::time;
use chronos_core::{Context, Error, ErrorCode, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::appointments::AppointmentId;
use crate::teams::{TeamId, is_member};

const DEFAULT_LIMIT: u32 = 50;
const MAX_LIMIT: u32 = 100;

// Die Felder stehen immer in der Antwort, auch als `null`; `#[schemars(required)]` allein ließe
// das `null` aus dem Schema fallen.
fn nullable_string(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<String>(), { "type": "null" }] })
}

fn nullable_uuid(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<Uuid>(), { "type": "null" }] })
}

fn nullable_i64(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<i64>(), { "type": "null" }] })
}

/// Whose history to read.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "chronos_core::schema::schemars")]
pub enum HistorySubject {
    /// The history of a team with all appointments of the team (not of its sub-teams).
    Team(TeamId),
    /// The history of one appointment, with its responses.
    Appointment(AppointmentId),
}

/// Parameters of `history.list`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListHistory {
    /// Exactly one of `{ "team": id }` or `{ "appointment": id }`.
    pub subject: HistorySubject,
    /// Cursor of the page after: the `next_before` value of the previous answer (the `id` of
    /// the last entry delivered). Without it the newest entries are returned.
    #[serde(default)]
    pub before: Option<i64>,
    /// Number of entries per page, 1 to 100; default 50.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// Kind of the actor of a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "chronos_core::schema::schemars")]
pub enum HistoryActorKind {
    /// A person.
    Person,
    /// A guest.
    Guest,
    /// A rule (work done by the system).
    Rule,
}

impl HistoryActorKind {
    fn from_db(value: &str) -> Result<Self, sqlx::Error> {
        match value {
            "person" => Ok(Self::Person),
            "guest" => Ok(Self::Guest),
            "rule" => Ok(Self::Rule),
            other => Err(sqlx::Error::Decode(
                format!("unknown actor kind `{other}`").into(),
            )),
        }
    }
}

/// Who made a change.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct HistoryActor {
    /// Identifier of the actor.
    pub id: Uuid,
    /// Person, guest or rule.
    pub kind: HistoryActorKind,
    /// Display name; `null` if the actor has none, the interface then shows a replacement.
    #[schemars(required, schema_with = "nullable_string")]
    pub display_name: Option<String>,
}

/// One change.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct HistoryEntry {
    /// Identifier of the entry; ascending in time.
    pub id: i64,
    /// Time of the change as RFC 3339 timestamp in UTC.
    pub occurred_at: String,
    /// Kind of change, for example `team.rename` or `appointment.cancel`; a machine-readable
    /// string, not translated.
    pub action: String,
    /// `team`, `appointment` or `response`.
    pub object_kind: String,
    /// Identifier of the changed object; for `response` the identifier of the appointment.
    pub object_id: Uuid,
    /// Current name of the team or title of the appointment (for `response` the title of the
    /// appointment); `null` if the object cannot be resolved any more.
    #[schemars(required, schema_with = "nullable_string")]
    pub object_name: Option<String>,
    /// Who made the change.
    pub actor: HistoryActor,
    /// Entries with the same identifier belong to one action (for example a deletion with
    /// its sub-teams); `null` for a single change.
    #[schemars(required, schema_with = "nullable_uuid")]
    pub bundle_id: Option<Uuid>,
}

/// One page of the history.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct HistoryPage {
    /// Entries, newest first.
    pub entries: Vec<HistoryEntry>,
    /// Whether there are older entries than the last one of this page.
    pub truncated: bool,
    /// Cursor for the next (older) page, to pass as `before`; `null` if there is none.
    #[schemars(required, schema_with = "nullable_i64")]
    pub next_before: Option<i64>,
}

pub struct HistoryList;

impl Operation for HistoryList {
    type Params = ListHistory;
    type Output = HistoryPage;
    const NAME: &'static str = "history.list";
    const DESCRIPTION: &'static str = "Returns the change history of a team or an appointment, newest first, a page at a time. Members of the team (directly or through a sub-team) may read it; non-members, unknown identifiers and deleted teams or appointments all get the same `not_found`. The history of a team holds the changes of the team and of all its appointments including responses and deleted appointments, but not of its sub-teams; the history of an appointment holds the changes of the appointment and its responses. Each entry names the actor, the time and the kind of change (`action`); the history keeps no earlier state, so no old values are shown. `limit` is 1 to 100 (default 50); `truncated` and `next_before` tell whether and how to fetch the next page with `before`.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &ListHistory) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: ListHistory) -> Result<HistoryPage, Error> {
        let person = ctx.principal().id();
        // Zuerst die Mitgliedschaft, noch vor der Prüfung der übrigen Parameter: Ein
        // Nichtmitglied sieht nur `not_found`. Keine Zeilensperre, Lesen läuft in einer
        // schreibgeschützten Transaktion.
        let team = match params.subject {
            HistorySubject::Team(team) => team,
            HistorySubject::Appointment(appointment) => appointment_team(ctx.db(), appointment)
                .await?
                .ok_or_else(Error::not_found)?,
        };
        if !is_member(ctx.db(), person, team).await? {
            return Err(Error::not_found());
        }
        let limit = params.limit.unwrap_or(DEFAULT_LIMIT);
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(Error::new(ErrorCode::ValidationError)
                .with("field", "limit")
                .with("reason", "invalid")
                .with("max", MAX_LIMIT.to_string()));
        }

        let fetch = i64::from(limit) + 1;
        let mut entries = match params.subject {
            HistorySubject::Team(team) => {
                entries_of_team(ctx.db(), team, params.before, fetch).await?
            }
            HistorySubject::Appointment(appointment) => {
                entries_of_appointment(ctx.db(), appointment, params.before, fetch).await?
            }
        };
        let truncated = entries.len() > limit as usize;
        entries.truncate(limit as usize);
        let next_before = truncated
            .then(|| entries.last().map(|entry| entry.id))
            .flatten();
        Ok(HistoryPage {
            entries,
            truncated,
            next_before,
        })
    }
}
register_operation!(HistoryList);

/// Team des Termins; `None` bei unbekanntem oder gelöschtem Termin oder Team.
async fn appointment_team(
    connection: &mut PgConnection,
    appointment: AppointmentId,
) -> Result<Option<TeamId>, sqlx::Error> {
    let team = sqlx::query_scalar!(
        r#"SELECT a.team_id
           FROM appointment a
           JOIN team ON team.id = a.team_id
           WHERE a.id = $1 AND a.deleted_at IS NULL AND team.deleted_at IS NULL"#,
        appointment.uuid()
    )
    .fetch_optional(connection)
    .await?;
    Ok(team.map(TeamId::new))
}

struct Row {
    id: i64,
    occurred_at_micros: i64,
    action: String,
    object_kind: String,
    object_id: Uuid,
    object_name: Option<String>,
    actor_id: Uuid,
    actor_kind: String,
    actor_name: Option<String>,
    bundle_id: Option<Uuid>,
}

impl TryFrom<Row> for HistoryEntry {
    type Error = sqlx::Error;

    fn try_from(row: Row) -> Result<Self, sqlx::Error> {
        let occurred_at = time::from_micros(row.occurred_at_micros)
            .map_err(|error| sqlx::Error::Decode(error.into()))?;
        Ok(Self {
            id: row.id,
            occurred_at: occurred_at.to_string(),
            action: row.action,
            object_kind: row.object_kind,
            object_id: row.object_id,
            object_name: row.object_name,
            actor: HistoryActor {
                id: row.actor_id,
                kind: HistoryActorKind::from_db(&row.actor_kind)?,
                display_name: row.actor_name,
            },
            bundle_id: row.bundle_id,
        })
    }
}

/// Einträge des Teams selbst und aller seiner Termine (auch gelöschter), nicht der
/// Unter-Teams. Zwei Zweige, die je den Index `history_object_idx` nutzen, statt eines `OR`.
async fn entries_of_team(
    connection: &mut PgConnection,
    team: TeamId,
    before: Option<i64>,
    fetch: i64,
) -> Result<Vec<HistoryEntry>, sqlx::Error> {
    let rows = sqlx::query_as!(
        Row,
        r#"WITH found AS (
               SELECT h.id FROM history h
               WHERE h.object_kind = 'team' AND h.object_id = $1
                 AND ($2::bigint IS NULL OR h.id < $2)
             UNION ALL
               SELECT h.id FROM appointment a
               JOIN history h ON h.object_kind IN ('appointment', 'response')
                             AND h.object_id = a.id
               WHERE a.team_id = $1 AND ($2::bigint IS NULL OR h.id < $2)
           ),
           page AS (SELECT id FROM found ORDER BY id DESC LIMIT $3)
           SELECT h.id AS "id!",
                  (extract(epoch FROM h.occurred_at) * 1000000)::bigint AS "occurred_at_micros!",
                  h.action AS "action!", h.object_kind AS "object_kind!",
                  h.object_id AS "object_id!",
                  COALESCE(t.name, a.title) AS object_name,
                  h.actor AS "actor_id!", p.kind AS "actor_kind!",
                  p.display_name AS actor_name, h.bundle_id
           FROM page
           JOIN history h ON h.id = page.id
           JOIN person p ON p.id = h.actor
           LEFT JOIN team t ON h.object_kind = 'team' AND t.id = h.object_id
           LEFT JOIN appointment a
                  ON h.object_kind IN ('appointment', 'response') AND a.id = h.object_id
           ORDER BY h.id DESC"#,
        team.uuid(),
        before,
        fetch,
    )
    .fetch_all(connection)
    .await?;
    rows.into_iter().map(HistoryEntry::try_from).collect()
}

/// Einträge des Termins und seiner Antworten (Antworten tragen die Terminkennung).
async fn entries_of_appointment(
    connection: &mut PgConnection,
    appointment: AppointmentId,
    before: Option<i64>,
    fetch: i64,
) -> Result<Vec<HistoryEntry>, sqlx::Error> {
    let rows = sqlx::query_as!(
        Row,
        r#"SELECT h.id AS "id!",
                  (extract(epoch FROM h.occurred_at) * 1000000)::bigint AS "occurred_at_micros!",
                  h.action AS "action!", h.object_kind AS "object_kind!",
                  h.object_id AS "object_id!",
                  a.title AS object_name,
                  h.actor AS "actor_id!", p.kind AS "actor_kind!",
                  p.display_name AS actor_name, h.bundle_id
           FROM history h
           JOIN person p ON p.id = h.actor
           LEFT JOIN appointment a ON a.id = h.object_id
           WHERE h.object_kind IN ('appointment', 'response') AND h.object_id = $1
             AND ($2::bigint IS NULL OR h.id < $2)
           ORDER BY h.id DESC
           LIMIT $3"#,
        appointment.uuid(),
        before,
        fetch,
    )
    .fetch_all(connection)
    .await?;
    rows.into_iter().map(HistoryEntry::try_from).collect()
}
