//! Fachbereich „Termine“: Typen, Prüfregeln sowie Anlegen und Lesen eines Termins auf
//! Datenbankebene (M-001, M-003, K-007) sowie die Operationen `appointment.list`,
//! `appointment.get`, `appointment.create`, `appointment.update`, `appointment.cancel`,
//! `appointment.reinstate`, `appointment.delete` und `appointment.restore`.

use chronos_core::schema::JsonSchema;
use chronos_core::time::{self, Timestamp};
use chronos_core::{Error, ErrorCode};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::teams::TeamId;

mod access;
mod cancel;
mod create;
mod delete;
mod entry;
mod get;
mod list;
mod reinstate;
mod restore;
mod update;

pub use access::{
    grant_appointment_access, has_appointment_access, lock_appointment_access_shared, may_access,
};
pub use cancel::{AppointmentCancel, CancelAppointment};
pub use create::{AppointmentCreate, CreateAppointment};
pub use delete::{
    AppointmentDelete, AppointmentDeleted, DeleteAppointment, DeletedAppointment,
    delete_appointment, delete_appointments_of_teams, restore_appointments_of_teams,
};
pub use entry::AppointmentEntry;
pub use get::{AppointmentDetail, AppointmentGet, GetAppointment};
pub use list::{AppointmentList, AppointmentsListed, ListAppointments};
pub use reinstate::{AppointmentReinstate, ReinstateAppointment};
pub use restore::{AppointmentRestore, AppointmentRestored, RestoreAppointment};
pub use update::{AppointmentUpdate, UpdateAppointment};

/// Höchstlänge des Titels in Unicode-Zeichen; dieselbe Grenze erzwingt die Datenbank.
pub const TITLE_MAX_CHARS: usize = 100;
pub const LOCATION_MAX_CHARS: usize = 100;
pub const DESCRIPTION_MAX_CHARS: usize = 2000;
pub const DEFAULT_TIME_ZONE: &str = "Europe/Berlin";

/// Prüft einen Titel und gibt ihn getrimmt zurück. Gezählt werden Unicode-Zeichen wie bei
/// `char_length` in PostgreSQL.
pub fn validate_title(title: &str) -> Result<&str, Error> {
    validate_text("title", title, TITLE_MAX_CHARS, false)
}

/// Wie [`validate_title`]; ein leerer Ort ist erlaubt.
pub fn validate_location(location: &str) -> Result<&str, Error> {
    validate_text("location", location, LOCATION_MAX_CHARS, true)
}

/// Wie [`validate_title`]; eine leere Beschreibung ist erlaubt.
pub fn validate_description(description: &str) -> Result<&str, Error> {
    validate_text("description", description, DESCRIPTION_MAX_CHARS, true)
}

fn validate_text<'a>(
    field: &str,
    value: &'a str,
    max: usize,
    may_be_empty: bool,
) -> Result<&'a str, Error> {
    let trimmed = value.trim();
    if trimmed.is_empty() && !may_be_empty {
        return Err(text_error(field, "empty"));
    }
    if trimmed.chars().count() > max {
        return Err(text_error(field, "too_long").with("max", max.to_string()));
    }
    Ok(trimmed)
}

fn text_error(field: &str, reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", reason)
}

/// Identifier of an appointment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AppointmentId(Uuid);

impl AppointmentId {
    pub const fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn uuid(self) -> Uuid {
        self.0
    }
}

/// Kind of an appointment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "chronos_core::schema::schemars")]
pub enum AppointmentKind {
    /// Has a start and an end.
    Meeting,
    /// Deadline or marker: a single point in time, no end.
    Deadline,
}

impl AppointmentKind {
    const fn as_db(self) -> &'static str {
        match self {
            Self::Meeting => "meeting",
            Self::Deadline => "deadline",
        }
    }

    fn from_db(value: &str) -> Result<Self, sqlx::Error> {
        match value {
            "meeting" => Ok(Self::Meeting),
            "deadline" => Ok(Self::Deadline),
            other => Err(unknown_value("kind", other)),
        }
    }

    fn from_input(value: &str) -> Option<Self> {
        Self::from_db(value).ok()
    }
}

/// Status of an appointment. Whether it is over follows from its end and is not stored (M-003).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "chronos_core::schema::schemars")]
pub enum AppointmentStatus {
    Planned,
    /// Called off; it stays visible, flagged as cancelled.
    Cancelled,
}

impl AppointmentStatus {
    fn from_db(value: &str) -> Result<Self, sqlx::Error> {
        match value {
            "planned" => Ok(Self::Planned),
            "cancelled" => Ok(Self::Cancelled),
            other => Err(unknown_value("status", other)),
        }
    }
}

fn unknown_value(column: &str, value: &str) -> sqlx::Error {
    sqlx::Error::Decode(format!("unknown appointment {column} `{value}`").into())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Appointment {
    pub id: AppointmentId,
    pub team_id: TeamId,
    pub kind: AppointmentKind,
    pub title: String,
    pub description: String,
    pub location: String,
    pub starts_at: Timestamp,
    pub ends_at: Option<Timestamp>,
    /// Name der Zeitzone (IANA), in der der Termin geplant wurde (K-007).
    pub time_zone: String,
    pub status: AppointmentStatus,
}

/// Ein neuer Termin; er beginnt immer als geplant. Die Prüfregeln (`validate_*`) laufen in den
/// Operationen, hier schützt nur die Datenbank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewAppointment {
    pub team_id: TeamId,
    pub kind: AppointmentKind,
    pub title: String,
    pub description: String,
    pub location: String,
    pub starts_at: Timestamp,
    pub ends_at: Option<Timestamp>,
    pub time_zone: String,
}

pub async fn insert_appointment(
    connection: &mut PgConnection,
    appointment: &NewAppointment,
) -> Result<Appointment, sqlx::Error> {
    // Die exakte Form für `timestamptz` steht im Doc von `time::micros`.
    let id = sqlx::query_scalar!(
        "INSERT INTO appointment \
             (team_id, kind, title, description, location, starts_at, ends_at, time_zone) \
         VALUES ($1, $2, $3, $4, $5, \
             'epoch'::timestamptz + $6::bigint / 1000000 * interval '1 second' \
                                  + $6::bigint % 1000000 * interval '1 microsecond', \
             'epoch'::timestamptz + $7::bigint / 1000000 * interval '1 second' \
                                  + $7::bigint % 1000000 * interval '1 microsecond', \
             $8) \
         RETURNING id",
        appointment.team_id.uuid(),
        appointment.kind.as_db(),
        appointment.title,
        appointment.description,
        appointment.location,
        time::micros(appointment.starts_at),
        appointment.ends_at.map(time::micros),
        appointment.time_zone,
    )
    .fetch_one(&mut *connection)
    .await?;
    find_appointment(connection, AppointmentId(id))
        .await?
        .ok_or(sqlx::Error::RowNotFound)
}

pub async fn find_appointment(
    connection: &mut PgConnection,
    id: AppointmentId,
) -> Result<Option<Appointment>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT id, team_id, kind, title, description, location, time_zone, status,
                  (extract(epoch FROM starts_at) * 1000000)::bigint AS "starts_at_micros!",
                  (extract(epoch FROM ends_at) * 1000000)::bigint AS ends_at_micros
           FROM appointment WHERE id = $1 AND deleted_at IS NULL"#,
        id.uuid()
    )
    .fetch_optional(connection)
    .await?;
    row.map(|row| {
        let timestamp =
            |micros| time::from_micros(micros).map_err(|e| sqlx::Error::Decode(e.into()));
        Ok(Appointment {
            id: AppointmentId(row.id),
            team_id: TeamId::new(row.team_id),
            kind: AppointmentKind::from_db(&row.kind)?,
            title: row.title,
            description: row.description,
            location: row.location,
            starts_at: timestamp(row.starts_at_micros)?,
            ends_at: row.ends_at_micros.map(timestamp).transpose()?,
            time_zone: row.time_zone,
            status: AppointmentStatus::from_db(&row.status)?,
        })
    })
    .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reason(error: &Error) -> &str {
        assert_eq!(error.code, ErrorCode::ValidationError);
        &error.params["reason"]
    }

    #[test]
    fn title_is_trimmed_and_must_not_be_empty() {
        assert_eq!(validate_title("  Probe \t").unwrap(), "Probe");
        for title in ["", " \t\n "] {
            let error = validate_title(title).unwrap_err();
            assert_eq!(error.params["field"], "title");
            assert_eq!(reason(&error), "empty");
        }
    }

    #[test]
    fn location_and_description_may_be_empty() {
        assert_eq!(validate_location("  ").unwrap(), "");
        assert_eq!(validate_description("").unwrap(), "");
    }

    #[test]
    fn limit_counts_characters_after_trimming() {
        for (validate, field, max) in [
            (
                validate_title as fn(&str) -> Result<&str, Error>,
                "title",
                100,
            ),
            (validate_location, "location", 100),
            (validate_description, "description", 2000),
        ] {
            for unit in ["a", "ä", "😀"] {
                assert!(validate(&unit.repeat(max)).is_ok(), "{field} {unit}");
                assert!(validate(&format!(" {} ", unit.repeat(max))).is_ok());
                let error = validate(&unit.repeat(max + 1)).unwrap_err();
                assert_eq!(error.params["field"], field);
                assert_eq!(reason(&error), "too_long");
                assert_eq!(error.params["max"], max.to_string());
            }
        }
    }

    #[test]
    fn default_time_zone_is_known() {
        assert!(time::zone(DEFAULT_TIME_ZONE).is_ok());
    }
}
