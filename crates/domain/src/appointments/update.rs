//! Operation `appointment.update`: ändert Titel, Beschreibung, Ort und Zeiten eines geplanten
//! Termins. Art, Team und Zeitzone sind fest. Mitglied des Teams ist, wer dort oder in einem
//! Unter-Team Mitglied ist (M-002). Transaktion, Verlauf und Outbox trägt der Rahmen.

use chronos_core::register_operation;
use chronos_core::schema::JsonSchema;
use chronos_core::time::{self, Timestamp};
use chronos_core::{Change, Context, Error, ErrorCode, Event, Mode, Operation, Scope};
use serde::Deserialize;
use serde_json::json;

use super::create::{invalid, resolve};
use super::entry::get_row;
use super::{
    Appointment, AppointmentDetail, AppointmentId, AppointmentKind, AppointmentStatus,
    find_appointment, validate_description, validate_location, validate_title,
};
use crate::teams::{TeamId, lock_member_team_shared};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct UpdateAppointment {
    /// Identifier of the appointment to change.
    pub id: AppointmentId,
    /// New title, 1 to 100 characters after trimming.
    pub title: Option<String>,
    /// New description, at most 2000 characters; an empty text clears it.
    pub description: Option<String>,
    /// New location, at most 100 characters; an empty text clears it.
    pub location: Option<String>,
    /// New start as local time in the time zone of the appointment: `YYYY-MM-DDTHH:MM` or
    /// `YYYY-MM-DDTHH:MM:SS`, no offset.
    pub starts_local: Option<String>,
    /// New end as local time, same format. Only a meeting has an end; a deadline refuses it.
    pub ends_local: Option<String>,
}

pub struct AppointmentUpdate;

impl Operation for AppointmentUpdate {
    type Params = UpdateAppointment;
    type Output = AppointmentDetail;
    const NAME: &'static str = "appointment.update";
    const DESCRIPTION: &'static str = "Changes title, description, location, start or end of a planned appointment in a team the caller is a member of (directly or through a sub-team). Omitted fields stay as they are. Kind, team and time zone cannot be changed. A cancelled appointment cannot be changed. A no-op if nothing changes.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &UpdateAppointment) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: UpdateAppointment,
    ) -> Result<AppointmentDetail, Error> {
        let caller = ctx.principal().id();
        let team_id = sqlx::query_scalar!(
            "SELECT team_id FROM appointment WHERE id = $1 AND deleted_at IS NULL",
            params.id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .map(TeamId::new)
        .ok_or_else(Error::not_found)?;
        // Vor jeder weiteren Prüfung, damit Nichtmitglieder nichts über den Termin erfahren.
        if !lock_member_team_shared(ctx.db(), caller, team_id).await? {
            return Err(Error::not_found());
        }
        // Die Sperre kommt vor dem Lesen: Gleichzeitige Änderungen melden sonst dieselbe
        // Vorher-Zeit und lassen die Kette der Verschiebungen abreißen.
        sqlx::query_scalar!(
            "SELECT id FROM appointment WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
            params.id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;
        let current = find_appointment(ctx.db(), params.id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)?;
        if current.status == AppointmentStatus::Cancelled {
            return Err(invalid("status", "cancelled"));
        }

        let merged = merge(&current, &params)?;
        let changed = merged.changed_fields(&current);
        if !changed.is_empty() {
            store(ctx, &current, &merged, &changed).await?;
        }

        let caller = ctx.principal().id();
        let (entry, description) = get_row(ctx.db(), caller, params.id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)?
            .into_entry()?;
        Ok(AppointmentDetail {
            appointment: entry,
            description: description.unwrap_or_default(),
        })
    }
}
register_operation!(AppointmentUpdate);

/// Der Termin nach dem Zusammenführen von Bestand und Eingabe.
struct Merged {
    title: String,
    description: String,
    location: String,
    starts_at: Timestamp,
    ends_at: Option<Timestamp>,
}

impl Merged {
    fn changed_fields(&self, current: &Appointment) -> Vec<&'static str> {
        [
            ("title", self.title != current.title),
            ("description", self.description != current.description),
            ("location", self.location != current.location),
            ("starts_at", self.starts_at != current.starts_at),
            ("ends_at", self.ends_at != current.ends_at),
        ]
        .into_iter()
        .filter_map(|(field, changed)| changed.then_some(field))
        .collect()
    }
}

fn merge(current: &Appointment, params: &UpdateAppointment) -> Result<Merged, Error> {
    let title = match &params.title {
        Some(title) => validate_title(title)?,
        None => &current.title,
    };
    let location = match &params.location {
        Some(location) => validate_location(location)?,
        None => &current.location,
    };
    let description = match &params.description {
        Some(description) => validate_description(description)?,
        None => &current.description,
    };

    let zone = time::zone(&current.time_zone)
        .map_err(|_| Error::new(ErrorCode::Internal).with("reason", "time_zone"))?;
    let starts_at = match &params.starts_local {
        Some(local) => resolve("starts_local", local, &zone)?,
        None => current.starts_at,
    };
    let ends_at = match (current.kind, &params.ends_local) {
        (AppointmentKind::Deadline, Some(_)) => return Err(invalid("ends_local", "not_allowed")),
        (AppointmentKind::Deadline, None) => None,
        // Ein Treffen kann sein Ende nicht verlieren; ein leerer Text wäre der Versuch.
        (AppointmentKind::Meeting, Some(local)) if local.trim().is_empty() => {
            return Err(invalid("ends_local", "required"));
        }
        (AppointmentKind::Meeting, Some(local)) => Some(resolve("ends_local", local, &zone)?),
        (AppointmentKind::Meeting, None) => current.ends_at,
    };
    if ends_at.is_some_and(|ends_at| ends_at <= starts_at) {
        return Err(invalid("ends_local", "not_after_start"));
    }

    Ok(Merged {
        title: title.to_owned(),
        description: description.to_owned(),
        location: location.to_owned(),
        starts_at,
        ends_at,
    })
}

async fn store(
    ctx: &mut Context<'_>,
    current: &Appointment,
    merged: &Merged,
    changed: &[&'static str],
) -> Result<(), Error> {
    // Die exakte Form für `timestamptz` steht im Doc von `time::micros`.
    sqlx::query!(
        "UPDATE appointment SET title = $2, description = $3, location = $4, \
             starts_at = 'epoch'::timestamptz + $5::bigint / 1000000 * interval '1 second' \
                                              + $5::bigint % 1000000 * interval '1 microsecond', \
             ends_at = 'epoch'::timestamptz + $6::bigint / 1000000 * interval '1 second' \
                                            + $6::bigint % 1000000 * interval '1 microsecond' \
         WHERE id = $1",
        current.id.uuid(),
        merged.title,
        merged.description,
        merged.location,
        time::micros(merged.starts_at),
        merged.ends_at.map(time::micros),
    )
    .execute(ctx.db())
    .await?;

    let time_changed = changed.contains(&"starts_at") || changed.contains(&"ends_at");
    // Kein Vorher-Zustand (K-004): Die Vorschau des Probelaufs nennt nur, was sich ändert.
    let mut new_state = json!({ "changed": changed });
    let mut payload = json!({
        "id": current.id,
        "team_id": current.team_id,
        "changed": changed,
    });
    if time_changed {
        new_state["starts_at"] = json!(merged.starts_at.to_string());
        new_state["ends_at"] = json!(merged.ends_at.map(|at| at.to_string()));
        payload["previous_starts_at"] = json!(current.starts_at.to_string());
        payload["previous_ends_at"] = json!(current.ends_at.map(|at| at.to_string()));
    }
    if changed.contains(&"location") {
        payload["previous_location"] = json!(current.location);
    }
    ctx.record_change(Change {
        action: "appointment.update".to_owned(),
        object_kind: "appointment".to_owned(),
        object_id: current.id.uuid(),
        previous_state: None,
        new_state: Some(new_state),
    })?;
    ctx.emit(Event {
        name: "appointment.updated".to_owned(),
        payload,
    })?;
    Ok(())
}
