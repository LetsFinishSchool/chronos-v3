//! Antworttyp für eine Nachricht eines Termins, so wie Mitglieder sie sehen.

use chronos_core::PersonId;
use chronos_core::schema::JsonSchema;
use chronos_core::schema::schemars::{Schema, SchemaGenerator, json_schema};
use serde::Serialize;
use serde_json::Value;

use super::{Message, MessageId, MessageKind};

// Das Feld steht immer in der Antwort, auch als `null`; `#[schemars(required)]` allein ließe
// das `null` aus dem Schema fallen.
fn nullable_string(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<String>(), { "type": "null" }] })
}

fn nullable_author(generator: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [generator.subschema_for::<MessageAuthor>(), { "type": "null" }] })
}

fn nullable_params(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "anyOf": [{ "type": "object" }, { "type": "null" }] })
}

/// Author of a user message.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MessageAuthor {
    /// Identifier of the person.
    pub id: PersonId,
    /// Display name; `null` if the person has none.
    #[schemars(required, schema_with = "nullable_string")]
    pub display_name: Option<String>,
}

/// A message of an appointment as members see it.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct MessageEntry {
    /// Identifier of the message.
    pub id: MessageId,
    /// Written by a person or generated from an event.
    pub kind: MessageKind,
    /// Author of a user message; `null` for system messages.
    #[schemars(required, schema_with = "nullable_author")]
    pub author: Option<MessageAuthor>,
    /// Plain text with line breaks; `null` for system messages and deleted messages.
    #[schemars(required, schema_with = "nullable_string")]
    pub body: Option<String>,
    /// Parameters of the template of a system message; `null` for user messages.
    #[schemars(required, schema_with = "nullable_params")]
    pub params: Option<Value>,
    /// Creation time as RFC 3339 timestamp in UTC.
    pub created_at: String,
    /// `true` for the placeholder of a deleted message; `body` is then `null`.
    pub deleted: bool,
    /// Whether the calling person wrote the message.
    pub mine: bool,
}

impl MessageEntry {
    /// `author_name` ist der Anzeigename des Autors; bei Systemnachrichten wird er ignoriert,
    /// denn dort steht die feste Regel-Person im Autorfeld.
    pub fn new(message: Message, author_name: Option<String>, caller: PersonId) -> Self {
        let user = message.kind == MessageKind::User;
        Self {
            id: message.id,
            kind: message.kind,
            author: user.then_some(MessageAuthor {
                id: message.author_id,
                display_name: author_name,
            }),
            body: message.body,
            params: message.params,
            created_at: message.created_at.to_string(),
            deleted: message.deleted_at.is_some(),
            mine: user && message.author_id == caller,
        }
    }
}
