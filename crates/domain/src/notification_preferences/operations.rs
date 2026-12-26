//! Operationen `notification_preference.list` und `notification_preference.set`.

use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, ErrorCode, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::channel_from_db;
use crate::notifications::{Channel, switchable_events};

fn invalid(field: &str, reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", reason)
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListNotificationPreferences {}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PreferenceEntry {
    /// Name of the event kind, for example `appointment.created`.
    pub event: String,
    /// Whether web push notifications are on for this event kind.
    pub push: bool,
    /// Whether email notifications are on for this event kind.
    pub email: bool,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct NotificationPreferencesListed {
    /// One entry per event kind that is planned for notification, sorted by name.
    pub events: Vec<PreferenceEntry>,
}

pub struct NotificationPreferenceList;

impl Operation for NotificationPreferenceList {
    type Params = ListNotificationPreferences;
    type Output = NotificationPreferencesListed;
    const NAME: &'static str = "notification_preference.list";
    const DESCRIPTION: &'static str = "Lists, for every event kind that can notify, whether the calling person receives it by push and by email. Without a stored choice both are on.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &ListNotificationPreferences) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        _: ListNotificationPreferences,
    ) -> Result<NotificationPreferencesListed, Error> {
        let caller = ctx.principal().id();
        let off = sqlx::query!(
            "SELECT event, channel FROM notification_preference WHERE person = $1 AND NOT enabled",
            caller.uuid()
        )
        .fetch_all(ctx.db())
        .await?;
        let is_off = |event: &str, channel: Channel| {
            off.iter()
                .any(|row| row.event == event && row.channel == channel.as_db())
        };
        Ok(NotificationPreferencesListed {
            events: switchable_events()
                .into_iter()
                .map(|event| PreferenceEntry {
                    event: event.to_owned(),
                    push: !is_off(event, Channel::Push),
                    email: !is_off(event, Channel::Email),
                })
                .collect(),
        })
    }
}
register_operation!(NotificationPreferenceList);

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct SetNotificationPreference {
    /// Name of an event kind from `notification_preference.list`.
    pub event: String,
    /// `push` or `email`.
    pub channel: String,
    /// `true` for notifications on (the default), `false` for off.
    pub enabled: bool,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PreferenceSet {
    pub event: String,
    pub channel: String,
    pub enabled: bool,
}

pub struct NotificationPreferenceSet;

impl Operation for NotificationPreferenceSet {
    type Params = SetNotificationPreference;
    type Output = PreferenceSet;
    const NAME: &'static str = "notification_preference.set";
    const DESCRIPTION: &'static str = "Turns one channel of one event kind on or off for the calling person. An unknown `event` or `channel` is a `validation_error` with reason `unknown`. Repeating a call changes nothing and writes no history.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &SetNotificationPreference) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: SetNotificationPreference,
    ) -> Result<PreferenceSet, Error> {
        let caller = ctx.principal().id();
        if !switchable_events().contains(&params.event.as_str()) {
            return Err(invalid("event", "unknown"));
        }
        let channel = channel_from_db(&params.channel)
            .ok_or_else(|| invalid("channel", "unknown"))?
            .as_db();

        // Eine einzige Anweisung je Richtung entscheidet, ob sich etwas geändert hat; so zählt
        // bei parallelen Aufrufen genau einer als Änderung.
        let changed = if params.enabled {
            sqlx::query!(
                "DELETE FROM notification_preference \
                 WHERE person = $1 AND event = $2 AND channel = $3",
                caller.uuid(),
                params.event,
                channel
            )
            .execute(ctx.db())
            .await?
            .rows_affected()
                > 0
        } else {
            sqlx::query!(
                "INSERT INTO notification_preference (person, event, channel, enabled) \
                 VALUES ($1, $2, $3, false) \
                 ON CONFLICT (person, event, channel) DO UPDATE \
                 SET enabled = false, updated_at = now() WHERE notification_preference.enabled \
                 RETURNING event",
                caller.uuid(),
                params.event,
                channel
            )
            .fetch_optional(ctx.db())
            .await?
            .is_some()
        };
        if changed {
            ctx.record_change(Change {
                bundle_id: None,
                action: "notification_preference.set".to_owned(),
                object_kind: "person".to_owned(),
                object_id: caller.uuid(),
                previous_state: None,
                new_state: Some(json!({
                    "event": params.event,
                    "channel": channel,
                    "enabled": params.enabled,
                })),
            })?;
        }
        Ok(PreferenceSet {
            event: params.event,
            channel: channel.to_owned(),
            enabled: params.enabled,
        })
    }
}
register_operation!(NotificationPreferenceSet);
