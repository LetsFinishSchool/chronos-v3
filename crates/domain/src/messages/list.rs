//! Operation `message.list`: die Nachrichten eines Termins für alle Mitglieder des Teams.

use std::collections::{HashMap, HashSet};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chronos_core::schema::JsonSchema;
use chronos_core::schema::schemars::{Schema, SchemaGenerator, json_schema};
use chronos_core::time;
use chronos_core::{Context, Error, ErrorCode, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Message, MessageCursor, MessageId, MessageKind, list_messages_of_appointment};
use crate::appointments::AppointmentId;
use crate::teams::{TeamId, is_member};

const DEFAULT_LIMIT: u32 = 50;
const MAX_LIMIT: u32 = 100;

// Die Felder stehen immer in der Antwort, auch als `null`; `#[schemars(required)]` allein ließe
// das `null` aus dem Schema fallen.
fn nullable_string(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<String>(), { "type": "null" }] })
}

fn nullable_author(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<MessageAuthor>(), { "type": "null" }] })
}

fn nullable_object(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<serde_json::Map<String, Value>>(), { "type": "null" }] })
}

/// Parameters of `message.list`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListMessages {
    /// Identifier of the appointment.
    pub appointment_id: AppointmentId,
    /// Opaque cursor of the page before: the `older` value of the previous answer. Without it
    /// the newest messages are returned.
    #[serde(default)]
    pub before: Option<String>,
    /// Number of messages per page, 1 to 100; default 50.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// Author of a user message.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MessageAuthor {
    /// Identifier of the person.
    pub id: Uuid,
    /// Display name; `null` if the person has none, the interface then shows a replacement.
    #[schemars(required, schema_with = "nullable_string")]
    pub display_name: Option<String>,
}

/// A message of an appointment as members see it.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MessageEntry {
    /// Identifier of the message.
    pub id: MessageId,
    /// Written by a person (`user`) or generated from an event (`system`).
    pub kind: MessageKind,
    /// Author of a user message; `null` for a system message.
    #[schemars(required, schema_with = "nullable_author")]
    pub author: Option<MessageAuthor>,
    /// Text of a user message; `null` for a system message and for a deleted message.
    #[schemars(required, schema_with = "nullable_string")]
    pub body: Option<String>,
    /// Parameters of the template of a system message; `null` for a user message.
    #[schemars(required, schema_with = "nullable_object")]
    pub params: Option<Value>,
    /// Creation time as RFC 3339 timestamp in UTC.
    pub created_at: String,
    /// `true` for the placeholder of a deleted message; `body` is then `null`.
    pub deleted: bool,
    /// Whether the calling person wrote the message.
    pub mine: bool,
    /// Whether the calling person has reported the message.
    pub reported_by_me: bool,
}

/// One page of messages.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MessagePage {
    /// Messages in ascending order of creation (oldest first).
    pub messages: Vec<MessageEntry>,
    /// Whether there are messages older than the first one of this page.
    pub has_older: bool,
    /// Cursor for the page before, to pass as `before`; `null` if there is none.
    #[schemars(required, schema_with = "nullable_string")]
    pub older: Option<String>,
}

pub struct MessageList;

impl Operation for MessageList {
    type Params = ListMessages;
    type Output = MessagePage;
    const NAME: &'static str = "message.list";
    const DESCRIPTION: &'static str = "Returns the messages of an appointment, a page at a time. Members of the team (directly or through a sub-team) may read them; non-members, unknown identifiers, deleted appointments and appointments of deleted teams all get the same `not_found`. The newest `limit` messages (default 50, at most 100) come in ascending order, oldest first; `has_older` and `older` tell whether and how to fetch the page before with `before`. A deleted message stays in place as a placeholder (`deleted`, no `body`). `mine` marks messages of the caller, `reported_by_me` those the caller has reported.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &ListMessages) -> Scope {
        Scope::Public
    }

    async fn run(ctx: &mut Context<'_>, params: ListMessages) -> Result<MessagePage, Error> {
        let person = ctx.principal().id();
        // Zuerst die Mitgliedschaft, noch vor der Prüfung der übrigen Parameter: Ein
        // Nichtmitglied sieht nur `not_found`. Keine Zeilensperre, Lesen läuft in einer
        // schreibgeschützten Transaktion.
        let team = appointment_team(ctx.db(), params.appointment_id)
            .await?
            .ok_or_else(Error::not_found)?;
        if !is_member(ctx.db(), person, team).await? {
            return Err(Error::not_found());
        }
        let limit = params.limit.unwrap_or(DEFAULT_LIMIT);
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(invalid("limit").with("max", MAX_LIMIT.to_string()));
        }
        let before = params
            .before
            .as_deref()
            .map(|cursor| decode_cursor(cursor).ok_or_else(|| invalid("before")))
            .transpose()?;

        let mut messages =
            list_messages_of_appointment(ctx.db(), params.appointment_id, before, limit + 1)
                .await?;
        let has_older = messages.len() > limit as usize;
        if has_older {
            messages.remove(0);
        }
        let older = has_older
            .then(|| messages.first().map(|first| encode_cursor(first.into())))
            .flatten();
        let names = author_names(ctx.db(), &messages).await?;
        let reported = reported_by(ctx.db(), person.uuid(), &messages).await?;
        let messages = messages
            .into_iter()
            .map(|message| entry(message, person.uuid(), &names, &reported))
            .collect();
        Ok(MessagePage {
            messages,
            has_older,
            older,
        })
    }
}
register_operation!(MessageList);

fn invalid(field: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", "invalid")
}

fn encode_cursor(cursor: MessageCursor) -> String {
    URL_SAFE_NO_PAD.encode(format!(
        "{}.{}",
        time::micros(cursor.created_at),
        cursor.id.uuid()
    ))
}

fn decode_cursor(text: &str) -> Option<MessageCursor> {
    let bytes = URL_SAFE_NO_PAD.decode(text).ok()?;
    let (micros, id) = std::str::from_utf8(&bytes).ok()?.split_once('.')?;
    Some(MessageCursor {
        created_at: time::from_micros(micros.parse().ok()?).ok()?,
        id: MessageId::new(id.parse().ok()?),
    })
}

pub(super) fn entry(
    message: Message,
    caller: Uuid,
    names: &HashMap<Uuid, Option<String>>,
    reported: &HashSet<Uuid>,
) -> MessageEntry {
    let author = message.author_id.uuid();
    let user = message.kind == MessageKind::User;
    MessageEntry {
        id: message.id,
        kind: message.kind,
        author: user.then(|| MessageAuthor {
            id: author,
            display_name: names.get(&author).cloned().flatten(),
        }),
        body: message.body,
        params: message.params,
        created_at: message.created_at.to_string(),
        deleted: message.deleted_at.is_some(),
        mine: user && author == caller,
        reported_by_me: reported.contains(&message.id.uuid()),
    }
}

/// Team des Termins; `None` bei unbekanntem oder gelöschtem Termin oder Team.
async fn appointment_team(
    connection: &mut PgConnection,
    appointment: AppointmentId,
) -> Result<Option<TeamId>, sqlx::Error> {
    let team = sqlx::query_scalar!(
        r#"SELECT a.team_id
           FROM appointment a
           JOIN team ON team.id = a.team_id
           WHERE a.id = $1 AND a.deleted_at IS NULL AND team.deleted_at IS NULL"#,
        appointment.uuid()
    )
    .fetch_optional(connection)
    .await?;
    Ok(team.map(TeamId::new))
}

async fn author_names(
    connection: &mut PgConnection,
    messages: &[Message],
) -> Result<HashMap<Uuid, Option<String>>, sqlx::Error> {
    let ids: Vec<Uuid> = messages
        .iter()
        .filter(|message| message.kind == MessageKind::User)
        .map(|message| message.author_id.uuid())
        .collect();
    let rows = sqlx::query!(
        "SELECT id, display_name FROM person WHERE id = ANY($1)",
        &ids
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.id, row.display_name))
        .collect())
}

/// Kennungen der Nachrichten dieser Seite, die die Person gemeldet hat.
async fn reported_by(
    connection: &mut PgConnection,
    person: Uuid,
    messages: &[Message],
) -> Result<HashSet<Uuid>, sqlx::Error> {
    let ids: Vec<Uuid> = messages.iter().map(|message| message.id.uuid()).collect();
    let rows = sqlx::query_scalar!(
        "SELECT message_id FROM message_report WHERE reporter_id = $1 AND message_id = ANY($2)",
        person,
        &ids
    )
    .fetch_all(connection)
    .await?;
    Ok(rows.into_iter().collect())
}
