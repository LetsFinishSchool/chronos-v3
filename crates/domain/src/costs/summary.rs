//! Operation `cost.summary`: Kostensumme je Person und je Team für einen Zeitraum.

use std::str::FromStr;

use chronos_core::costs::MicroEur;
use chronos_core::schema::JsonSchema;
use chronos_core::time::{self, Timestamp};
use chronos_core::{Context, Error, ErrorCode, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// SQLSTATE `numeric_value_out_of_range`: die Summe passt nicht in `bigint`.
const NUMERIC_VALUE_OUT_OF_RANGE: &str = "22003";

/// Parameters of `cost.summary`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct SummarizeCosts {
    /// Start of the period as RFC 3339 timestamp, inclusive.
    pub from: String,
    /// End of the period as RFC 3339 timestamp, exclusive. Must not be before `from`.
    pub to: String,
    /// Only cost items of this provider; all providers if omitted.
    #[serde(default)]
    pub provider: Option<String>,
}

/// Whom the cost items of a line are charged to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "chronos_core::schema::schemars")]
pub enum Attributed {
    /// A person.
    Person,
    /// A team.
    Team,
}

/// Sum of the cost items charged to one person or one team.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CostSummaryLine {
    /// Whether `id` is a person or a team.
    pub kind: Attributed,
    /// Identifier of that person or team.
    pub id: Uuid,
    /// Number of cost items, failed ones included.
    pub count: i64,
    /// Sum of the amounts in micro-euros (1 EUR = 1,000,000).
    pub total_micro_eur: i64,
}

/// Sums per person and per team.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CostSummaryResult {
    /// One line per person or team, highest total first.
    pub lines: Vec<CostSummaryLine>,
    /// Sum over all lines in micro-euros.
    pub total_micro_eur: i64,
}

pub struct CostSummary;

impl Operation for CostSummary {
    type Params = SummarizeCosts;
    type Output = CostSummaryResult;
    const NAME: &'static str = "cost.summary";
    const DESCRIPTION: &'static str = "Sums the recorded cost items per person and per team for the period [from, to), highest total first, optionally for one provider. Failed calls are included. Amounts are whole micro-euros (1 EUR = 1,000,000). Operator only.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &SummarizeCosts) -> Scope {
        Scope::Operator
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: SummarizeCosts,
    ) -> Result<CostSummaryResult, Error> {
        let from = parse("from", &params.from)?;
        let to = parse("to", &params.to)?;
        if to < from {
            return Err(invalid("to", "before_from"));
        }
        let rows = sqlx::query!(
            r#"SELECT person_id, team_id, count(*) AS "count!",
                      COALESCE(sum(amount_micro_eur), 0)::bigint AS "total!"
               FROM cost_item
               WHERE occurred_at >= 'epoch'::timestamptz + $1::bigint / 1000000 * interval '1 second'
                                    + $1::bigint % 1000000 * interval '1 microsecond'
                 AND occurred_at < 'epoch'::timestamptz + $2::bigint / 1000000 * interval '1 second'
                                   + $2::bigint % 1000000 * interval '1 microsecond'
                 AND ($3::text IS NULL OR provider = $3)
               GROUP BY person_id, team_id
               ORDER BY 4 DESC, person_id, team_id"#,
            time::micros(from),
            time::micros(to),
            params.provider,
        )
        .fetch_all(ctx.db())
        .await
        .map_err(sum_error)?;

        let mut total = MicroEur::ZERO;
        let mut lines = Vec::with_capacity(rows.len());
        for row in rows {
            let amount = MicroEur::new(row.total).map_err(|_| overflow())?;
            total = total.checked_add(amount).ok_or_else(overflow)?;
            let (kind, id) = match (row.person_id, row.team_id) {
                (Some(person), None) => (Attributed::Person, person),
                (None, Some(team)) => (Attributed::Team, team),
                _ => return Err(Error::new(ErrorCode::Internal).with("reason", "attribution")),
            };
            lines.push(CostSummaryLine {
                kind,
                id,
                count: row.count,
                total_micro_eur: amount.get(),
            });
        }
        Ok(CostSummaryResult {
            lines,
            total_micro_eur: total.get(),
        })
    }
}
register_operation!(CostSummary);

pub(super) fn parse(field: &str, value: &str) -> Result<Timestamp, Error> {
    Timestamp::from_str(value).map_err(|_| invalid(field, "invalid"))
}

pub(super) fn invalid(field: &str, reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", field)
        .with("reason", reason)
}

fn overflow() -> Error {
    Error::new(ErrorCode::Internal).with("reason", "sum_overflow")
}

fn sum_error(error: sqlx::Error) -> Error {
    let out_of_range = error
        .as_database_error()
        .and_then(|e| e.code())
        .is_some_and(|code| code == NUMERIC_VALUE_OUT_OF_RANGE);
    if out_of_range {
        overflow()
    } else {
        error.into()
    }
}
