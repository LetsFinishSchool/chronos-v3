//! Fachbereich „Nachrichten“: Nachrichten zu Terminen auf Datenbankebene (M-001). Berechtigung,
//! Terminprüfung und die Operationen gehören nicht hierher; `insert_message` prüft den Text
//! nicht, die Datenbank schützt (die Operationen rufen [`validate_body`]).

use chronos_core::schema::JsonSchema;
use chronos_core::time::{self, Timestamp};
use chronos_core::{Error, ErrorCode, PersonId};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::appointments::AppointmentId;

mod delete;
mod list;
mod post;
mod record_system;
mod report;

pub use delete::{DeleteMessage, MessageDelete, MessageDeleted};
pub use list::{ListMessages, MessageAuthor, MessageEntry, MessageList, MessagePage};
pub use post::{MessagePost, PostMessage};
pub use record_system::{
    MessageRecordSystem, RecordSystemMessage, SYSTEM_MESSAGE_EVENTS, SystemMessageRecorded,
};
pub use report::{
    MessageReport, MessageReported, REASON_MAX_CHARS, ReportMessage, validate_reason,
};

/// Höchstlänge einer Nutzernachricht in Unicode-Zeichen; dieselbe Grenze erzwingt die Datenbank.
pub const BODY_MAX_CHARS: usize = 2000;

/// Prüft den Text einer Nutzernachricht und gibt ihn getrimmt zurück. Gezählt werden
/// Unicode-Zeichen wie bei `char_length` in PostgreSQL.
pub fn validate_body(body: &str) -> Result<&str, Error> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Err(body_error("empty"));
    }
    if trimmed.chars().count() > BODY_MAX_CHARS {
        return Err(body_error("too_long").with("max", BODY_MAX_CHARS.to_string()));
    }
    Ok(trimmed)
}

fn body_error(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "body")
        .with("reason", reason)
}

/// Identifier of a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MessageId(Uuid);

impl MessageId {
    pub const fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn uuid(self) -> Uuid {
        self.0
    }
}

/// Kind of a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "chronos_core::schema::schemars")]
pub enum MessageKind {
    /// Written by a person.
    User,
    /// Generated from an event; the text comes from a template and its parameters.
    System,
}

impl MessageKind {
    pub(crate) fn from_db(value: &str) -> Result<Self, sqlx::Error> {
        match value {
            "user" => Ok(Self::User),
            "system" => Ok(Self::System),
            other => Err(sqlx::Error::Decode(
                format!("unknown message kind `{other}`").into(),
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub id: MessageId,
    pub appointment_id: AppointmentId,
    /// Bei einer Systemnachricht die feste Regel-Person.
    pub author_id: PersonId,
    pub kind: MessageKind,
    /// `None` bei Systemnachrichten und bei gelöschten Nutzernachrichten.
    pub body: Option<String>,
    /// Immer ein JSON-Objekt bei Systemnachrichten, sonst `None`.
    pub params: Option<Value>,
    /// Ereignis in `outbox`, aus dem die Systemnachricht entstand; ohne Fremdschlüssel.
    pub event_id: Option<i64>,
    pub created_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

/// Eine neue Nachricht. Sie beginnt immer ungelöscht.
#[derive(Clone, Debug, PartialEq)]
pub enum NewMessage {
    User {
        appointment_id: AppointmentId,
        author_id: PersonId,
        body: String,
    },
    System {
        appointment_id: AppointmentId,
        author_id: PersonId,
        params: Value,
        event_id: i64,
        /// Zeitpunkt des Ereignisses, damit die Reihenfolge im Termin stimmt, auch wenn der
        /// Worker erst später verarbeitet.
        created_at: Timestamp,
    },
}

/// Fügt die Nachricht ein. Eine Systemnachricht zu einem Ereignis, zu dem es schon eine gibt,
/// wird nicht eingefügt (`ON CONFLICT DO NOTHING`); die Rückgabe ist dann `None`.
pub async fn insert_message(
    connection: &mut PgConnection,
    message: &NewMessage,
) -> Result<Option<Message>, sqlx::Error> {
    let id = match message {
        NewMessage::User {
            appointment_id,
            author_id,
            body,
        } => Some(
            sqlx::query_scalar!(
                "INSERT INTO message (appointment_id, author_id, kind, body) \
                 VALUES ($1, $2, 'user', $3) RETURNING id",
                appointment_id.uuid(),
                author_id.uuid(),
                body,
            )
            .fetch_one(&mut *connection)
            .await?,
        ),
        NewMessage::System {
            appointment_id,
            author_id,
            params,
            event_id,
            created_at,
        } => {
            // Die exakte Form für `timestamptz` steht im Doc von `time::micros`.
            sqlx::query_scalar!(
                "INSERT INTO message (appointment_id, author_id, kind, params, event_id, created_at) \
                 VALUES ($1, $2, 'system', $3, $4, \
                         'epoch'::timestamptz + $5::bigint / 1000000 * interval '1 second' \
                                              + $5::bigint % 1000000 * interval '1 microsecond') \
                 ON CONFLICT (event_id) WHERE event_id IS NOT NULL DO NOTHING RETURNING id",
                appointment_id.uuid(),
                author_id.uuid(),
                params,
                event_id,
                time::micros(*created_at),
            )
            .fetch_optional(&mut *connection)
            .await?
        }
    };
    match id {
        Some(id) => Ok(Some(
            find_message(connection, MessageId(id))
                .await?
                .ok_or(sqlx::Error::RowNotFound)?,
        )),
        None => Ok(None),
    }
}

/// Eine Nachricht, auch eine gelöschte (Platzhalter ohne Text) und unabhängig vom Löschzustand
/// des Termins; Sichtbarkeit klären die Operationen.
pub async fn find_message(
    connection: &mut PgConnection,
    id: MessageId,
) -> Result<Option<Message>, sqlx::Error> {
    let row = sqlx::query_as!(
        Row,
        r#"SELECT id, appointment_id, author_id, kind, body, params, event_id,
                  (extract(epoch FROM created_at) * 1000000)::bigint AS "created_at_micros!",
                  (extract(epoch FROM deleted_at) * 1000000)::bigint AS deleted_at_micros
           FROM message WHERE id = $1"#,
        id.uuid(),
    )
    .fetch_optional(connection)
    .await?;
    row.map(Row::into_message).transpose()
}

/// Position in der Folge der Nachrichten eines Termins: (Anlagezeit, Kennung).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageCursor {
    pub created_at: Timestamp,
    pub id: MessageId,
}

impl From<&Message> for MessageCursor {
    fn from(message: &Message) -> Self {
        Self {
            created_at: message.created_at,
            id: message.id,
        }
    }
}

/// Eine Seite Nachrichten eines Termins: die höchstens `limit` neuesten vor dem Cursor (ohne
/// Cursor die neuesten überhaupt), aufsteigend nach Anlage und Kennung ausgegeben. Für die
/// nächste, ältere Seite dient die erste Nachricht der Seite als Cursor.
pub async fn list_messages_of_appointment(
    connection: &mut PgConnection,
    appointment: AppointmentId,
    before: Option<MessageCursor>,
    limit: u32,
) -> Result<Vec<Message>, sqlx::Error> {
    let rows = sqlx::query_as!(
        Row,
        r#"SELECT id, appointment_id, author_id, kind, body, params, event_id,
                  (extract(epoch FROM created_at) * 1000000)::bigint AS "created_at_micros!",
                  (extract(epoch FROM deleted_at) * 1000000)::bigint AS deleted_at_micros
           FROM message
           WHERE appointment_id = $1
             AND ($2::bigint IS NULL OR (created_at, id) <
                 ('epoch'::timestamptz + $2::bigint / 1000000 * interval '1 second'
                                       + $2::bigint % 1000000 * interval '1 microsecond', $3))
           ORDER BY created_at DESC, id DESC
           LIMIT $4"#,
        appointment.uuid(),
        before.map(|cursor| time::micros(cursor.created_at)),
        before.map(|cursor| cursor.id.uuid()),
        i64::from(limit),
    )
    .fetch_all(connection)
    .await?;
    let mut messages = rows
        .into_iter()
        .map(Row::into_message)
        .collect::<Result<Vec<_>, _>>()?;
    messages.reverse();
    Ok(messages)
}

struct Row {
    id: Uuid,
    appointment_id: Uuid,
    author_id: Uuid,
    kind: String,
    body: Option<String>,
    params: Option<Value>,
    event_id: Option<i64>,
    created_at_micros: i64,
    deleted_at_micros: Option<i64>,
}

impl Row {
    fn into_message(self) -> Result<Message, sqlx::Error> {
        let timestamp =
            |micros| time::from_micros(micros).map_err(|e| sqlx::Error::Decode(e.into()));
        Ok(Message {
            id: MessageId(self.id),
            appointment_id: AppointmentId::new(self.appointment_id),
            author_id: PersonId::new(self.author_id),
            kind: MessageKind::from_db(&self.kind)?,
            body: self.body,
            params: self.params,
            event_id: self.event_id,
            created_at: timestamp(self.created_at_micros)?,
            deleted_at: self.deleted_at_micros.map(timestamp).transpose()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_is_trimmed_and_must_not_be_empty() {
        assert_eq!(validate_body("  Hallo \t").unwrap(), "Hallo");
        for body in ["", " \t\n "] {
            let error = validate_body(body).unwrap_err();
            assert_eq!(error.code, ErrorCode::ValidationError);
            assert_eq!(error.params["field"], "body");
            assert_eq!(error.params["reason"], "empty");
        }
    }

    #[test]
    fn limit_counts_characters_after_trimming() {
        for unit in ["a", "ä", "😀"] {
            assert!(
                validate_body(&unit.repeat(BODY_MAX_CHARS)).is_ok(),
                "{unit}"
            );
            assert!(validate_body(&format!(" {} ", unit.repeat(BODY_MAX_CHARS))).is_ok());
            let error = validate_body(&unit.repeat(BODY_MAX_CHARS + 1)).unwrap_err();
            assert_eq!(error.params["field"], "body");
            assert_eq!(error.params["reason"], "too_long");
            assert_eq!(error.params["max"], "2000");
        }
    }
}
