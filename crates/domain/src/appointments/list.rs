//! Operation `appointment.list`: kommende oder vergangene Termine der Teams der aufrufenden
//! Person.

use chronos_core::schema::JsonSchema;
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};

use super::access::linked_appointment;
use super::entry::{AppointmentEntry, LIST_LIMIT, list_rows};
use crate::teams::teams_of;

/// Parameters of `appointment.list`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListAppointments {
    /// `false` (default): appointments that have not ended yet, soonest first. `true`:
    /// appointments that are over, most recent first.
    #[serde(default)]
    pub past: bool,
}

/// Appointments of the calling person, at most 200.
#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct AppointmentsListed {
    /// Entries without description, in the order described on the operation.
    pub appointments: Vec<AppointmentEntry>,
    /// Whether there are more appointments than the at most 200 returned.
    pub truncated: bool,
}

pub struct AppointmentList;

impl Operation for AppointmentList {
    type Params = ListAppointments;
    type Output = AppointmentsListed;
    const NAME: &'static str = "appointment.list";
    const DESCRIPTION: &'static str = "Lists the appointments of the teams the calling person is a member of (not those of their sub-teams or parent teams): upcoming ones by default, past ones with `past`. At most 200 entries, `truncated` tells whether there are more. Guests with an appointment link get only that appointment, guest members of a team the appointments of that team (not of its sub-teams or parent). Descriptions are not included.";
    const MODE: Mode = Mode::Read;

    // Wie bei `team.list`: Gäste sehen die Termine ihres konkreten Teams; die Abfrage nimmt die
    // Person aus dem Principal, es gibt keinen Parameter für eine fremde Person.
    fn scope(_: &ListAppointments) -> Scope {
        Scope::Participant
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: ListAppointments,
    ) -> Result<AppointmentsListed, Error> {
        let principal = ctx.principal();
        let person = principal.id();
        let only: Vec<_> = linked_appointment(ctx.db(), &principal)
            .await?
            .map(|id| id.uuid())
            .into_iter()
            .collect();
        let teams: Vec<_> = teams_of(ctx.db(), person)
            .await?
            .into_iter()
            .map(|team| team.id.uuid())
            .collect();
        let mut rows = list_rows(ctx.db(), person, &teams, &only, params.past).await?;
        let limit = usize::try_from(LIST_LIMIT).unwrap_or(usize::MAX);
        let truncated = rows.len() > limit;
        rows.truncate(limit);
        let appointments = rows
            .into_iter()
            .map(|row| row.into_entry().map(|(entry, _)| entry))
            .collect::<Result<_, _>>()?;
        Ok(AppointmentsListed {
            appointments,
            truncated,
        })
    }
}
register_operation!(AppointmentList);
