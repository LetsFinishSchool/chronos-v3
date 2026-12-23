//! Operation `cost.trace`: ein Posten samt Verlauf und Ereignissen seiner Korrelations-ID.

use chronos_core::schema::JsonSchema;
use chronos_core::time;
use chronos_core::{Context, Error, ErrorCode, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::entry::{CostEntry, CostRow};

/// Parameters of `cost.trace`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TraceCost {
    /// Identifier of the cost item.
    pub id: Uuid,
}

/// A history entry written under the same correlation id as the cost item.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TracedChange {
    /// What was done, e.g. `appointment.create`.
    pub action: String,
    /// Kind of the changed object, e.g. `appointment`.
    pub object_kind: String,
    /// Identifier of the changed object.
    pub object_id: Uuid,
    /// Identifier of the actor.
    pub actor: Uuid,
    /// When the change happened, RFC 3339 in UTC.
    pub occurred_at: String,
}

/// An event written under the same correlation id as the cost item. The payload is left out.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TracedEvent {
    /// Event name, e.g. `appointment.created`.
    pub name: String,
    /// When the event was written, RFC 3339 in UTC.
    pub occurred_at: String,
}

/// A cost item and what happened under its correlation id.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CostTraced {
    /// The cost item.
    pub item: CostEntry,
    /// History entries with the item's correlation id, oldest first; empty if there are none.
    pub history: Vec<TracedChange>,
    /// Events with the item's correlation id, oldest first; empty if there are none.
    pub events: Vec<TracedEvent>,
}

pub struct CostTrace;

impl Operation for CostTrace {
    type Params = TraceCost;
    type Output = CostTraced;
    const NAME: &'static str = "cost.trace";
    const DESCRIPTION: &'static str = "Returns one cost item together with the history entries (action, object, actor, time) and the events (name, time) that carry the same correlation id, so the action that caused the cost can be found. Event payloads are not included. An unknown item is not found. Operator only.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &TraceCost) -> Scope {
        Scope::Operator
    }

    async fn run(ctx: &mut Context<'_>, params: TraceCost) -> Result<CostTraced, Error> {
        let row = sqlx::query_as!(
            CostRow,
            r#"SELECT id, person_id, team_id, trigger_name, correlation_id, provider, unit,
                      quantity, amount_micro_eur, outcome,
                      (extract(epoch FROM occurred_at) * 1000000)::bigint AS "occurred_at_micros!"
               FROM cost_item WHERE id = $1"#,
            params.id,
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(|| Error::new(ErrorCode::NotFound))?;
        let correlation_id = row.correlation_id;

        let history = sqlx::query!(
            r#"SELECT action, object_kind, object_id, actor,
                      (extract(epoch FROM occurred_at) * 1000000)::bigint AS "at_micros!"
               FROM history WHERE correlation_id = $1 ORDER BY occurred_at, id"#,
            correlation_id,
        )
        .fetch_all(ctx.db())
        .await?;
        let events = sqlx::query!(
            r#"SELECT event,
                      (extract(epoch FROM created_at) * 1000000)::bigint AS "at_micros!"
               FROM outbox WHERE correlation_id = $1 ORDER BY created_at, id"#,
            correlation_id,
        )
        .fetch_all(ctx.db())
        .await?;

        Ok(CostTraced {
            item: row.into_entry()?,
            history: history
                .into_iter()
                .map(|change| {
                    Ok(TracedChange {
                        action: change.action,
                        object_kind: change.object_kind,
                        object_id: change.object_id,
                        actor: change.actor,
                        occurred_at: format_micros(change.at_micros)?,
                    })
                })
                .collect::<Result<_, Error>>()?,
            events: events
                .into_iter()
                .map(|event| {
                    Ok(TracedEvent {
                        name: event.event,
                        occurred_at: format_micros(event.at_micros)?,
                    })
                })
                .collect::<Result<_, Error>>()?,
        })
    }
}
register_operation!(CostTrace);

fn format_micros(micros: i64) -> Result<String, Error> {
    time::from_micros(micros)
        .map(|timestamp| timestamp.to_string())
        .map_err(|_| Error::new(ErrorCode::Internal).with("reason", "timestamp"))
}
