//! Fachbereich „Zustellung“: Zeilenzugriff und Statusübergänge der Tabelle `notification`
//! (K-003 Punkt 2 bis 4, QA-004). Keine Kanäle, kein Zustelllauf. Statusübergänge geschehen nur
//! über die Funktionen dieses Moduls.
//!
//! ```text
//! pending --claim_due--> sending --mark_sent--> sent
//!    ^                      |---- mark_failed --> failed
//!    '------ mark_retry ----|
//! pending, sending --mark_skipped--> skipped
//! ```

mod appointments;
mod delivery;
mod messages;
mod plan;
mod planner;
mod reminders;

use std::fmt;

use chronos_core::PersonId;
use chronos_core::time::{self, Timestamp};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

#[doc(hidden)]
pub use chronos_core::inventory;
pub use delivery::{
    ClaimDeliveries, DeliveriesClaimed, Delivery, DeliveryTarget, NotificationClaim,
    NotificationRecover, NotificationSettle, RecoverStuck, RecoverySummary, SettleDelivery,
    Settled, SettledDelivery,
};
pub use plan::{NotificationPlan, PlanNotifications, PlanSummary};
pub use planner::{
    ChannelPolicy, Planned, Planner, PlannerRegistration, is_system_event, planned_events,
    switchable_events,
};

/// Längste gespeicherte Fehlermeldung in Unicode-Zeichen; längere werden gekürzt.
pub const LAST_ERROR_MAX_CHARS: usize = 500;

/// Grund in `last_error`, wenn die Person den Kanal für diese Ereignisart abgeschaltet hat
/// (#395). Eine solche Zeile löst keinen E-Mail-Rückfall aus.
pub const SKIPPED_CHANNEL_DISABLED: &str = "channel_disabled";

/// Kennung eines Ereignisses der Outbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EventId(i64);

impl EventId {
    pub const fn new(id: i64) -> Self {
        Self(id)
    }

    pub const fn get(self) -> i64 {
        self.0
    }
}

/// Kennung einer Zeile in `notification`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NotificationId(i64);

impl NotificationId {
    pub const fn new(id: i64) -> Self {
        Self(id)
    }

    pub const fn get(self) -> i64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Push,
    Email,
}

impl Channel {
    pub const fn as_db(self) -> &'static str {
        match self {
            Self::Push => "push",
            Self::Email => "email",
        }
    }

    fn from_db(value: &str) -> Result<Self, sqlx::Error> {
        match value {
            "push" => Ok(Self::Push),
            "email" => Ok(Self::Email),
            other => Err(unknown("channel", other)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pending,
    Sending,
    Sent,
    Failed,
    Skipped,
}

impl Status {
    pub const fn as_db(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Sending => "sending",
            Self::Sent => "sent",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
        }
    }

    fn from_db(value: &str) -> Result<Self, sqlx::Error> {
        match value {
            "pending" => Ok(Self::Pending),
            "sending" => Ok(Self::Sending),
            "sent" => Ok(Self::Sent),
            "failed" => Ok(Self::Failed),
            "skipped" => Ok(Self::Skipped),
            other => Err(unknown("status", other)),
        }
    }
}

fn unknown(column: &str, value: &str) -> sqlx::Error {
    sqlx::Error::Decode(format!("unbekannter Wert {value:?} in notification.{column}").into())
}

/// Eine geplante Benachrichtigung, bereit zum Einfügen.
#[derive(Clone, Debug)]
pub struct PlannedNotification {
    pub event_id: EventId,
    /// Benachrichtigungsart, zum Beispiel `appointment.created`.
    pub kind: String,
    pub recipient: PersonId,
    pub channel: Channel,
    /// Auslöser des Ereignisses.
    pub trigger_actor: PersonId,
    pub correlation_id: Uuid,
    /// Parameter für den Text, ohne Geheimnisse.
    pub params: Value,
    /// Gesetzt, wenn diese Zeile den Ersatzkanal für eine andere Zeile darstellt.
    pub fallback_of: Option<NotificationId>,
}

/// Eine von [`claim_due`] übernommene Zeile; `attempts` zählt den laufenden Versuch schon mit.
#[derive(Clone, Debug)]
pub struct ClaimedNotification {
    pub id: NotificationId,
    pub event_id: EventId,
    pub kind: String,
    pub recipient: PersonId,
    pub channel: Channel,
    pub trigger_actor: PersonId,
    pub correlation_id: Uuid,
    pub params: Value,
    pub attempts: i32,
    pub fallback_of: Option<NotificationId>,
}

#[derive(Debug)]
pub enum NotificationError {
    Database(sqlx::Error),
    /// Die Zeile gibt es nicht.
    NotFound(NotificationId),
    /// Der Übergang ist aus dem aktuellen Status nicht erlaubt.
    InvalidTransition {
        id: NotificationId,
        from: Status,
        to: Status,
    },
}

impl fmt::Display for NotificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(f, "Datenbankfehler: {error}"),
            Self::NotFound(id) => write!(f, "Benachrichtigung {} existiert nicht", id.get()),
            Self::InvalidTransition { id, from, to } => write!(
                f,
                "Benachrichtigung {}: Übergang {} -> {} ist nicht erlaubt",
                id.get(),
                from.as_db(),
                to.as_db()
            ),
        }
    }
}

impl std::error::Error for NotificationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(error) => Some(error),
            _ => None,
        }
    }
}

impl From<sqlx::Error> for NotificationError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

/// Fügt die Zeile ein. `false`, wenn es zu (Ereignis, Empfänger, Kanal) schon eine gibt; die
/// bestehende Zeile bleibt unverändert. Das macht das Planen wiederholbar (K-003 Punkt 3).
pub async fn insert_planned(
    connection: &mut PgConnection,
    planned: &PlannedNotification,
) -> Result<bool, sqlx::Error> {
    let inserted = sqlx::query_scalar!(
        "INSERT INTO notification \
             (event_id, kind, recipient, channel, trigger_actor, correlation_id, params, \
              status, fallback_of) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'pending', $8) \
         ON CONFLICT (event_id, recipient, channel) DO NOTHING \
         RETURNING id",
        planned.event_id.get(),
        planned.kind,
        planned.recipient.uuid(),
        planned.channel.as_db(),
        planned.trigger_actor.uuid(),
        planned.correlation_id,
        planned.params,
        planned.fallback_of.map(NotificationId::get),
    )
    .fetch_optional(connection)
    .await?;
    Ok(inserted.is_some())
}

/// Fügt die Zeile gleich als `skipped` ein, mit `reason` in `last_error`: Für den Empfänger gab
/// es keinen nutzbaren Kanal, aber der Auslöser soll im Protokoll stehen. Idempotent wie
/// [`insert_planned`]; `planned.fallback_of` wird nicht beachtet.
pub async fn insert_skipped(
    connection: &mut PgConnection,
    planned: &PlannedNotification,
    reason: &str,
) -> Result<bool, sqlx::Error> {
    let inserted = sqlx::query_scalar!(
        "INSERT INTO notification \
             (event_id, kind, recipient, channel, trigger_actor, correlation_id, params, \
              status, last_error) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'skipped', $8) \
         ON CONFLICT (event_id, recipient, channel) DO NOTHING \
         RETURNING id",
        planned.event_id.get(),
        planned.kind,
        planned.recipient.uuid(),
        planned.channel.as_db(),
        planned.trigger_actor.uuid(),
        planned.correlation_id,
        planned.params,
        truncated(reason),
    )
    .fetch_optional(connection)
    .await?;
    Ok(inserted.is_some())
}

/// Übernimmt bis zu `limit` fällige Zeilen der Kanäle `channels` (`pending`, `next_attempt_at`
/// leer oder erreicht), setzt sie auf `sending`, hält den Zeitpunkt in `claimed_at` fest und
/// zählt `attempts` hoch. Zeilen anderer Kanäle bleiben unberührt.
///
/// Ein einzelnes Statement mit `FOR UPDATE SKIP LOCKED`: Zeilen, die ein anderer Aufrufer gerade
/// übernimmt, werden übersprungen. Die Übernahme ist erst nach dem Commit für andere sichtbar,
/// deshalb darf `connection` nicht in einer längeren Transaktion stehen, sondern muss sofort
/// bestätigen (Autocommit). Eine Zeile, deren Versand abbricht, bleibt in `sending`.
pub async fn claim_due(
    connection: &mut PgConnection,
    channels: &[Channel],
    limit: i64,
) -> Result<Vec<ClaimedNotification>, sqlx::Error> {
    let channels: Vec<String> = channels.iter().map(|c| c.as_db().to_owned()).collect();
    let rows = sqlx::query!(
        "UPDATE notification SET status = 'sending', attempts = attempts + 1, claimed_at = now() \
         WHERE id IN ( \
             SELECT id FROM notification \
             WHERE status = 'pending' AND channel = ANY($2) \
                   AND (next_attempt_at IS NULL OR next_attempt_at <= now()) \
             ORDER BY next_attempt_at NULLS FIRST, id \
             LIMIT $1 \
             FOR UPDATE SKIP LOCKED) \
         RETURNING id, event_id, kind, recipient, channel, trigger_actor, correlation_id, \
                   params, attempts, fallback_of",
        limit,
        &channels
    )
    .fetch_all(connection)
    .await?;
    let mut claimed = rows
        .into_iter()
        .map(|row| {
            Ok(ClaimedNotification {
                id: NotificationId::new(row.id),
                event_id: EventId::new(row.event_id),
                kind: row.kind,
                recipient: PersonId::new(row.recipient),
                channel: Channel::from_db(&row.channel)?,
                trigger_actor: PersonId::new(row.trigger_actor),
                correlation_id: row.correlation_id,
                params: row.params,
                attempts: row.attempts,
                fallback_of: row.fallback_of.map(NotificationId::new),
            })
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()?;
    claimed.sort_by_key(|row| row.id.get());
    Ok(claimed)
}

/// Beendet fällige `pending`-Zeilen der Kanäle `channels` als `skipped` mit
/// [`SKIPPED_CHANNEL_DISABLED`], wenn die Person den Kanal für die Ereignisart (`kind`)
/// abgeschaltet hat, und gibt sie zurück. Läuft vor [`claim_due`], damit eine nach dem Planen
/// abgeschaltete Zeile nie `sending` wird und der Kanal sie nie sieht (#395).
pub async fn skip_disabled(
    connection: &mut PgConnection,
    channels: &[Channel],
) -> Result<Vec<NotificationId>, sqlx::Error> {
    let channels: Vec<String> = channels.iter().map(|c| c.as_db().to_owned()).collect();
    let system_events: Vec<String> = planned_events()
        .into_iter()
        .filter(|event| is_system_event(event))
        .map(str::to_owned)
        .collect();
    let skipped = sqlx::query_scalar!(
        "UPDATE notification n SET status = 'skipped', last_error = $2, next_attempt_at = NULL \
         FROM notification_preference p \
         WHERE n.status = 'pending' AND n.channel = ANY($1) \
               AND (n.next_attempt_at IS NULL OR n.next_attempt_at <= now()) \
               AND p.person = n.recipient AND p.event = n.kind AND p.channel = n.channel \
               AND NOT p.enabled AND n.kind <> ALL($3) \
         RETURNING n.id",
        &channels,
        SKIPPED_CHANNEL_DISABLED,
        &system_events
    )
    .fetch_all(connection)
    .await?;
    Ok(skipped.into_iter().map(NotificationId::new).collect())
}

/// `sending` → `sent`.
pub async fn mark_sent(
    connection: &mut PgConnection,
    id: NotificationId,
) -> Result<(), NotificationError> {
    let updated = sqlx::query!(
        "UPDATE notification SET status = 'sent', sent_at = now(), next_attempt_at = NULL, \
                last_error = NULL \
         WHERE id = $1 AND status = 'sending'",
        id.get()
    )
    .execute(&mut *connection)
    .await?;
    transitioned(connection, id, Status::Sent, updated.rows_affected()).await
}

/// `sending` → `pending` mit neuem Zeitpunkt; `error` darf weder Tokens noch Adressen noch
/// Abo-Endpunkte enthalten (der Kanal bereinigt ihn) und wird gekürzt.
pub async fn mark_retry(
    connection: &mut PgConnection,
    id: NotificationId,
    next_attempt_at: Timestamp,
    error: &str,
) -> Result<(), NotificationError> {
    let updated = sqlx::query!(
        "UPDATE notification SET status = 'pending', last_error = $3, \
                next_attempt_at = 'epoch'::timestamptz + $2::bigint * interval '1 microsecond' \
         WHERE id = $1 AND status = 'sending'",
        id.get(),
        time::micros(next_attempt_at),
        truncated(error),
    )
    .execute(&mut *connection)
    .await?;
    transitioned(connection, id, Status::Pending, updated.rows_affected()).await
}

/// `sending` → `failed`. Für `error` gilt dasselbe wie bei [`mark_retry`].
pub async fn mark_failed(
    connection: &mut PgConnection,
    id: NotificationId,
    error: &str,
) -> Result<(), NotificationError> {
    let updated = sqlx::query!(
        "UPDATE notification SET status = 'failed', last_error = $2, next_attempt_at = NULL \
         WHERE id = $1 AND status = 'sending'",
        id.get(),
        truncated(error),
    )
    .execute(&mut *connection)
    .await?;
    transitioned(connection, id, Status::Failed, updated.rows_affected()).await
}

/// `pending` oder `sending` → `skipped`; `reason` landet in `last_error`.
pub async fn mark_skipped(
    connection: &mut PgConnection,
    id: NotificationId,
    reason: &str,
) -> Result<(), NotificationError> {
    let updated = sqlx::query!(
        "UPDATE notification SET status = 'skipped', last_error = $2, next_attempt_at = NULL \
         WHERE id = $1 AND status IN ('pending', 'sending')",
        id.get(),
        truncated(reason),
    )
    .execute(&mut *connection)
    .await?;
    transitioned(connection, id, Status::Skipped, updated.rows_affected()).await
}

fn truncated(text: &str) -> String {
    text.chars().take(LAST_ERROR_MAX_CHARS).collect()
}

async fn transitioned(
    connection: &mut PgConnection,
    id: NotificationId,
    to: Status,
    rows_affected: u64,
) -> Result<(), NotificationError> {
    if rows_affected > 0 {
        return Ok(());
    }
    let current = sqlx::query_scalar!("SELECT status FROM notification WHERE id = $1", id.get())
        .fetch_optional(connection)
        .await?;
    match current {
        None => Err(NotificationError::NotFound(id)),
        Some(status) => Err(NotificationError::InvalidTransition {
            id,
            from: Status::from_db(&status)?,
            to,
        }),
    }
}

/// Schlägt für das Ereignis von `failed` den Ersatzkanal E-Mail vor: fügt eine `email`-Zeile mit
/// `fallback_of` ein, wenn die Person eine bestätigte Adresse hat. `false`, wenn es keine Adresse
/// gibt oder für (Ereignis, Empfänger) schon eine E-Mail-Zeile besteht. Auch dann nicht, wenn die
/// Person E-Mail für diese Ereignisart abgeschaltet hat oder `failed` selbst mit
/// [`SKIPPED_CHANNEL_DISABLED`] endete (#395).
pub async fn insert_email_fallback(
    connection: &mut PgConnection,
    failed: NotificationId,
) -> Result<bool, sqlx::Error> {
    let inserted = sqlx::query_scalar!(
        "INSERT INTO notification \
             (event_id, kind, recipient, channel, trigger_actor, correlation_id, params, \
              status, fallback_of) \
         SELECT n.event_id, n.kind, n.recipient, 'email', n.trigger_actor, n.correlation_id, \
                n.params, 'pending', n.id \
         FROM notification n JOIN person p ON p.id = n.recipient \
         WHERE n.id = $1 AND p.notify_email IS NOT NULL AND p.notify_email_confirmed_at IS NOT NULL \
               AND n.last_error IS DISTINCT FROM $2 \
               AND NOT EXISTS (SELECT 1 FROM notification_preference pref \
                               WHERE pref.person = n.recipient AND pref.event = n.kind \
                                     AND pref.channel = 'email' AND NOT pref.enabled) \
         ON CONFLICT (event_id, recipient, channel) DO NOTHING \
         RETURNING id",
        failed.get(),
        SKIPPED_CHANNEL_DISABLED
    )
    .fetch_optional(connection)
    .await?;
    Ok(inserted.is_some())
}

/// `last_error` einer Zeile, die nach dem Versandbeginn nicht mehr zu klären ist.
pub const UNKNOWN_OUTCOME: &str = "unknown_outcome";

/// Eine Zeile, die [`fail_stuck`] als unklar beendet hat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StuckNotification {
    pub id: NotificationId,
    pub channel: Channel,
}

/// Markiert Zeilen, die seit mindestens `older_than` in `sending` stehen, als `failed` mit
/// [`UNKNOWN_OUTCOME`] und gibt sie zurück. Ob der Versand gelang, weiß niemand mehr; eine blinde
/// Wiederholung könnte doppelt zustellen (höchstens einmal je Kanal).
pub async fn fail_stuck(
    connection: &mut PgConnection,
    older_than: std::time::Duration,
) -> Result<Vec<StuckNotification>, sqlx::Error> {
    let micros = i64::try_from(older_than.as_micros()).unwrap_or(i64::MAX);
    let rows = sqlx::query!(
        "UPDATE notification SET status = 'failed', last_error = $2, next_attempt_at = NULL \
         WHERE status = 'sending' AND (claimed_at IS NULL OR claimed_at <= now() - $1::bigint * interval '1 microsecond') \
         RETURNING id, channel",
        micros,
        UNKNOWN_OUTCOME
    )
    .fetch_all(connection)
    .await?;
    let mut stuck = rows
        .into_iter()
        .map(|row| {
            Ok(StuckNotification {
                id: NotificationId::new(row.id),
                channel: Channel::from_db(&row.channel)?,
            })
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()?;
    stuck.sort_by_key(|row| row.id.get());
    Ok(stuck)
}
