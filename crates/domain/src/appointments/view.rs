use chronos_core::schema::JsonSchema;
use chronos_core::schema::schemars::{Schema, SchemaGenerator, json_schema};
use chronos_core::time::{self, Timestamp};
use chronos_core::{Error, ErrorCode};
use serde::Serialize;

use super::{Appointment, AppointmentId, AppointmentKind, AppointmentStatus};
use crate::teams::TeamId;

fn nullable_string(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<String>(), { "type": "null" }] })
}

/// An appointment as operations return it. Shared by `appointment.create` and the read
/// operations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AppointmentView {
    pub id: AppointmentId,
    pub team_id: TeamId,
    pub kind: AppointmentKind,
    pub status: AppointmentStatus,
    pub title: String,
    pub description: String,
    pub location: String,
    /// Start as a UTC instant, RFC 3339 (`2027-03-28T01:30:00Z`).
    pub starts_at: String,
    /// End as a UTC instant; `null` for a deadline.
    #[schemars(required, schema_with = "nullable_string")]
    pub ends_at: Option<String>,
    /// IANA name of the time zone the appointment was planned in.
    pub time_zone: String,
    /// Start as local time in `time_zone`, `YYYY-MM-DDTHH:MM:SS` without offset.
    pub starts_local: String,
    /// End as local time in `time_zone`; `null` for a deadline.
    #[schemars(required, schema_with = "nullable_string")]
    pub ends_local: Option<String>,
}

impl AppointmentView {
    pub fn new(appointment: &Appointment) -> Result<Self, Error> {
        let zone = time::zone(&appointment.time_zone).map_err(|error| {
            Error::new(ErrorCode::Internal)
                .with("reason", "unknown_time_zone")
                .with("time_zone", error.name())
        })?;
        let local = |instant: Timestamp| zone.to_datetime(instant).to_string();
        Ok(Self {
            id: appointment.id,
            team_id: appointment.team_id,
            kind: appointment.kind,
            status: appointment.status,
            title: appointment.title.clone(),
            description: appointment.description.clone(),
            location: appointment.location.clone(),
            starts_at: appointment.starts_at.to_string(),
            ends_at: appointment.ends_at.map(|instant| instant.to_string()),
            time_zone: appointment.time_zone.clone(),
            starts_local: local(appointment.starts_at),
            ends_local: appointment.ends_at.map(local),
        })
    }
}
