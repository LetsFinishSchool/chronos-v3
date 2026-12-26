//! Operation `appointment.get`: ein Termin mit allen Angaben.

use chronos_core::schema::JsonSchema;
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};

use super::entry::{AppointmentEntry, get_row};
use super::{AppointmentId, may_access};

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
    const DESCRIPTION: &'static str = "Returns one appointment with all details, including its description. Members of the team, accounts with access to this one appointment (after taking over answers from a guest link), guests with a valid link to this appointment and guest members of its team may read it; everyone else, unknown identifiers and appointments of deleted teams all get the same `not_found`.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &GetAppointment) -> Scope {
        Scope::Participant
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: GetAppointment,
    ) -> Result<AppointmentDetail, Error> {
        let principal = ctx.principal();
        // Zuerst der Zugriff: Wer nicht darf, sieht auch bei einem defekten Datensatz nichts
        // anderes als `not_found`. Keine Zeilensperre, Lesen läuft schreibgeschützt.
        if !may_access(ctx.db(), &principal, params.id).await? {
            return Err(Error::not_found());
        }
        let row = get_row(ctx.db(), principal.id(), params.id)
            .await?
            .ok_or_else(Error::not_found)?;
        let (appointment, description) = row.into_entry()?;
        Ok(AppointmentDetail {
            appointment,
            description: description.unwrap_or_default(),
        })
    }
}
register_operation!(AppointmentGet);
