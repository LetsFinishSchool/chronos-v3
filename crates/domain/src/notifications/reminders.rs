//! Planer für `response.reminder` (F-005, #507): Mitglieder des Teams (ohne Vererbung aus
//! Unter-Teams, K-004), die zu einem Termin des Ereignisses noch nicht geantwortet haben. Wer mehrere
//! offene Termine hat, bekommt **eine** Nachricht (QA-010).
//!
//! Termine, die seit dem Eintragen gelöscht, abgesagt oder begonnen wurden, entfallen beim
//! Planen. Die Person, die den Termin angelegt hat, ist ein Mitglied wie jedes andere.

use std::collections::BTreeMap;

use chronos_core::time::{self, Timestamp};
use chronos_core::{Error, OutboxEvent, PersonId};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Planned, Planner};
use crate::appointments::AppointmentId;
use crate::register_planner;
use crate::responses::STAGE_DAYS3;
use crate::teams::{TeamId, person_members_of};

/// So viele Termine nennt der Text einzeln, weitere nur als Anzahl (`more`). Fluent kennt keine
/// Listen, deshalb gibt es feste Parameter `title_1` bis `title_<MAX_LISTED>`; der Katalog muss
/// dieselbe Zahl behandeln.
const MAX_LISTED: usize = 3;

struct Open {
    id: AppointmentId,
    title: String,
    starts_at: Timestamp,
    days3: bool,
}

pub struct ResponseReminderPlanner;

impl Planner for ResponseReminderPlanner {
    const EVENT: &'static str = "response.reminder";

    async fn plan(db: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        let mut by_person: BTreeMap<Uuid, Vec<Open>> = BTreeMap::new();
        for (id, days3) in reminded(&event.payload) {
            let Some((team, title, starts_at)) = load_open(db, id).await? else {
                tracing::info!(event_id = event.id, appointment = %id.uuid(), "appointment is gone, started or cancelled, no reminder planned");
                continue;
            };
            let answered: Vec<Uuid> = sqlx::query_scalar!(
                "SELECT person_id FROM response WHERE appointment_id = $1",
                id.uuid()
            )
            .fetch_all(&mut *db)
            .await?;
            for member in person_members_of(db, team).await? {
                if !answered.contains(&member.uuid()) {
                    by_person.entry(member.uuid()).or_default().push(Open {
                        id,
                        title: title.clone(),
                        starts_at,
                        days3,
                    });
                }
            }
        }
        Ok(by_person
            .into_iter()
            .map(|(person, mut appointments)| {
                appointments.sort_by_key(|open| (time::micros(open.starts_at), open.id.uuid()));
                Planned {
                    recipient: PersonId::new(person),
                    params: params(&appointments),
                }
            })
            .collect())
    }
}
register_planner!(ResponseReminderPlanner);

/// Termine und Stufen aus dem Ereignis; Einträge ohne gültige Kennung werden übergangen.
fn reminded(payload: &Value) -> Vec<(AppointmentId, bool)> {
    payload["appointments"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let id = entry["id"].as_str()?.parse::<Uuid>().ok()?;
            Some((
                AppointmentId::new(id),
                entry["stage"].as_str() == Some(STAGE_DAYS3),
            ))
        })
        .collect()
}

/// Keine Beschreibung des Termins: Sie gehört nicht in Push und E-Mail. `stage` ist bei
/// gemischten Stufen die kürzere.
fn params(appointments: &[Open]) -> Value {
    let url = match appointments {
        [only] => format!("/termine/{}", only.id.uuid()),
        _ => "/termine".to_owned(),
    };
    let mut params = json!({
        "count": appointments.len(),
        "more": appointments.len().saturating_sub(MAX_LISTED),
        "stage": if appointments.iter().any(|open| open.days3) { "days3" } else { "week" },
        "url": url,
    });
    for (index, open) in appointments.iter().take(MAX_LISTED).enumerate() {
        params[format!("title_{}", index + 1)] = json!(open.title);
        params[format!("starts_at_{}", index + 1)] = json!(open.starts_at.to_string());
    }
    params
}

/// Team, Titel und Beginn eines Termins, der noch Antworten annimmt; sonst `None`.
async fn load_open(
    db: &mut PgConnection,
    id: AppointmentId,
) -> Result<Option<(TeamId, String, Timestamp)>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT team_id, title,
                  (extract(epoch FROM starts_at) * 1000000)::bigint AS "starts_at_micros!"
           FROM appointment
           WHERE id = $1 AND deleted_at IS NULL AND status <> 'cancelled' AND starts_at > now()"#,
        id.uuid()
    )
    .fetch_optional(db)
    .await?;
    row.map(|row| {
        let starts_at =
            time::from_micros(row.starts_at_micros).map_err(|e| sqlx::Error::Decode(e.into()))?;
        Ok((TeamId::new(row.team_id), row.title, starts_at))
    })
    .transpose()
}
