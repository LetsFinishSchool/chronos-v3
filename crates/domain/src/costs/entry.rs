//! Einzelposten, wie `cost.list` und `cost.trace` ihn ausgeben.

use chronos_core::schema::JsonSchema;
use chronos_core::time;
use chronos_core::{Error, ErrorCode};
use serde::Serialize;
use uuid::Uuid;

use super::Attributed;

/// Whom a cost item is charged to.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CostAttribution {
    /// Whether `id` is a person or a team.
    pub kind: Attributed,
    /// Identifier of that person or team.
    pub id: Uuid,
}

/// Result of the billed provider call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "chronos_core::schema::schemars")]
pub enum CostOutcome {
    /// The provider call succeeded.
    Succeeded,
    /// The provider call failed; it can still be charged.
    Failed,
}

/// One recorded cost item.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CostEntry {
    /// Identifier of the cost item.
    pub id: Uuid,
    /// Person or team the item is charged to.
    pub attribution: CostAttribution,
    /// Name of the operation or event that caused the call, e.g. `appointment.created`.
    pub trigger_name: String,
    /// Links the item to history entries and events (`cost.trace` follows it).
    pub correlation_id: Uuid,
    /// Provider that was called.
    pub provider: String,
    /// What `quantity` counts, e.g. `email`.
    pub unit: String,
    /// Number of units.
    pub quantity: i64,
    /// Amount in micro-euros (1 EUR = 1,000,000).
    pub amount_micro_eur: i64,
    /// Whether the provider call succeeded.
    pub outcome: CostOutcome,
    /// When the call was recorded, RFC 3339 in UTC.
    pub occurred_at: String,
}

/// The columns of `cost_item` as read from the database.
pub(super) struct CostRow {
    pub id: Uuid,
    pub person_id: Option<Uuid>,
    pub team_id: Option<Uuid>,
    pub trigger_name: String,
    pub correlation_id: Uuid,
    pub provider: String,
    pub unit: String,
    pub quantity: i64,
    pub amount_micro_eur: i64,
    pub outcome: String,
    pub occurred_at_micros: i64,
}

impl CostRow {
    pub(super) fn into_entry(self) -> Result<CostEntry, Error> {
        let attribution = match (self.person_id, self.team_id) {
            (Some(id), None) => CostAttribution {
                kind: Attributed::Person,
                id,
            },
            (None, Some(id)) => CostAttribution {
                kind: Attributed::Team,
                id,
            },
            _ => return Err(internal("attribution")),
        };
        let outcome = match self.outcome.as_str() {
            "succeeded" => CostOutcome::Succeeded,
            "failed" => CostOutcome::Failed,
            _ => return Err(internal("outcome")),
        };
        let occurred_at = time::from_micros(self.occurred_at_micros)
            .map_err(|_| internal("timestamp"))?
            .to_string();
        Ok(CostEntry {
            id: self.id,
            attribution,
            trigger_name: self.trigger_name,
            correlation_id: self.correlation_id,
            provider: self.provider,
            unit: self.unit,
            quantity: self.quantity,
            amount_micro_eur: self.amount_micro_eur,
            outcome,
            occurred_at,
        })
    }
}

fn internal(reason: &str) -> Error {
    Error::new(ErrorCode::Internal).with("reason", reason)
}
