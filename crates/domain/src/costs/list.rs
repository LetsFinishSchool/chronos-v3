//! Operation `cost.list`: Einzelposten, filterbar, seitenweise.

use std::str::FromStr;

use chronos_core::schema::JsonSchema;
use chronos_core::time::{self, Timestamp};
use chronos_core::{Context, Error, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Attributed;
use super::entry::{CostEntry, CostRow};
use super::summary::{invalid, parse};

const DEFAULT_LIMIT: u32 = 50;
const MAX_LIMIT: u32 = 200;

/// Position after the last entry of a page.
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CostCursor {
    /// `occurred_at` of the last entry, as returned.
    pub occurred_at: String,
    /// `id` of the last entry.
    pub id: Uuid,
}

/// Parameters of `cost.list`.
#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListCosts {
    /// Start of the period as RFC 3339 timestamp, inclusive.
    pub from: String,
    /// End of the period as RFC 3339 timestamp, exclusive. Must not be before `from`.
    pub to: String,
    /// Only items charged to this kind; requires `id`.
    #[serde(default)]
    pub kind: Option<Attributed>,
    /// Only items charged to this person or team; requires `kind`.
    #[serde(default)]
    pub id: Option<Uuid>,
    /// Only cost items of this provider; all providers if omitted.
    #[serde(default)]
    pub provider: Option<String>,
    /// Page size, 1 to 200; 50 if omitted.
    #[serde(default)]
    pub limit: Option<u32>,
    /// `next_cursor` of the previous page; the first page if omitted.
    #[serde(default)]
    pub cursor: Option<CostCursor>,
}

/// One page of cost items, newest first.
#[derive(Debug, Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CostListed {
    /// Cost items, newest first.
    pub items: Vec<CostEntry>,
    /// Pass as `cursor` to get the next page; absent on the last page.
    pub next_cursor: Option<CostCursor>,
}

pub struct CostList;

impl Operation for CostList {
    type Params = ListCosts;
    type Output = CostListed;
    const NAME: &'static str = "cost.list";
    const DESCRIPTION: &'static str = "Lists the recorded cost items for the period [from, to), newest first, optionally for one person or team (`kind` and `id`) and one provider. Failed calls are included. Pages of `limit` items (default 50, at most 200); pass `next_cursor` as `cursor` for the next page. Amounts are whole micro-euros (1 EUR = 1,000,000). Operator only.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &ListCosts) -> Scope {
        Scope::Operator
    }

    async fn run(ctx: &mut Context<'_>, params: ListCosts) -> Result<CostListed, Error> {
        let from = parse("from", &params.from)?;
        let to = parse("to", &params.to)?;
        if to < from {
            return Err(invalid("to", "before_from"));
        }
        let (person, team) = match (params.kind, params.id) {
            (None, None) => (None, None),
            (Some(Attributed::Person), Some(id)) => (Some(id), None),
            (Some(Attributed::Team), Some(id)) => (None, Some(id)),
            (None, Some(_)) => return Err(invalid("kind", "required_with_id")),
            (Some(_), None) => return Err(invalid("id", "required_with_kind")),
        };
        let limit = params.limit.unwrap_or(DEFAULT_LIMIT);
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(invalid("limit", "out_of_range"));
        }
        let (cursor_micros, cursor_id) = match &params.cursor {
            Some(cursor) => {
                let at: Timestamp = Timestamp::from_str(&cursor.occurred_at)
                    .map_err(|_| invalid("cursor", "invalid"))?;
                (Some(time::micros(at)), Some(cursor.id))
            }
            None => (None, None),
        };

        let rows = sqlx::query_as!(
            CostRow,
            r#"SELECT id, person_id, team_id, trigger_name, correlation_id, provider, unit,
                      quantity, amount_micro_eur, outcome,
                      (extract(epoch FROM occurred_at) * 1000000)::bigint AS "occurred_at_micros!"
               FROM cost_item
               WHERE occurred_at >= 'epoch'::timestamptz + $1::bigint / 1000000 * interval '1 second'
                                    + $1::bigint % 1000000 * interval '1 microsecond'
                 AND occurred_at < 'epoch'::timestamptz + $2::bigint / 1000000 * interval '1 second'
                                   + $2::bigint % 1000000 * interval '1 microsecond'
                 AND ($3::text IS NULL OR provider = $3)
                 AND ($4::uuid IS NULL OR person_id = $4)
                 AND ($5::uuid IS NULL OR team_id = $5)
                 AND ($6::bigint IS NULL OR (occurred_at, id) <
                      ('epoch'::timestamptz + $6::bigint / 1000000 * interval '1 second'
                                            + $6::bigint % 1000000 * interval '1 microsecond',
                       $7::uuid))
               ORDER BY occurred_at DESC, id DESC
               LIMIT $8"#,
            time::micros(from),
            time::micros(to),
            params.provider,
            person,
            team,
            cursor_micros,
            cursor_id,
            i64::from(limit) + 1,
        )
        .fetch_all(ctx.db())
        .await?;

        let mut items = rows
            .into_iter()
            .map(CostRow::into_entry)
            .collect::<Result<Vec<_>, _>>()?;
        let page = usize::try_from(limit).unwrap_or(usize::MAX);
        let next_cursor = (items.len() > page).then(|| {
            items.truncate(page);
            items.last().map(|last| CostCursor {
                occurred_at: last.occurred_at.clone(),
                id: last.id,
            })
        });
        Ok(CostListed {
            items,
            next_cursor: next_cursor.flatten(),
        })
    }
}
register_operation!(CostList);
