//! Operation `appointment.get`: ein Termin mit allen Angaben.

use chronos_core::schema::JsonSchema;
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};

use super::entry::{AppointmentEntry, get_row};
use super::{AppointmentId, has_appointment_access};
use crate::teams::{TeamId, is_member};

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct GetAppointment {
    /// Identifier of the appointment.
    pub id: AppointmentId,
}

/// An appointment with all details.
#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AppointmentDetail {
    #[serde(flatten)]
    pub appointment: AppointmentEntry,
    /// Free-text description; may be empty.
    pub description: String,
}

pub struct AppointmentGet;

impl Operation for AppointmentGet {
    type Params = GetAppointment;
    type Output = AppointmentDetail;
    const NAME: &'static str = "appointment.get";
    const DESCRIPTION: &'static str = "Returns one appointment with all details, including its description. Members of the team and accounts with access to this one appointment (after taking over answers from a guest link) may read it; non-members, unknown identifiers and appointments of deleted teams all get the same `not_found`.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &GetAppointment) -> Scope {
        Scope::Public
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: GetAppointment,
    ) -> Result<AppointmentDetail, Error> {
        let person = ctx.principal().id();
        let row = get_row(ctx.db(), person, params.id)
            .await?
            .ok_or_else(Error::not_found)?;
        // Zuerst die Berechtigung: Wer weder Mitglied ist noch Termin-Zugang hat, soll auch bei
        // einem defekten Datensatz nichts anderes als `not_found` sehen. Keine Zeilensperre,
        // Lesen läuft in einer schreibgeschützten Transaktion.
        if !is_member(ctx.db(), person, TeamId::new(row.team_id)).await?
            && !has_appointment_access(ctx.db(), person, params.id).await?
        {
            return Err(Error::not_found());
        }
        let (appointment, description) = row.into_entry()?;
        Ok(AppointmentDetail {
            appointment,
            description: description.unwrap_or_default(),
        })
    }
}
register_operation!(AppointmentGet);
