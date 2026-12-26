//! Gemeinsamer Antworttyp von `appointment.list` und `appointment.get` samt Abfragen.

use chronos_core::schema::JsonSchema;
use chronos_core::schema::schemars::{Schema, SchemaGenerator, json_schema};
use chronos_core::time::{self, Timestamp};
use chronos_core::{Error, ErrorCode};
use serde::Serialize;
use sqlx::PgConnection;
use uuid::Uuid;

use chronos_core::PersonId;

use super::{AppointmentId, AppointmentKind, AppointmentStatus};
use crate::responses::ResponseStatus;
use crate::teams::TeamId;

/// Format of the `*_local` fields: local time without offset.
const LOCAL_FORMAT: &str = "%Y-%m-%dT%H:%M:%S";

// Das Feld steht immer in der Antwort, auch als `null`; `#[schemars(required)]` allein ließe
// das `null` aus dem Schema fallen.
fn nullable_string(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<String>(), { "type": "null" }] })
}

fn nullable_response_status(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<ResponseStatus>(), { "type": "null" }] })
}

/// An appointment as members see it.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AppointmentEntry {
    /// Identifier of the appointment.
    pub id: AppointmentId,
    /// Team the appointment belongs to.
    pub team_id: TeamId,
    /// Name of that team.
    pub team_name: String,
    /// Meeting (with end) or deadline (single point in time).
    pub kind: AppointmentKind,
    /// Planned or cancelled.
    pub status: AppointmentStatus,
    /// Title, 1 to 100 characters.
    pub title: String,
    /// Location; may be empty.
    pub location: String,
    /// Start as RFC 3339 timestamp in UTC.
    pub starts_at: String,
    /// End as RFC 3339 timestamp in UTC; `null` for a deadline.
    #[schemars(required, schema_with = "nullable_string")]
    pub ends_at: Option<String>,
    /// IANA name of the time zone the appointment was planned in.
    pub time_zone: String,
    /// Start in the time zone of the appointment, `YYYY-MM-DDTHH:MM:SS`.
    pub starts_local: String,
    /// End in the time zone of the appointment, `YYYY-MM-DDTHH:MM:SS`; `null` for a deadline.
    #[schemars(required, schema_with = "nullable_string")]
    pub ends_local: Option<String>,
    /// Answer of the calling person; `null` if they have not answered (or the appointment asks
    /// for no answer).
    #[schemars(required, schema_with = "nullable_response_status")]
    pub my_response: Option<ResponseStatus>,
}

/// Row of the shared queries; `description` is only filled by `appointment.get`.
pub(super) struct Row {
    id: Uuid,
    pub(super) team_id: Uuid,
    team_name: String,
    kind: String,
    status: String,
    title: String,
    description: Option<String>,
    location: String,
    time_zone: String,
    starts_at_micros: i64,
    ends_at_micros: Option<i64>,
    my_response: Option<String>,
}

fn invalid(what: &str) -> Error {
    Error::new(ErrorCode::Internal).with("reason", what)
}

impl Row {
    pub(super) fn into_entry(self) -> Result<(AppointmentEntry, Option<String>), Error> {
        let zone = time::zone(&self.time_zone).map_err(|_| invalid("time_zone"))?;
        let timestamp = |micros| time::from_micros(micros).map_err(|_| invalid("timestamp"));
        let local = |at: Timestamp| zone.to_datetime(at).strftime(LOCAL_FORMAT).to_string();
        let starts_at = timestamp(self.starts_at_micros)?;
        let ends_at = self.ends_at_micros.map(timestamp).transpose()?;
        let entry = AppointmentEntry {
            id: AppointmentId::new(self.id),
            team_id: TeamId::new(self.team_id),
            team_name: self.team_name,
            kind: AppointmentKind::from_db(&self.kind).map_err(|_| invalid("kind"))?,
            status: AppointmentStatus::from_db(&self.status).map_err(|_| invalid("status"))?,
            title: self.title,
            location: self.location,
            starts_at: starts_at.to_string(),
            ends_at: ends_at.map(|at| at.to_string()),
            time_zone: self.time_zone,
            starts_local: local(starts_at),
            ends_local: ends_at.map(local),
            my_response: self
                .my_response
                .map(|status| ResponseStatus::from_db(&status).map_err(|_| invalid("response")))
                .transpose()?,
        };
        Ok((entry, self.description))
    }
}

/// Maximum number of entries `appointment.list` returns.
pub(super) const LIST_LIMIT: i64 = 200;

/// Upcoming (`past = false`) or past appointments of the given teams. One more than
/// [`LIST_LIMIT`] rows are fetched so the caller can tell whether there would be more.
pub(super) async fn list_rows(
    connection: &mut PgConnection,
    person: PersonId,
    teams: &[Uuid],
    appointments: &[Uuid],
    past: bool,
) -> Result<Vec<Row>, sqlx::Error> {
    // Zwei Abfragen statt einer mit `CASE` in `ORDER BY`: Die Richtung der Sortierung ist
    // sonst nicht ohne dynamisches SQL wählbar.
    if past {
        sqlx::query_as!(
            Row,
            r#"SELECT a.id, a.team_id, team.name AS team_name, a.kind, a.status, a.title,
                      NULL::text AS description, a.location, a.time_zone,
                      (extract(epoch FROM a.starts_at) * 1000000)::bigint AS "starts_at_micros!",
                      (extract(epoch FROM a.ends_at) * 1000000)::bigint AS ends_at_micros,
                      r.status AS "my_response?"
               FROM appointment a
               JOIN team ON team.id = a.team_id
               LEFT JOIN response r ON r.appointment_id = a.id AND r.person_id = $3
               WHERE (a.team_id = ANY($1) OR a.id = ANY($4)) AND a.deleted_at IS NULL AND team.deleted_at IS NULL
                 AND COALESCE(a.ends_at, a.starts_at) < now()
               ORDER BY a.starts_at DESC, a.id
               LIMIT $2"#,
            teams,
            LIST_LIMIT + 1,
            person.uuid(),
            appointments
        )
        .fetch_all(connection)
        .await
    } else {
        sqlx::query_as!(
            Row,
            r#"SELECT a.id, a.team_id, team.name AS team_name, a.kind, a.status, a.title,
                      NULL::text AS description, a.location, a.time_zone,
                      (extract(epoch FROM a.starts_at) * 1000000)::bigint AS "starts_at_micros!",
                      (extract(epoch FROM a.ends_at) * 1000000)::bigint AS ends_at_micros,
                      r.status AS "my_response?"
               FROM appointment a
               JOIN team ON team.id = a.team_id
               LEFT JOIN response r ON r.appointment_id = a.id AND r.person_id = $3
               WHERE (a.team_id = ANY($1) OR a.id = ANY($4)) AND a.deleted_at IS NULL AND team.deleted_at IS NULL
                 AND COALESCE(a.ends_at, a.starts_at) >= now()
               ORDER BY a.starts_at, a.id
               LIMIT $2"#,
            teams,
            LIST_LIMIT + 1,
            person.uuid(),
            appointments
        )
        .fetch_all(connection)
        .await
    }
}

pub(super) async fn get_row(
    connection: &mut PgConnection,
    person: PersonId,
    id: AppointmentId,
) -> Result<Option<Row>, sqlx::Error> {
    sqlx::query_as!(
        Row,
        r#"SELECT a.id, a.team_id, team.name AS team_name, a.kind, a.status, a.title,
                  a.description, a.location, a.time_zone,
                  (extract(epoch FROM a.starts_at) * 1000000)::bigint AS "starts_at_micros!",
                  (extract(epoch FROM a.ends_at) * 1000000)::bigint AS ends_at_micros,
                  r.status AS "my_response?"
           FROM appointment a
           JOIN team ON team.id = a.team_id
           LEFT JOIN response r ON r.appointment_id = a.id AND r.person_id = $2
           WHERE a.id = $1 AND a.deleted_at IS NULL AND team.deleted_at IS NULL"#,
        id.uuid(),
        person.uuid()
    )
    .fetch_optional(connection)
    .await
}
