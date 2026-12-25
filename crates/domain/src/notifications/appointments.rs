//! Planer für die Termin-Ereignisse nach M-004: `appointment.created`, `appointment.updated`
//! und `appointment.cancelled` gehen an die Mitglieder des Teams (nur mit eigener Zeile, nicht die
//! der Unter-Teams), nicht an die Person, die den Termin angelegt, geändert oder abgesagt hat.
//!
//! Die Empfänger werden erst beim Planen aus der Datenbank abgeleitet, nicht im Ereignis
//! gespeichert: Wer bis dahin Mitglied geworden oder gegangen ist, zählt nach dem Stand beim
//! Planen.

use std::collections::HashSet;

use chronos_core::time::{self, Timestamp};
use chronos_core::{Error, OutboxEvent, PersonId};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Planned, Planner};
use crate::appointments::AppointmentId;
use crate::register_planner;
use crate::responses::{ResponseStatus, list_responses_of_appointment};
use crate::teams::{TeamId, person_members_of};

/// Felder, deren Änderung eine Meldung auslöst. Die Beschreibung fehlt bewusst: Sie ist lang,
/// steht nicht in der Meldung (Datenschutz) und eine Korrektur der Beschreibung ist für die
/// Eingeladenen kein Grund zur Unterbrechung. `kind` steht hier, auch wenn `appointment.update`
/// die Art heute nicht ändern kann; ändert sich das, braucht es keine zweite Stelle.
const VISIBLE_CHANGES: [&str; 5] = ["title", "starts_at", "ends_at", "location", "kind"];

/// Der Text nennt nur den Beginn; „neuer Beginn (bisher …)“ steht deshalb nur, wenn sich der
/// Beginn geändert hat. Eine Änderung allein des Endes ergäbe „Neuer Beginn: X (bisher X)“.
const TIME_CHANGES: [&str; 1] = ["starts_at"];

/// Name, den der Text verwendet, wenn der Auslöser keinen Anzeigenamen hat. Der Text selbst
/// („jemand“ / „someone“) steht im Katalog; hier bleibt nur der Merker `actor_known`.
const UNKNOWN_ACTOR: &str = "";

/// Welches Ereignis geplant wird; der Filter nach Rückmeldung braucht es.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Occasion {
    Created,
    Updated,
    Cancelled,
}

/// Der Termin zum Zeitpunkt des Planens.
struct Snapshot {
    id: AppointmentId,
    team_id: TeamId,
    team_name: String,
    kind: String,
    title: String,
    location: String,
    time_zone: String,
    starts_at: Timestamp,
    ends_at: Option<Timestamp>,
    deleted: bool,
}

pub struct AppointmentCreatedPlanner;

impl Planner for AppointmentCreatedPlanner {
    const EVENT: &'static str = "appointment.created";

    async fn plan(db: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        plan_event(db, event, Occasion::Created).await
    }
}
register_planner!(AppointmentCreatedPlanner);

pub struct AppointmentUpdatedPlanner;

impl Planner for AppointmentUpdatedPlanner {
    const EVENT: &'static str = "appointment.updated";

    async fn plan(db: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        plan_event(db, event, Occasion::Updated).await
    }
}
register_planner!(AppointmentUpdatedPlanner);

pub struct AppointmentCancelledPlanner;

impl Planner for AppointmentCancelledPlanner {
    const EVENT: &'static str = "appointment.cancelled";

    async fn plan(db: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        plan_event(db, event, Occasion::Cancelled).await
    }
}
register_planner!(AppointmentCancelledPlanner);

async fn plan_event(
    db: &mut PgConnection,
    event: &OutboxEvent,
    occasion: Occasion,
) -> Result<Vec<Planned>, Error> {
    let changed = changed_fields(&event.payload);
    if occasion == Occasion::Updated && !changed.iter().any(|f| VISIBLE_CHANGES.contains(f)) {
        return Ok(Vec::new());
    }

    let Some(id) = event.payload["id"]
        .as_str()
        .and_then(|id| id.parse::<Uuid>().ok())
        .map(AppointmentId::new)
    else {
        tracing::warn!(event_id = event.id, event = %event.name, "event without appointment id, nothing planned");
        return Ok(Vec::new());
    };
    let appointment = match load_snapshot(db, id).await? {
        Some(appointment) if !appointment.deleted => appointment,
        _ => {
            tracing::info!(event_id = event.id, event = %event.name, "appointment is gone, nothing planned");
            return Ok(Vec::new());
        }
    };

    let recipients = person_members_of(db, appointment.team_id)
        .await?
        .into_iter()
        .filter(|person| person.uuid() != event.actor)
        .collect();
    let recipients = filter_by_response(db, id, recipients, occasion).await?;

    let actor_name = actor_display_name(db, event.actor).await?;
    let params = params(
        &appointment,
        &event.payload,
        &changed,
        actor_name.as_deref(),
    );
    Ok(recipients
        .into_iter()
        .map(|recipient| Planned {
            recipient,
            params: params.clone(),
        })
        .collect())
}

/// Nimmt Empfänger heraus, die nach ihrer Rückmeldung nichts hören sollen: M-004 schickt
/// „geändert/verschoben“ nur an Eingeladene, die nicht abgesagt haben. Personen ohne Antwort und
/// mit Zusage bleiben. Die Antwort zählt nach dem Stand beim Planen, wie die Mitglieder selbst.
async fn filter_by_response(
    db: &mut PgConnection,
    appointment: AppointmentId,
    recipients: Vec<PersonId>,
    occasion: Occasion,
) -> Result<Vec<PersonId>, sqlx::Error> {
    if occasion != Occasion::Updated {
        return Ok(recipients);
    }
    let declined: HashSet<PersonId> = list_responses_of_appointment(db, appointment)
        .await?
        .into_iter()
        .filter(|response| response.status == ResponseStatus::Declined)
        .map(|response| response.person_id)
        .collect();
    Ok(recipients
        .into_iter()
        .filter(|person| !declined.contains(person))
        .collect())
}

fn changed_fields(payload: &Value) -> Vec<&str> {
    payload["changed"]
        .as_array()
        .map(|fields| fields.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// Keine Beschreibung des Termins: Sie ist lang und gehört nicht in Push und E-Mail.
fn params(
    appointment: &Snapshot,
    payload: &Value,
    changed: &[&str],
    actor_name: Option<&str>,
) -> Value {
    let mut params = json!({
        "appointment_id": appointment.id,
        "title": appointment.title,
        "starts_at": appointment.starts_at.to_string(),
        "ends_at": appointment.ends_at.map(|at| at.to_string()),
        "location": appointment.location,
        "time_zone": appointment.time_zone,
        "kind": appointment.kind,
        "changed": changed,
        "time_changed": changed.iter().any(|f| TIME_CHANGES.contains(f)),
        "actor": actor_name.unwrap_or(UNKNOWN_ACTOR),
        "actor_known": actor_name.is_some(),
        "team": appointment.team_name,
        "url": format!("/termine/{}", appointment.id.uuid()),
    });
    for field in ["previous_starts_at", "previous_ends_at"] {
        if let Some(value) = payload.get(field) {
            params[field] = value.clone();
        }
    }
    params
}

pub(super) async fn actor_display_name(
    db: &mut PgConnection,
    actor: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    let name = sqlx::query_scalar!("SELECT display_name FROM person WHERE id = $1", actor)
        .fetch_optional(db)
        .await?
        .flatten();
    Ok(name.filter(|name| !name.trim().is_empty()))
}

/// Liest den Termin ohne Löschfilter, damit ein inzwischen gelöschter Termin erkennbar ist
/// statt einen Fehler zu machen.
async fn load_snapshot(
    db: &mut PgConnection,
    id: AppointmentId,
) -> Result<Option<Snapshot>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT appointment.team_id, team.name AS team_name, appointment.kind,
                  appointment.title, appointment.location, appointment.time_zone,
                  (extract(epoch FROM appointment.starts_at) * 1000000)::bigint
                      AS "starts_at_micros!",
                  (extract(epoch FROM appointment.ends_at) * 1000000)::bigint AS ends_at_micros,
                  appointment.deleted_at IS NOT NULL AS "deleted!"
           FROM appointment
           JOIN team ON team.id = appointment.team_id
           WHERE appointment.id = $1"#,
        id.uuid()
    )
    .fetch_optional(db)
    .await?;
    row.map(|row| {
        let timestamp =
            |micros| time::from_micros(micros).map_err(|e| sqlx::Error::Decode(e.into()));
        Ok(Snapshot {
            id,
            team_id: TeamId::new(row.team_id),
            team_name: row.team_name,
            kind: row.kind,
            title: row.title,
            location: row.location,
            time_zone: row.time_zone,
            starts_at: timestamp(row.starts_at_micros)?,
            ends_at: row.ends_at_micros.map(timestamp).transpose()?,
            deleted: row.deleted,
        })
    })
    .transpose()
}
