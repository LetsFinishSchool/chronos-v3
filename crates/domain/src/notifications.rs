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

mod planner;

use std::fmt;

use chronos_core::PersonId;
use chronos_core::time::{self, Timestamp};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

#[doc(hidden)]
pub use chronos_core::inventory;
mod plan;

pub use plan::{NotificationPlan, PlanNotifications, PlanSummary};
pub use planner::{Planned, Planner, PlannerRegistration, planned_events};

/// Längste gespeicherte Fehlermeldung in Unicode-Zeichen; längere werden gekürzt.
pub const LAST_ERROR_MAX_CHARS: usize = 500;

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

/// Übernimmt bis zu `limit` fällige Zeilen (`pending`, `next_attempt_at` leer oder erreicht),
/// setzt sie auf `sending` und zählt `attempts` hoch.
///
/// Ein einzelnes Statement mit `FOR UPDATE SKIP LOCKED`: Zeilen, die ein anderer Aufrufer gerade
/// übernimmt, werden übersprungen. Die Übernahme ist erst nach dem Commit für andere sichtbar,
/// deshalb darf `connection` nicht in einer längeren Transaktion stehen, sondern muss sofort
/// bestätigen (Autocommit). Eine Zeile, deren Versand abbricht, bleibt in `sending`.
pub async fn claim_due(
    connection: &mut PgConnection,
    limit: i64,
) -> Result<Vec<ClaimedNotification>, sqlx::Error> {
    let rows = sqlx::query!(
        "UPDATE notification SET status = 'sending', attempts = attempts + 1 \
         WHERE id IN ( \
             SELECT id FROM notification \
             WHERE status = 'pending' AND (next_attempt_at IS NULL OR next_attempt_at <= now()) \
             ORDER BY next_attempt_at NULLS FIRST, id \
             LIMIT $1 \
             FOR UPDATE SKIP LOCKED) \
         RETURNING id, event_id, kind, recipient, channel, trigger_actor, correlation_id, \
                   params, attempts, fallback_of",
        limit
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
