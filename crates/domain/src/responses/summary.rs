//! Operation `response.summary`: Wer hat zu einem Termin zugesagt, abgesagt oder noch nicht
//! geantwortet.

use chronos_core::schema::JsonSchema;
use chronos_core::schema::schemars::{Schema, SchemaGenerator, json_schema};
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::appointments::{AppointmentId, may_access};
use crate::teams::TeamId;

/// Höchstzahl der Personen je Liste; darüber hinaus setzt die Antwort `truncated`.
const PEOPLE_LIMIT: i64 = 500;

// Das Feld steht immer in der Antwort, auch als `null`; `#[schemars(required)]` allein ließe
// das `null` aus dem Schema fallen.
fn nullable_string(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<String>(), { "type": "null" }] })
}

/// Parameters of `response.summary`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct SummarizeResponses {
    /// Identifier of the appointment.
    pub appointment_id: AppointmentId,
}

/// A person in one of the lists.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ResponsePerson {
    /// Identifier of the person.
    pub id: Uuid,
    /// Display name; `null` if the person has none, the interface then shows a replacement.
    #[schemars(required, schema_with = "nullable_string")]
    pub display_name: Option<String>,
    /// Whether the person is a guest (joined through an invite link, no account).
    pub guest: bool,
}

/// People with the same answer.
#[derive(Debug, Default, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ResponseGroup {
    /// Number of all people with this answer, also if `people` is cut off.
    pub count: i64,
    /// At most 500 people, sorted by display name (case-insensitive), people without a name
    /// last, then by identifier.
    pub people: Vec<ResponsePerson>,
}

/// Answers to an appointment.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ResponseSummary {
    /// `false` for an appointment without an end (single point in time): nobody answers, all
    /// lists are empty.
    pub responds: bool,
    /// Whether at least one list holds fewer people than its `count`.
    pub truncated: bool,
    /// People who will attend.
    pub accepted: ResponseGroup,
    /// People who will not attend.
    pub declined: ResponseGroup,
    /// Invited people without an answer.
    pub open: ResponseGroup,
}

pub struct ResponseSummarize;

impl Operation for ResponseSummarize {
    type Params = SummarizeResponses;
    type Output = ResponseSummary;
    const NAME: &'static str = "response.summary";
    const DESCRIPTION: &'static str = "Returns who accepted, declined or has not answered an appointment, with count and names. Invited are all people who are members of the team of the appointment; answers of people who are no longer members do not count. Everyone who may see the appointment may read it: members of the team, accounts with access to this one appointment (after taking over answers from a guest link), guests with a link to it and guest members of its team. The lists are those of the members; people with only account access are not listed. Guests who answered are listed under `accepted` or `declined` with `guest: true`, they are never open. Everyone else, unknown identifiers and appointments of deleted teams all get the same `not_found`. Each list holds at most 500 people, `truncated` tells whether one was cut off.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &SummarizeResponses) -> Scope {
        Scope::Participant
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: SummarizeResponses,
    ) -> Result<ResponseSummary, Error> {
        let Some((team, responds)) = appointment_team(ctx.db(), params.appointment_id).await?
        else {
            return Err(Error::not_found());
        };
        let principal = ctx.principal();
        if !may_access(ctx.db(), &principal, params.appointment_id).await? {
            return Err(Error::not_found());
        }
        let mut summary = ResponseSummary {
            responds,
            truncated: false,
            accepted: ResponseGroup::default(),
            declined: ResponseGroup::default(),
            open: ResponseGroup::default(),
        };
        if !responds {
            return Ok(summary);
        }
        for row in invited_rows(ctx.db(), params.appointment_id, team).await? {
            let group = match row.answer.as_str() {
                "accepted" => &mut summary.accepted,
                "declined" => &mut summary.declined,
                _ => &mut summary.open,
            };
            group.count = row.total;
            group.people.push(ResponsePerson {
                id: row.person_id,
                display_name: row.display_name,
                guest: row.guest,
            });
        }
        summary.truncated = [&summary.accepted, &summary.declined, &summary.open]
            .iter()
            .any(|group| group.count > i64::try_from(group.people.len()).unwrap_or(i64::MAX));
        Ok(summary)
    }
}
register_operation!(ResponseSummarize);

/// Team des Termins und ob er ein Ende hat; `None` bei unbekanntem oder gelöschtem Termin
/// oder Team.
async fn appointment_team(
    connection: &mut PgConnection,
    appointment: AppointmentId,
) -> Result<Option<(TeamId, bool)>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT a.team_id, a.ends_at IS NOT NULL AS "responds!"
           FROM appointment a
           JOIN team ON team.id = a.team_id
           WHERE a.id = $1 AND a.deleted_at IS NULL AND team.deleted_at IS NULL"#,
        appointment.uuid()
    )
    .fetch_optional(connection)
    .await?;
    Ok(row.map(|row| (TeamId::new(row.team_id), row.responds)))
}

struct InvitedRow {
    person_id: Uuid,
    display_name: Option<String>,
    guest: bool,
    answer: String,
    total: i64,
}

/// Eingeladene (Personen mit eigener Zeile in `membership` im lebenden Team)
/// mit ihrer Antwort, `open` ohne Zeile in `response`. Je Antwort höchstens
/// [`PEOPLE_LIMIT`] Zeilen in der Anzeigereihenfolge, dazu die volle Zahl. Gäste mit Antwort kommen
/// dazu (`guest`), offen sind sie nie; Antworten von Nichtmitgliedern fehlen, weil nur von den Mitgliedern aus
/// verbunden wird.
async fn invited_rows(
    connection: &mut PgConnection,
    appointment: AppointmentId,
    team: TeamId,
) -> Result<Vec<InvitedRow>, sqlx::Error> {
    sqlx::query_as!(
        InvitedRow,
        r#"WITH invited AS (
               SELECT person.id, person.display_name, false AS guest
               FROM membership
               JOIN team ON team.id = membership.team_id AND team.deleted_at IS NULL
               JOIN person ON person.id = membership.person_id AND person.kind = 'person'
               WHERE membership.team_id = $2
             UNION ALL
               SELECT person.id, person.display_name, true AS guest
               FROM response
               JOIN person ON person.id = response.person_id AND person.kind = 'guest'
               WHERE response.appointment_id = $1
           ),
           answered AS (
               SELECT invited.id, invited.display_name, invited.guest,
                      COALESCE(response.status, 'open') AS answer
               FROM invited
               LEFT JOIN response
                      ON response.person_id = invited.id AND response.appointment_id = $1
           ),
           ranked AS (
               SELECT id, display_name, guest, answer,
                      row_number() OVER (
                          PARTITION BY answer ORDER BY lower(display_name) NULLS LAST, id
                      ) AS position,
                      count(*) OVER (PARTITION BY answer) AS total
               FROM answered
           )
           SELECT id AS "person_id!", display_name, guest AS "guest!", answer AS "answer!", total AS "total!"
           FROM ranked
           WHERE position <= $3
           ORDER BY answer, position"#,
        appointment.uuid(),
        team.uuid(),
        PEOPLE_LIMIT,
    )
    .fetch_all(connection)
    .await
}
