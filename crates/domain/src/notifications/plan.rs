//! Operation `notification.plan`: setzt ein Ereignis der Outbox in Zustellungen je Empfänger und
//! Kanal um (K-003 Punkt 2, ADR-005). Der Worker ruft sie als Regel auf, statt selbst in die
//! Datenbank zu schreiben; über HTTP ist sie nicht erreichbar.

use std::collections::HashSet;

use chronos_core::schema::JsonSchema;
use chronos_core::{
    Change, Context, Error, ErrorCode, Mode, Operation, OutboxEvent, PersonId, Scope,
    register_operation,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;

use super::planner::{ChannelPolicy, planners_for};
use super::{Channel, EventId, PlannedNotification, insert_planned, insert_skipped};
use crate::notification_preferences::disabled_channels;
use crate::notification_targets::confirmation_mail::without_confirmation_link;
use crate::notification_targets::{NotificationTargets, targets_of};

/// Grund in `notification.last_error`, wenn ein Empfänger weder ein Push-Abo noch eine
/// bestätigte Adresse hat.
pub const SKIPPED_NO_TARGET: &str = "no_target";

/// Grund in `notification.last_error`, wenn die Person den Kanal für diese Ereignisart
/// abgeschaltet hat (#395). Eine solche Zeile löst keinen E-Mail-Rückfall aus.
pub const SKIPPED_CHANNEL_DISABLED: &str = "channel_disabled";

/// Kanal der `skipped`-Zeile eines Empfängers ohne nutzbaren Kanal: Die Tabelle verlangt
/// einen, und Push ist der Kanal ohne Vorbedingung bei der Person.
const SKIPPED_CHANNEL: Channel = Channel::Push;

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PlanNotifications {
    /// Id of the outbox event to plan deliveries for.
    pub event_id: i64,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PlanSummary {
    /// Rows created with status `pending`.
    pub planned: u32,
    /// Rows created with status `skipped` (recipient without a usable channel).
    pub skipped: u32,
    /// Rows that already existed from an earlier run and stayed unchanged.
    pub existing: u32,
}

pub struct NotificationPlan;

impl Operation for NotificationPlan {
    type Params = PlanNotifications;
    type Output = PlanSummary;
    const NAME: &'static str = "notification.plan";
    const DESCRIPTION: &'static str = "Plans the deliveries of one outbox event: asks the planner of the event for the recipients and creates one notification per recipient and allowed channel (push with at least one subscription, email with a confirmed address), or a skipped row without a usable channel. Repeating it creates nothing twice. Only the rule actor may run it.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &PlanNotifications) -> Scope {
        Scope::Rule
    }

    async fn run(ctx: &mut Context<'_>, params: PlanNotifications) -> Result<PlanSummary, Error> {
        let event = load_event(ctx.db(), params.event_id).await?;
        let planner = match planners_for(&event.name).as_slice() {
            [only] => *only,
            [] => return Err(event_error("no_planner")),
            _ => return Err(Error::new(ErrorCode::Internal).with("event", event.name.clone())),
        };
        let planned = (planner.plan)(ctx.db(), &event).await?;

        let mut summary = PlanSummary {
            planned: 0,
            skipped: 0,
            existing: 0,
        };
        let mut seen = HashSet::new();
        for entry in planned {
            if !seen.insert(entry.recipient) {
                continue;
            }
            let targets = targets_of(ctx.db(), entry.recipient).await?;
            let created = plan_recipient(
                ctx.db(),
                &event,
                entry.recipient,
                &entry.params,
                &targets,
                planner.policy,
            )
            .await?;
            summary.planned += created.planned;
            summary.skipped += created.skipped;
            summary.existing += created.existing;
            if created.planned + created.skipped > 0 {
                ctx.record_change(Change {
                    action: "notification.plan".to_owned(),
                    object_kind: "person".to_owned(),
                    object_id: entry.recipient.uuid(),
                    previous_state: None,
                    new_state: Some(json!({ "event": event.name, "event_id": event.id })),
                })?;
            }
        }
        Ok(summary)
    }
}
register_operation!(NotificationPlan);

fn event_error(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "event_id")
        .with("reason", reason)
}

async fn load_event(connection: &mut PgConnection, id: i64) -> Result<OutboxEvent, Error> {
    sqlx::query_as::<_, OutboxEvent>(
        "SELECT id, event, payload, actor, correlation_id FROM outbox WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(connection)
    .await?
    .ok_or_else(|| Error::new(ErrorCode::NotFound))
}

/// Kanäle, für die die Person ein nutzbares Ziel hat, unabhängig von ihren Einstellungen.
fn channels_with_target(targets: &NotificationTargets, policy: ChannelPolicy) -> Vec<Channel> {
    if policy == ChannelPolicy::UnconfirmedEmail {
        return targets.email.iter().map(|_| Channel::Email).collect();
    }
    let mut channels = Vec::new();
    if targets.push_count > 0 {
        channels.push(Channel::Push);
    }
    if targets.email.is_some() && targets.email_confirmed {
        channels.push(Channel::Email);
    }
    channels
}

async fn plan_recipient(
    connection: &mut PgConnection,
    event: &OutboxEvent,
    recipient: PersonId,
    params: &Value,
    targets: &NotificationTargets,
    policy: ChannelPolicy,
) -> Result<PlanSummary, sqlx::Error> {
    let row = |channel| PlannedNotification {
        event_id: EventId::new(event.id),
        kind: event.name.clone(),
        recipient,
        channel,
        trigger_actor: PersonId::new(event.actor),
        correlation_id: event.correlation_id,
        params: params.clone(),
        fallback_of: None,
    };
    let mut summary = PlanSummary {
        planned: 0,
        skipped: 0,
        existing: 0,
    };
    let channels = channels_with_target(targets, policy);
    if channels.is_empty() {
        let mut skipped = row(match policy {
            ChannelPolicy::Targets => SKIPPED_CHANNEL,
            ChannelPolicy::UnconfirmedEmail => Channel::Email,
        });
        if policy == ChannelPolicy::UnconfirmedEmail {
            skipped.params = without_confirmation_link(&skipped.params);
        }
        let inserted = insert_skipped(connection, &skipped, SKIPPED_NO_TARGET).await?;
        if inserted {
            summary.skipped += 1;
        } else {
            summary.existing += 1;
        }
        return Ok(summary);
    }
    let disabled = disabled_channels(connection, recipient, &event.name).await?;
    for channel in channels {
        let created = if disabled.contains(&channel) {
            let mut skipped = row(channel);
            if policy == ChannelPolicy::UnconfirmedEmail {
                skipped.params = without_confirmation_link(&skipped.params);
            }
            let inserted = insert_skipped(connection, &skipped, SKIPPED_CHANNEL_DISABLED).await?;
            if inserted {
                summary.skipped += 1;
            }
            inserted
        } else {
            let inserted = insert_planned(connection, &row(channel)).await?;
            if inserted {
                summary.planned += 1;
            }
            inserted
        };
        if !created {
            summary.existing += 1;
        }
    }
    Ok(summary)
}
