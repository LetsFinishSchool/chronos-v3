//! Benachrichtigungseinstellungen je Person, Ereignisart und Kanal (#394). Der Standard ist
//! „an“, gespeichert werden nur Abweichungen. Planen und Versand lesen über [`is_enabled`] und
//! [`disabled_channels`]; die Operationen wirken nur auf die eigene Person (K-002).

mod operations;

use chronos_core::PersonId;
use sqlx::PgConnection;

use crate::notifications::Channel;

pub use operations::{
    ListNotificationPreferences, NotificationPreferenceList, NotificationPreferenceSet,
    NotificationPreferencesListed, PreferenceEntry, PreferenceSet, SetNotificationPreference,
};

const CHANNELS: [Channel; 2] = [Channel::Push, Channel::Email];

fn channel_from_db(value: &str) -> Option<Channel> {
    CHANNELS
        .into_iter()
        .find(|channel| channel.as_db() == value)
}

/// Ob die Person Benachrichtigungen dieser Ereignisart auf diesem Kanal bekommen will; ohne
/// gespeicherte Abweichung `true`.
pub async fn is_enabled(
    connection: &mut PgConnection,
    person: PersonId,
    event: &str,
    channel: Channel,
) -> Result<bool, sqlx::Error> {
    let stored = sqlx::query_scalar!(
        "SELECT enabled FROM notification_preference \
         WHERE person = $1 AND event = $2 AND channel = $3",
        person.uuid(),
        event,
        channel.as_db()
    )
    .fetch_optional(connection)
    .await?;
    Ok(stored.unwrap_or(true))
}

/// Die Kanäle, die die Person für diese Ereignisart abgeschaltet hat.
pub async fn disabled_channels(
    connection: &mut PgConnection,
    person: PersonId,
    event: &str,
) -> Result<Vec<Channel>, sqlx::Error> {
    let stored = sqlx::query_scalar!(
        "SELECT channel FROM notification_preference \
         WHERE person = $1 AND event = $2 AND NOT enabled",
        person.uuid(),
        event
    )
    .fetch_all(connection)
    .await?;
    Ok(CHANNELS
        .into_iter()
        .filter(|channel| stored.iter().any(|value| value == channel.as_db()))
        .collect())
}
