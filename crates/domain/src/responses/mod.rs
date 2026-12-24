//! Fachbereich „Antworten“: Rückmeldungen von Personen zu Terminen auf Datenbankebene (M-001,
//! M-003). Berechtigung und Terminprüfung gehören in die Operationen, nicht hierher.

use chronos_core::PersonId;
use chronos_core::schema::JsonSchema;
use chronos_core::time::{self, Timestamp};
use serde::Serialize;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::appointments::AppointmentId;

mod remind;
mod set;
mod summary;

pub use remind::{RemindDue, RemindersDue, ResponseRemindDue, STAGE_DAYS3, STAGE_WEEK};
pub use set::{ResponseSet, ResponseSetOperation, SetResponse};
pub use summary::{
    ResponseGroup, ResponsePerson, ResponseSummarize, ResponseSummary, SummarizeResponses,
};

/// Status of a response. There is no "open" value: a person who has not answered has no row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "chronos_core::schema::schemars")]
pub enum ResponseStatus {
    /// The person will attend.
    Accepted,
    /// The person will not attend.
    Declined,
}

impl ResponseStatus {
    const fn as_db(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::Declined => "declined",
        }
    }

    pub(crate) fn from_db(value: &str) -> Result<Self, sqlx::Error> {
        match value {
            "accepted" => Ok(Self::Accepted),
            "declined" => Ok(Self::Declined),
            other => Err(sqlx::Error::Decode(
                format!("unknown response status `{other}`").into(),
            )),
        }
    }
}

/// Identifier of a response.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ResponseId(Uuid);

impl ResponseId {
    pub const fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn uuid(self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    pub id: ResponseId,
    pub appointment_id: AppointmentId,
    pub person_id: PersonId,
    pub status: ResponseStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Setzt die Antwort der Person auf den Termin oder ändert sie. Beim Ändern bleibt `created_at`
/// erhalten und `updated_at` wird auf den Beginn der Transaktion gesetzt.
pub async fn upsert_response(
    connection: &mut PgConnection,
    appointment: AppointmentId,
    person: PersonId,
    status: ResponseStatus,
) -> Result<Response, sqlx::Error> {
    sqlx::query!(
        "INSERT INTO response (appointment_id, person_id, status) VALUES ($1, $2, $3) \
         ON CONFLICT (appointment_id, person_id) \
         DO UPDATE SET status = EXCLUDED.status, updated_at = now()",
        appointment.uuid(),
        person.uuid(),
        status.as_db(),
    )
    .execute(&mut *connection)
    .await?;
    find_response(connection, appointment, person)
        .await?
        .ok_or(sqlx::Error::RowNotFound)
}

pub async fn find_response(
    connection: &mut PgConnection,
    appointment: AppointmentId,
    person: PersonId,
) -> Result<Option<Response>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT id, appointment_id, person_id, status,
                  (extract(epoch FROM created_at) * 1000000)::bigint AS "created_at_micros!",
                  (extract(epoch FROM updated_at) * 1000000)::bigint AS "updated_at_micros!"
           FROM response WHERE appointment_id = $1 AND person_id = $2"#,
        appointment.uuid(),
        person.uuid(),
    )
    .fetch_optional(connection)
    .await?;
    row.map(|row| {
        to_response(
            row.id,
            row.appointment_id,
            row.person_id,
            &row.status,
            row.created_at_micros,
            row.updated_at_micros,
        )
    })
    .transpose()
}

/// Alle gegebenen Antworten zu einem Termin, nach Anlage und Kennung sortiert.
pub async fn list_responses_of_appointment(
    connection: &mut PgConnection,
    appointment: AppointmentId,
) -> Result<Vec<Response>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"SELECT id, appointment_id, person_id, status,
                  (extract(epoch FROM created_at) * 1000000)::bigint AS "created_at_micros!",
                  (extract(epoch FROM updated_at) * 1000000)::bigint AS "updated_at_micros!"
           FROM response WHERE appointment_id = $1 ORDER BY created_at, id"#,
        appointment.uuid(),
    )
    .fetch_all(connection)
    .await?;
    rows.into_iter()
        .map(|row| {
            to_response(
                row.id,
                row.appointment_id,
                row.person_id,
                &row.status,
                row.created_at_micros,
                row.updated_at_micros,
            )
        })
        .collect()
}

fn to_response(
    id: Uuid,
    appointment_id: Uuid,
    person_id: Uuid,
    status: &str,
    created_at_micros: i64,
    updated_at_micros: i64,
) -> Result<Response, sqlx::Error> {
    let timestamp = |micros| time::from_micros(micros).map_err(|e| sqlx::Error::Decode(e.into()));
    Ok(Response {
        id: ResponseId(id),
        appointment_id: AppointmentId::new(appointment_id),
        person_id: PersonId::new(person_id),
        status: ResponseStatus::from_db(status)?,
        created_at: timestamp(created_at_micros)?,
        updated_at: timestamp(updated_at_micros)?,
    })
}
