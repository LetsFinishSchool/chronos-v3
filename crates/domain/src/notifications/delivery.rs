//! Operationen des Zustelllaufs (K-003 Punkt 3 und 4). Der Worker darf die Datenbank nicht
//! selbst anfassen (Kapitel 5), also übernimmt, beendet und wiederholt er Zustellungen über
//! diese Operationen als Regel; Texte und Versand bleiben im Worker. Über HTTP sind sie nicht
//! erreichbar.

use std::time::Duration;

use chronos_core::schema::JsonSchema;
use chronos_core::time::Timestamp;
use chronos_core::{
    Context, Error, ErrorCode, Mode, Operation, PersonId, Scope, register_operation,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::notification_targets::{CONFIRMATION_REQUESTED, confirmation_mail};
use confirmation_mail::{pending_address, scrub_link};

use super::{
    Channel, ClaimedNotification, NotificationError, NotificationId, claim_due, fail_stuck,
    insert_email_fallback, mark_failed, mark_retry, mark_sent, mark_skipped,
};

const MAX_CLAIM: u32 = 100;

/// Art der Bestätigungsmail: ihr Ziel ist die unbestätigte Adresse.
const CONFIRMATION_REQUESTED_NOTIFICATION: &str = CONFIRMATION_REQUESTED;

fn invalid(field: &str, reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", reason)
}

fn channel_of(name: &str) -> Result<Channel, Error> {
    match name {
        "push" => Ok(Channel::Push),
        "email" => Ok(Channel::Email),
        _ => Err(invalid("channels", "unknown_channel")),
    }
}

/// Nach einem endgültigen Scheitern von Push bleibt nur der Rückfall auf E-Mail.
async fn fall_back(
    connection: &mut PgConnection,
    id: NotificationId,
    channel: Channel,
) -> Result<bool, Error> {
    if channel != Channel::Push {
        return Ok(false);
    }
    Ok(insert_email_fallback(connection, id).await?)
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RecoverStuck {
    /// Rows in `sending` for at least this many seconds count as unclear.
    pub stuck_after_secs: u64,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RecoverySummary {
    /// Rows marked `failed` with `last_error = 'unknown_outcome'`.
    pub failed: u32,
    /// Email rows created as fallback for failed push rows.
    pub fallbacks: u32,
}

pub struct NotificationRecover;

impl Operation for NotificationRecover {
    type Params = RecoverStuck;
    type Output = RecoverySummary;
    const NAME: &'static str = "notification.recover";
    const DESCRIPTION: &'static str = "Ends deliveries stuck in `sending` (the worker stopped after taking them over): marks them `failed` with `unknown_outcome` instead of repeating them, because a repeated push could arrive twice, and creates the email fallback for push. Only the rule actor may run it.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RecoverStuck) -> Scope {
        Scope::Rule
    }

    async fn run(ctx: &mut Context<'_>, params: RecoverStuck) -> Result<RecoverySummary, Error> {
        let stuck = fail_stuck(ctx.db(), Duration::from_secs(params.stuck_after_secs)).await?;
        let mut summary = RecoverySummary {
            failed: u32::try_from(stuck.len()).unwrap_or(u32::MAX),
            fallbacks: 0,
        };
        for row in stuck {
            scrub_link(ctx.db(), row.id).await?;
            if fall_back(ctx.db(), row.id, row.channel).await? {
                summary.fallbacks += 1;
            }
        }
        Ok(summary)
    }
}
register_operation!(NotificationRecover);

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ClaimDeliveries {
    /// Channels the worker can send on (`push`, `email`); rows of other channels stay `pending`.
    pub channels: Vec<String>,
    /// Maximum number of rows, 1 to 100.
    pub limit: u32,
}

/// Wohin eine übernommene Zustellung geht. Enthält Geheimnisse und gehört nie in Log oder Verlauf.
#[derive(Clone, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DeliveryTarget {
    Push {
        /// Identifier of the subscription, for `push_subscription.remove_expired`.
        id: Uuid,
        endpoint: String,
        p256dh: String,
        auth: String,
    },
    Email {
        address: String,
    },
}

impl std::fmt::Debug for DeliveryTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DeliveryTarget(..)")
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct Delivery {
    pub id: i64,
    /// Notification kind, for example `appointment.created`.
    pub kind: String,
    /// `push` or `email`.
    pub channel: String,
    /// Attempts including the running one.
    pub attempts: i32,
    pub correlation_id: Uuid,
    /// The recipient, whom cost-causing channels charge (K-005).
    pub recipient: Uuid,
    /// Text parameters as planned.
    pub params: Value,
    /// Language of the recipient, `null` if unset.
    #[schemars(required)]
    pub language: Option<String>,
    /// IANA time zone of the recipient, `null` if unset.
    #[schemars(required)]
    pub time_zone: Option<String>,
    /// Current targets of the recipient on this channel; empty if there is none any more.
    pub targets: Vec<DeliveryTarget>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct DeliveriesClaimed {
    pub deliveries: Vec<Delivery>,
}

pub struct NotificationClaim;

impl Operation for NotificationClaim {
    type Params = ClaimDeliveries;
    type Output = DeliveriesClaimed;
    const NAME: &'static str = "notification.claim";
    const DESCRIPTION: &'static str = "Takes over due deliveries of the given channels (status `sending`, attempt counted) and returns what the worker needs to send them: kind, text parameters, language, time zone and the current targets of the recipient. The result contains subscription keys and addresses and must not be logged. Only the rule actor may run it.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &ClaimDeliveries) -> Scope {
        Scope::Rule
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: ClaimDeliveries,
    ) -> Result<DeliveriesClaimed, Error> {
        if params.limit == 0 || params.limit > MAX_CLAIM {
            return Err(invalid("limit", "out_of_range"));
        }
        let channels = params
            .channels
            .iter()
            .map(|name| channel_of(name))
            .collect::<Result<Vec<_>, _>>()?;
        let claimed = claim_due(ctx.db(), &channels, i64::from(params.limit)).await?;
        let mut deliveries = Vec::with_capacity(claimed.len());
        for row in claimed {
            deliveries.push(describe(ctx.db(), row).await?);
        }
        Ok(DeliveriesClaimed { deliveries })
    }
}
register_operation!(NotificationClaim);

async fn describe(
    connection: &mut PgConnection,
    row: ClaimedNotification,
) -> Result<Delivery, sqlx::Error> {
    let person = sqlx::query!(
        r#"SELECT language, time_zone,
                  CASE WHEN notify_email_confirmed_at IS NOT NULL THEN notify_email END AS "email?"
           FROM person WHERE id = $1"#,
        row.recipient.uuid()
    )
    .fetch_one(&mut *connection)
    .await?;
    let targets = match row.channel {
        Channel::Push => push_targets(connection, row.recipient).await?,
        Channel::Email => {
            let address = if row.kind == CONFIRMATION_REQUESTED_NOTIFICATION {
                pending_address(connection, row.recipient, &row.params).await?
            } else {
                person.email
            };
            address
                .map(|address| DeliveryTarget::Email { address })
                .into_iter()
                .collect()
        }
    };
    Ok(Delivery {
        id: row.id.get(),
        kind: row.kind,
        channel: row.channel.as_db().to_owned(),
        attempts: row.attempts,
        correlation_id: row.correlation_id,
        recipient: row.recipient.uuid(),
        params: row.params,
        language: person.language,
        time_zone: person.time_zone,
        targets,
    })
}

async fn push_targets(
    connection: &mut PgConnection,
    person: PersonId,
) -> Result<Vec<DeliveryTarget>, sqlx::Error> {
    let rows = sqlx::query!(
        "SELECT id, endpoint, p256dh, auth FROM push_subscription \
         WHERE person = $1 ORDER BY created_at, id",
        person.uuid()
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| DeliveryTarget::Push {
            id: row.id,
            endpoint: row.endpoint,
            p256dh: row.p256dh,
            auth: row.auth,
        })
        .collect())
}

/// Wie der Versand einer übernommenen Zeile ausging.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum Settled {
    Sent,
    /// Try again after `in_secs` seconds. `error` must contain no address, endpoint or key.
    Retry {
        in_secs: u64,
        error: String,
    },
    /// Final failure; push falls back to email. Same rule for `error`.
    Failed {
        error: String,
    },
    /// Nothing to send to (for example no subscription any more); push falls back to email.
    Skipped {
        reason: String,
    },
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct SettleDelivery {
    /// Identifier of a row in `sending`.
    pub id: i64,
    #[serde(flatten)]
    pub settled: Settled,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct SettledDelivery {
    /// Whether this call created an email fallback row.
    pub fallback_created: bool,
}

pub struct NotificationSettle;

impl Operation for NotificationSettle {
    type Params = SettleDelivery;
    type Output = SettledDelivery;
    const NAME: &'static str = "notification.settle";
    const DESCRIPTION: &'static str = "Records how the send of a delivery in `sending` ended: sent, retry at a later time, failed or skipped. A failed or skipped push row gets exactly one email row as fallback when the person has a confirmed address and none exists for the event. A row whose status does not allow the transition (for example one that is already finished) is a `validation_error`. Only the rule actor may run it.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &SettleDelivery) -> Scope {
        Scope::Rule
    }

    async fn run(ctx: &mut Context<'_>, params: SettleDelivery) -> Result<SettledDelivery, Error> {
        let id = NotificationId::new(params.id);
        let channel = channel_of_row(ctx.db(), id).await?;
        let fallback = match &params.settled {
            Settled::Sent => {
                mark_sent(ctx.db(), id).await.map_err(settle_error)?;
                false
            }
            Settled::Retry { in_secs, error } => {
                let at = Timestamp::now()
                    .checked_add(Duration::from_secs(*in_secs))
                    .map_err(|_| invalid("in_secs", "out_of_range"))?;
                mark_retry(ctx.db(), id, at, error)
                    .await
                    .map_err(settle_error)?;
                false
            }
            Settled::Failed { error } => {
                mark_failed(ctx.db(), id, error)
                    .await
                    .map_err(settle_error)?;
                fall_back(ctx.db(), id, channel).await?
            }
            Settled::Skipped { reason } => {
                mark_skipped(ctx.db(), id, reason)
                    .await
                    .map_err(settle_error)?;
                fall_back(ctx.db(), id, channel).await?
            }
        };
        if !matches!(params.settled, Settled::Retry { .. }) {
            scrub_link(ctx.db(), id).await?;
        }
        Ok(SettledDelivery {
            fallback_created: fallback,
        })
    }
}
register_operation!(NotificationSettle);

async fn channel_of_row(
    connection: &mut PgConnection,
    id: NotificationId,
) -> Result<Channel, Error> {
    let name = sqlx::query_scalar!("SELECT channel FROM notification WHERE id = $1", id.get())
        .fetch_optional(connection)
        .await?
        .ok_or_else(Error::not_found)?;
    channel_of(&name)
}

fn settle_error(error: NotificationError) -> Error {
    match error {
        NotificationError::Database(error) => error.into(),
        NotificationError::NotFound(_) => Error::not_found(),
        NotificationError::InvalidTransition { .. } => invalid("id", "not_sending"),
    }
}
