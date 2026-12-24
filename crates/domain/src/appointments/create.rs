//! Operation `appointment.create`: legt einen Termin der Art Treffen oder Frist/Marke in einem
//! Team an. Mitglied des Teams ist, wer dort oder in einem Unter-Team Mitglied ist (M-002).
//! Transaktion, Verlauf und Outbox trägt der Rahmen.

use chronos_core::register_operation;
use chronos_core::schema::JsonSchema;
use chronos_core::time::{self, TimeZone, Timestamp, civil};
use chronos_core::{Change, Context, Error, ErrorCode, Event, Mode, Operation, Scope};
use serde::Deserialize;
use serde_json::json;

use super::entry::get_row;
use super::{
    AppointmentDetail, AppointmentKind, DEFAULT_TIME_ZONE, NewAppointment, insert_appointment,
    validate_description, validate_location, validate_title,
};
use crate::teams::{TeamId, lock_member_team_shared};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CreateAppointment {
    /// Team the appointment belongs to; the caller must be a member of it.
    pub team_id: TeamId,
    /// `meeting` (has an end) or `deadline` (deadline or marker, has no end).
    pub kind: String,
    /// Title, 1 to 100 characters after trimming.
    pub title: String,
    /// Description, at most 2000 characters; may be empty.
    pub description: Option<String>,
    /// Location, at most 100 characters; may be empty.
    pub location: Option<String>,
    /// Start as local time in `time_zone`: `YYYY-MM-DDTHH:MM` or `YYYY-MM-DDTHH:MM:SS`, no offset.
    pub starts_local: String,
    /// End as local time, same format. Required for a meeting, not allowed for a deadline.
    pub ends_local: Option<String>,
    /// IANA time zone name; default `Europe/Berlin`.
    pub time_zone: Option<String>,
}

pub struct AppointmentCreate;

impl Operation for AppointmentCreate {
    type Params = CreateAppointment;
    type Output = AppointmentDetail;
    const NAME: &'static str = "appointment.create";
    const DESCRIPTION: &'static str = "Creates a meeting or a deadline in a team the caller is a member of (directly or through a sub-team). Local times are interpreted in the given time zone, default Europe/Berlin; a time in a daylight-saving gap is shifted forward by the length of the gap (02:30 becomes 03:30).";
    const MODE: Mode = Mode::Write;

    fn scope(_: &CreateAppointment) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: CreateAppointment,
    ) -> Result<AppointmentDetail, Error> {
        let caller = ctx.principal().id();
        // Vor jeder Feldprüfung, damit Nichtmitglieder nichts über das Team erfahren. Die geteilte
        // Sperre lässt ein gleichzeitiges `team.delete` warten, danach sieht die Prüfung es.
        if !lock_member_team_shared(ctx.db(), caller, params.team_id).await? {
            return Err(Error::not_found());
        }
        let new = validate(params)?;
        let appointment = insert_appointment(ctx.db(), &new).await?;
        let (entry, description) = get_row(ctx.db(), caller, appointment.id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)?
            .into_entry()?;
        ctx.record_change(Change {
            bundle_id: None,
            action: "appointment.create".to_owned(),
            object_kind: "appointment".to_owned(),
            object_id: appointment.id.uuid(),
            previous_state: None,
            new_state: Some(json!({
                "team_id": entry.team_id,
                "kind": entry.kind,
                "title": entry.title,
                "starts_at": entry.starts_at,
            })),
        })?;
        ctx.emit(Event {
            name: "appointment.created".to_owned(),
            payload: json!({
                "id": entry.id,
                "team_id": entry.team_id,
                "kind": entry.kind,
            }),
        })?;
        Ok(AppointmentDetail {
            appointment: entry,
            description: description.unwrap_or_default(),
        })
    }
}
register_operation!(AppointmentCreate);

fn validate(params: CreateAppointment) -> Result<NewAppointment, Error> {
    let kind =
        AppointmentKind::from_input(&params.kind).ok_or_else(|| invalid("kind", "unknown"))?;
    let title = validate_title(&params.title)?;
    let location = validate_location(params.location.as_deref().unwrap_or_default())?;
    let description = validate_description(params.description.as_deref().unwrap_or_default())?;

    let zone_name = params.time_zone.as_deref().unwrap_or(DEFAULT_TIME_ZONE);
    let zone = time::zone(zone_name).map_err(|_| invalid("time_zone", "unknown"))?;
    let starts_at = resolve("starts_local", &params.starts_local, &zone)?;
    let ends_at = match (kind, params.ends_local.as_deref()) {
        (AppointmentKind::Meeting, None) => return Err(invalid("ends_local", "required")),
        (AppointmentKind::Meeting, Some(local)) => {
            let ends_at = resolve("ends_local", local, &zone)?;
            if ends_at <= starts_at {
                return Err(invalid("ends_local", "not_after_start"));
            }
            Some(ends_at)
        }
        (AppointmentKind::Deadline, Some(_)) => return Err(invalid("ends_local", "not_allowed")),
        (AppointmentKind::Deadline, None) => None,
    };

    Ok(NewAppointment {
        team_id: params.team_id,
        kind,
        title: title.to_owned(),
        description: description.to_owned(),
        location: location.to_owned(),
        starts_at,
        ends_at,
        // Der Name der Datenbank, nicht die Schreibweise der Eingabe (jiff ignoriert Groß-
        // und Kleinschreibung).
        time_zone: zone.iana_name().unwrap_or(zone_name).to_owned(),
    })
}

pub(super) fn invalid(field: &str, reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", reason)
}

/// Form von `YYYY-MM-DDTHH:MM` und `YYYY-MM-DDTHH:MM:SS`, Ziffern und Trenner an festen
/// Stellen. jiff nähme auch Leerzeichen statt `T`, Versatz, `Z` und Sekundenbruchteile an; das
/// Format ist enger, damit das Frontend keine Zeitzonenrechnung braucht.
pub(super) fn has_local_shape(local: &str) -> bool {
    const SEPARATORS: [(usize, u8); 5] = [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':')];
    let bytes = local.as_bytes();
    matches!(bytes.len(), 16 | 19)
        && bytes.iter().enumerate().all(|(index, byte)| {
            SEPARATORS
                .iter()
                .find(|(at, _)| *at == index)
                .map_or(byte.is_ascii_digit(), |(_, separator)| byte == separator)
        })
}

pub(super) fn resolve(field: &str, local: &str, zone: &TimeZone) -> Result<Timestamp, Error> {
    if !has_local_shape(local) {
        return Err(invalid(field, "invalid"));
    }
    let local: civil::DateTime = local.parse().map_err(|_| invalid(field, "invalid"))?;
    time::resolve_local(local, zone).map_err(|_| invalid(field, "invalid"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone() -> TimeZone {
        time::zone("Europe/Berlin").unwrap()
    }

    #[test]
    fn local_times_with_or_without_seconds_are_accepted() {
        let short = resolve("starts_local", "2027-01-15T18:30", &zone()).unwrap();
        let long = resolve("starts_local", "2027-01-15T18:30:00", &zone()).unwrap();
        assert_eq!(short, long);
        assert_eq!(short.to_string(), "2027-01-15T17:30:00Z");
    }

    #[test]
    fn anything_else_is_invalid() {
        for local in [
            "",
            "2027-01-15",
            "2027-01-15 18:30",
            "2027-01-15T18:30Z",
            "2027-01-15T18:30+01",
            "2027-01-15T18:30:00.5",
            "2027-02-30T18:30",
            "2027-01-15T24:00",
            "kein Datum",
        ] {
            let error = resolve("starts_local", local, &zone()).unwrap_err();
            assert_eq!(error.params["field"], "starts_local", "{local:?}");
            assert_eq!(error.params["reason"], "invalid", "{local:?}");
        }
    }
}
