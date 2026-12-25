//! Operation `message.record_system`: macht aus einem Termin-Ereignis der Outbox eine
//! Systemnachricht im Termin (F-010, #426). Der Worker ruft sie als Regel auf; über HTTP ist sie
//! nicht erreichbar. Die Nachricht trägt keinen Text, sondern strukturierte Parameter, die die
//! Oberfläche in der Sprache der lesenden Person darstellt.

use chronos_core::schema::JsonSchema;
use chronos_core::time::{self, Timestamp};
use chronos_core::{Change, Context, Error, ErrorCode, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{NewMessage, insert_message};
use crate::appointments::AppointmentId;

const UPDATED: &str = "appointment.updated";
const CANCELLED: &str = "appointment.cancelled";
const REINSTATED: &str = "appointment.reinstated";

/// Ereignisse, aus denen `message.record_system` eine Nachricht machen kann; der Worker
/// registriert seinen Verbraucher für genau diese.
pub const SYSTEM_MESSAGE_EVENTS: [&str; 3] = [UPDATED, CANCELLED, REINSTATED];

/// Felder von `changed`, die eine Zeitnachricht auslösen. Titel, Beschreibung und Art fehlen
/// bewusst (Entscheidung PO 2026-12-23): Sie ändern nicht, wann und wo man sein muss.
const TIME_FIELDS: [&str; 2] = ["starts_at", "ends_at"];
const LOCATION_FIELDS: [&str; 1] = ["location"];

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RecordSystemMessage {
    /// Id of the outbox event to record a system message for.
    pub event_id: i64,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct SystemMessageRecorded {
    /// `true` if this call created the message; `false` if the event needs none, the
    /// appointment is gone or the message already existed.
    pub recorded: bool,
}

pub struct MessageRecordSystem;

impl Operation for MessageRecordSystem {
    type Params = RecordSystemMessage;
    type Output = SystemMessageRecorded;
    const NAME: &'static str = "message.record_system";
    const DESCRIPTION: &'static str = "Turns one outbox event of an appointment (`appointment.updated` with a new time or location, `appointment.cancelled`, `appointment.reinstated`) into a system message in that appointment, with structured parameters instead of text. At most one message per event; repeating it creates nothing twice. Changes of only title, description or kind, and appointments that no longer exist, create nothing. Only the rule actor may run it.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RecordSystemMessage) -> Scope {
        Scope::Rule
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: RecordSystemMessage,
    ) -> Result<SystemMessageRecorded, Error> {
        let event = load_event(ctx.db(), params.event_id).await?;
        if !SYSTEM_MESSAGE_EVENTS.contains(&event.name.as_str()) {
            return Err(event_error("unsupported_event"));
        }
        let appointment = event.payload["id"]
            .as_str()
            .and_then(|id| id.parse::<Uuid>().ok())
            .map(AppointmentId::new)
            .ok_or_else(|| event_error("malformed_payload"))?;
        let Some(current) = load_appointment(ctx.db(), appointment).await? else {
            return Ok(SystemMessageRecorded { recorded: false });
        };
        let Some(message_params) = message_params(&event, &current)? else {
            return Ok(SystemMessageRecorded { recorded: false });
        };

        let author_id = ctx.principal().id();
        let message = insert_message(
            ctx.db(),
            &NewMessage::System {
                appointment_id: appointment,
                author_id,
                params: message_params,
                event_id: event.id,
                created_at: event.created_at,
            },
        )
        .await?;
        let Some(message) = message else {
            return Ok(SystemMessageRecorded { recorded: false });
        };
        ctx.record_change(Change {
            action: "message.record_system".to_owned(),
            object_kind: "message".to_owned(),
            object_id: message.id.uuid(),
            previous_state: None,
            new_state: Some(json!({ "event_id": event.id })),
            bundle_id: None,
        })?;
        Ok(SystemMessageRecorded { recorded: true })
    }
}
register_operation!(MessageRecordSystem);

struct Event {
    id: i64,
    name: String,
    payload: Value,
    created_at: Timestamp,
}

/// Der Termin jetzt; Zeit und Ort der Nachricht sind der Stand beim Verarbeiten, nicht beim
/// Ereignis (das Ereignis kennt nur die alten Werte).
struct Current {
    location: String,
    time_zone: String,
    starts_at: Timestamp,
    ends_at: Option<Timestamp>,
}

fn event_error(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "event_id")
        .with("reason", reason)
}

async fn load_event(connection: &mut PgConnection, id: i64) -> Result<Event, Error> {
    let row = sqlx::query!(
        r#"SELECT event, payload,
                  (extract(epoch FROM created_at) * 1000000)::bigint AS "created_at_micros!"
           FROM outbox WHERE id = $1"#,
        id
    )
    .fetch_optional(connection)
    .await?
    .ok_or_else(Error::not_found)?;
    Ok(Event {
        id,
        name: row.event,
        payload: row.payload,
        created_at: time::from_micros(row.created_at_micros)
            .map_err(|_| Error::new(ErrorCode::Internal).with("reason", "created_at"))?,
    })
}

/// Ohne Filter auf `deleted_at`: Auch ein gelöschter, später wiederherstellbarer Termin behält
/// seinen Verlauf. Nur eine entfernte Zeile (Bereinigung) liefert `None`.
async fn load_appointment(
    connection: &mut PgConnection,
    id: AppointmentId,
) -> Result<Option<Current>, Error> {
    let row = sqlx::query!(
        r#"SELECT location, time_zone,
                  (extract(epoch FROM starts_at) * 1000000)::bigint AS "starts_at_micros!",
                  (extract(epoch FROM ends_at) * 1000000)::bigint AS ends_at_micros
           FROM appointment WHERE id = $1"#,
        id.uuid()
    )
    .fetch_optional(connection)
    .await?;
    row.map(|row| {
        let timestamp = |micros| {
            time::from_micros(micros)
                .map_err(|_| Error::new(ErrorCode::Internal).with("reason", "appointment_time"))
        };
        Ok(Current {
            location: row.location,
            time_zone: row.time_zone,
            starts_at: timestamp(row.starts_at_micros)?,
            ends_at: row.ends_at_micros.map(timestamp).transpose()?,
        })
    })
    .transpose()
}

/// `None`, wenn das Ereignis keine Nachricht braucht.
fn message_params(event: &Event, current: &Current) -> Result<Option<Value>, Error> {
    match event.name.as_str() {
        CANCELLED => Ok(Some(json!({ "type": "cancelled" }))),
        REINSTATED => Ok(Some(json!({ "type": "reinstated" }))),
        _ => updated_params(&event.payload, current),
    }
}

fn updated_params(payload: &Value, current: &Current) -> Result<Option<Value>, Error> {
    let changed: Vec<&str> = payload["changed"]
        .as_array()
        .ok_or_else(|| event_error("malformed_payload"))?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let touches = |fields: &[&str]| fields.iter().any(|field| changed.contains(field));
    let mut params = json!({ "type": "updated" });
    if touches(&TIME_FIELDS) {
        let previous = |field: &str| {
            payload
                .get(field)
                .cloned()
                .ok_or_else(|| event_error("malformed_payload"))
        };
        params["time"] = json!({
            "starts_at": current.starts_at.to_string(),
            "ends_at": current.ends_at.map(|at| at.to_string()),
            "previous_starts_at": previous("previous_starts_at")?,
            "previous_ends_at": previous("previous_ends_at")?,
            "time_zone": current.time_zone,
        });
    }
    if touches(&LOCATION_FIELDS) {
        // Ereignisse aus der Zeit vor #426 nennen den alten Ort nicht; sie bleiben lesbar,
        // statt dauerhaft zu scheitern und in der Outbox liegen zu bleiben.
        let previous = payload["previous_location"].as_str().and_then(nullable);
        params["location"] = json!({
            "location": nullable(&current.location),
            "previous_location": previous,
        });
    }
    Ok((params.as_object().is_some_and(|map| map.len() > 1)).then_some(params))
}

/// Ein leerer Ort heißt „kein Ort“ und steht als `null` in den Parametern.
fn nullable(location: &str) -> Option<&str> {
    (!location.is_empty()).then_some(location)
}
