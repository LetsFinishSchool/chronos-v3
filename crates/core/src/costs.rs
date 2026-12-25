//! Kostenposten: Einzelposten je kostenverursachendem Aufruf (K-005, RB-010, QA-009).

use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use sqlx::PgPool;
use uuid::Uuid;

use crate::actor::PersonId;

/// Amount in micro-euros (1 EUR = 1,000,000). Never negative. Only EUR exists; callers convert
/// foreign currencies before recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MicroEur(i64);

/// The given amount is negative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NegativeAmount(pub i64);

impl fmt::Display for NegativeAmount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "amount {} micro-euros is negative", self.0)
    }
}

impl std::error::Error for NegativeAmount {}

impl MicroEur {
    pub const ZERO: Self = Self(0);

    pub const fn new(micro_eur: i64) -> Result<Self, NegativeAmount> {
        if micro_eur < 0 {
            Err(NegativeAmount(micro_eur))
        } else {
            Ok(Self(micro_eur))
        }
    }

    pub const fn get(self) -> i64 {
        self.0
    }

    /// `None` on overflow: sums never wrap silently.
    pub const fn checked_add(self, other: Self) -> Option<Self> {
        match self.0.checked_add(other.0) {
            Some(sum) => Some(Self(sum)),
            None => None,
        }
    }
}

/// Whom a cost item is charged to. There is deliberately no default and no "none" variant:
/// items that cannot be attributed do not exist (K-005).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Attribution {
    Person(PersonId),
    /// A team id; `core` does not know the domain type `TeamId`.
    Team(Uuid),
}

/// Result of the billed call. Failed calls can still be charged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    Succeeded,
    Failed,
}

impl Outcome {
    const fn as_db(self) -> &'static str {
        match self {
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
        }
    }
}

/// Identifier of a stored cost item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CostItemId(Uuid);

impl CostItemId {
    pub const fn uuid(self) -> Uuid {
        self.0
    }
}

/// One billable call to a provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostItem {
    pub attribution: Attribution,
    /// Name of the operation or event that caused the call, e.g. `appointment.created`.
    pub trigger_name: String,
    /// Links the item to history and events (K-009).
    pub correlation_id: Uuid,
    pub provider: String,
    /// What `quantity` counts, e.g. `email`, `message`, `token`.
    pub unit: String,
    pub quantity: u64,
    pub amount: MicroEur,
    pub outcome: Outcome,
}

/// Why a cost item could not be recorded.
#[derive(Debug)]
pub enum CostError {
    /// The quantity does not fit the database column.
    QuantityOutOfRange(u64),
    Database(sqlx::Error),
}

impl fmt::Display for CostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QuantityOutOfRange(quantity) => {
                write!(f, "quantity {quantity} is out of range")
            }
            Self::Database(error) => write!(f, "cost item not stored: {error}"),
        }
    }
}

impl std::error::Error for CostError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::QuantityOutOfRange(_) => None,
            Self::Database(error) => Some(error),
        }
    }
}

impl From<sqlx::Error> for CostError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

/// What a provider call is booked as. All fields are required: there is no default, so a call
/// cannot be metered without an attribution (K-005).
///
/// ```compile_fail,E0063
/// use chronos_core::costs::CallMeta;
/// use uuid::Uuid;
///
/// let _ = CallMeta {
///     trigger_name: "appointment.created".to_owned(),
///     correlation_id: Uuid::nil(),
///     provider: "mail".to_owned(),
///     unit: "email".to_owned(),
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallMeta {
    pub attribution: Attribution,
    /// Name of the operation or event that caused the call, e.g. `appointment.created`.
    pub trigger_name: String,
    /// Links the item to history and events (K-009).
    pub correlation_id: Uuid,
    pub provider: String,
    /// What the quantity counts, e.g. `email`, `message`, `token`.
    pub unit: String,
}

/// What the provider charged for one call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Billing {
    pub quantity: u64,
    pub amount: MicroEur,
}

/// Result of a provider call together with its bill. A failed call may or may not have been
/// charged; a successful one always is.
#[derive(Debug)]
pub enum Metered<T, E> {
    Succeeded { value: T, billing: Billing },
    Failed { error: E, billing: Option<Billing> },
}

/// Result of a metered call: the provider result is always handed back unchanged, next to the
/// outcome of booking it.
#[derive(Debug)]
pub struct Settled<T, E> {
    pub result: Result<T, E>,
    /// `Ok(None)`: the call was not charged, nothing to book.
    pub booking: Result<Option<CostItemId>, CostError>,
}

/// Stores cost items.
#[derive(Clone, Debug)]
pub struct CostRecorder {
    pool: PgPool,
}

impl CostRecorder {
    pub const fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Stores the item on its own connection, never in the transaction of an operation: the
    /// provider call has happened and is billed even if the operation rolls back afterwards.
    pub async fn record(&self, item: &CostItem) -> Result<CostItemId, CostError> {
        let quantity = i64::try_from(item.quantity)
            .map_err(|_| CostError::QuantityOutOfRange(item.quantity))?;
        let (person, team) = match item.attribution {
            Attribution::Person(person) => (Some(person.uuid()), None),
            Attribution::Team(team) => (None, Some(team)),
        };
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO cost_item (person_id, team_id, trigger_name, correlation_id, provider, \
             unit, quantity, amount_micro_eur, outcome, occurred_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now()) RETURNING id",
        )
        .bind(person)
        .bind(team)
        .bind(&item.trigger_name)
        .bind(item.correlation_id)
        .bind(&item.provider)
        .bind(&item.unit)
        .bind(quantity)
        .bind(item.amount.get())
        .bind(item.outcome.as_db())
        .fetch_one(&self.pool)
        .await?;
        Ok(CostItemId(id))
    }

    /// The hull around every cost-causing provider call (dependency rule 4): runs `call`, books
    /// the bill if there is one, whether the call succeeded or failed, and returns the call's
    /// result unchanged. If booking fails, the error is logged with the correlation id and
    /// returned next to the result, so neither is lost.
    pub async fn metered<T, E>(
        &self,
        meta: CallMeta,
        call: impl Future<Output = Metered<T, E>>,
    ) -> Settled<T, E> {
        let (result, billing, outcome) = match call.await {
            Metered::Succeeded { value, billing } => (Ok(value), Some(billing), Outcome::Succeeded),
            Metered::Failed { error, billing } => (Err(error), billing, Outcome::Failed),
        };
        let booking = match billing {
            None => Ok(None),
            Some(billing) => {
                let item = CostItem {
                    attribution: meta.attribution,
                    trigger_name: meta.trigger_name,
                    correlation_id: meta.correlation_id,
                    provider: meta.provider,
                    unit: meta.unit,
                    quantity: billing.quantity,
                    amount: billing.amount,
                    outcome,
                };
                self.record(&item).await.map(Some).inspect_err(|error| {
                    tracing::error!(
                        correlation_id = %item.correlation_id,
                        provider = %item.provider,
                        trigger = %item.trigger_name,
                        %error,
                        "billed provider call could not be booked"
                    );
                })
            }
        };
        Settled { result, booking }
    }
}

/// What channels see of cost recording: the same hull as [`CostRecorder::metered`], but without
/// the database. Channels reach cost-causing providers only through it (K-005, rule 4). The
/// real implementation is [`RecordingCostSink`], which prices the call and stores a [`CostItem`].
pub trait CostSink: Send + Sync {
    /// Runs `call`, books its bill if there is one and hands the call's result back unchanged.
    /// The channel does not know tariffs: it reports the quantity and leaves `amount` at zero,
    /// the sink prices it.
    fn metered<T: Send, E: Send>(
        &self,
        meta: CallMeta,
        call: impl Future<Output = Metered<T, E>> + Send,
    ) -> impl Future<Output = Settled<T, E>> + Send;
}

/// Price per unit of a provider, as configured by the operator. Channels report quantities with
/// amount zero; the sink looks the price up here (K-005).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tariffs(HashMap<(String, String), MicroEur>);

/// The tariff list is not of the form `provider/unit=micro_eur,...`. Never contains the input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidTariffs(&'static str);

impl fmt::Display for InvalidTariffs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for InvalidTariffs {}

impl Tariffs {
    /// Price of one unit; no entry counts as free (the call is still booked).
    pub fn price(&self, provider: &str, unit: &str) -> MicroEur {
        self.0
            .get(&(provider.to_owned(), unit.to_owned()))
            .copied()
            .unwrap_or(MicroEur::ZERO)
    }
}

impl FromStr for Tariffs {
    type Err = InvalidTariffs;

    /// Form `smtp/email=0,web-push/push=0`; empty parts are ignored.
    fn from_str(list: &str) -> Result<Self, Self::Err> {
        let mut prices = HashMap::new();
        for entry in list.split(',').map(str::trim).filter(|e| !e.is_empty()) {
            let (key, price) = entry.split_once('=').ok_or(InvalidTariffs(
                "entry is not of the form provider/unit=micro_eur",
            ))?;
            let (provider, unit) = key.split_once('/').ok_or(InvalidTariffs(
                "entry is not of the form provider/unit=micro_eur",
            ))?;
            let (provider, unit) = (provider.trim(), unit.trim());
            if provider.is_empty() || unit.is_empty() {
                return Err(InvalidTariffs("provider and unit must not be empty"));
            }
            let price = price
                .trim()
                .parse::<i64>()
                .ok()
                .and_then(|value| MicroEur::new(value).ok())
                .ok_or(InvalidTariffs(
                    "price must be a whole number of micro-euros, not negative",
                ))?;
            if prices
                .insert((provider.to_owned(), unit.to_owned()), price)
                .is_some()
            {
                return Err(InvalidTariffs("a provider/unit pair is listed twice"));
            }
        }
        Ok(Self(prices))
    }
}

/// Books every metered call as a cost item, priced from the tariffs. A call without a bill
/// (`Failed { billing: None }`) is not booked, as with [`CostRecorder::metered`].
#[derive(Clone, Debug)]
pub struct RecordingCostSink {
    recorder: CostRecorder,
    tariffs: Tariffs,
}

impl RecordingCostSink {
    pub const fn new(recorder: CostRecorder, tariffs: Tariffs) -> Self {
        Self { recorder, tariffs }
    }
}

impl CostSink for RecordingCostSink {
    async fn metered<T: Send, E: Send>(
        &self,
        meta: CallMeta,
        call: impl Future<Output = Metered<T, E>> + Send,
    ) -> Settled<T, E> {
        let price = self.tariffs.price(&meta.provider, &meta.unit);
        let priced = async {
            match call.await {
                Metered::Succeeded { value, billing } => Metered::Succeeded {
                    value,
                    billing: Billing {
                        amount: price,
                        ..billing
                    },
                },
                Metered::Failed { error, billing } => Metered::Failed {
                    error,
                    billing: billing.map(|billing| Billing {
                        amount: price,
                        ..billing
                    }),
                },
            }
        };
        self.recorder.metered(meta, priced).await
    }
}

/// Runs the call and only logs the bill, for tests that need no database. Books nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopCostSink;

impl CostSink for NoopCostSink {
    async fn metered<T: Send, E: Send>(
        &self,
        meta: CallMeta,
        call: impl Future<Output = Metered<T, E>> + Send,
    ) -> Settled<T, E> {
        let (result, billing) = match call.await {
            Metered::Succeeded { value, billing } => (Ok(value), Some(billing)),
            Metered::Failed { error, billing } => (Err(error), billing),
        };
        if let Some(billing) = billing {
            tracing::info!(
                correlation_id = %meta.correlation_id,
                provider = %meta.provider,
                trigger = %meta.trigger_name,
                quantity = billing.quantity,
                "cost not recorded: no cost sink is configured"
            );
        }
        Settled {
            result,
            booking: Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn micro_eur_rejects_negative_values() {
        assert_eq!(MicroEur::new(-1), Err(NegativeAmount(-1)));
        assert_eq!(MicroEur::new(0), Ok(MicroEur::ZERO));
        assert_eq!(MicroEur::new(i64::MAX).unwrap().get(), i64::MAX);
    }

    #[test]
    fn micro_eur_sums_do_not_overflow_silently() {
        let max = MicroEur::new(i64::MAX).unwrap();
        let one = MicroEur::new(1).unwrap();
        assert_eq!(max.checked_add(one), None);
        assert_eq!(one.checked_add(one), MicroEur::new(2).ok());
    }

    fn meta() -> CallMeta {
        CallMeta {
            attribution: Attribution::Person(PersonId::new(Uuid::new_v4())),
            trigger_name: "appointment.created".to_owned(),
            correlation_id: Uuid::new_v4(),
            provider: "smtp".to_owned(),
            unit: "email".to_owned(),
        }
    }

    const BILL: Billing = Billing {
        quantity: 1,
        amount: MicroEur::ZERO,
    };

    #[tokio::test]
    async fn the_noop_sink_runs_the_call_and_books_nothing() {
        let ok = NoopCostSink
            .metered(meta(), async {
                Metered::<_, String>::Succeeded {
                    value: 7,
                    billing: BILL,
                }
            })
            .await;
        let failed = NoopCostSink
            .metered(meta(), async {
                Metered::<u8, _>::Failed {
                    error: "refused".to_owned(),
                    billing: Some(BILL),
                }
            })
            .await;

        assert_eq!(ok.result, Ok(7));
        assert!(matches!(ok.booking, Ok(None)));
        assert_eq!(failed.result, Err("refused".to_owned()));
        assert!(matches!(failed.booking, Ok(None)));
    }

    #[test]
    fn tariffs_parse_prices_per_provider_and_unit() {
        let tariffs: Tariffs = "smtp/email=1000, web-push/push=0".parse().unwrap();
        assert_eq!(tariffs.price("smtp", "email"), MicroEur::new(1000).unwrap());
        assert_eq!(tariffs.price("web-push", "push"), MicroEur::ZERO);
        assert_eq!(tariffs.price("smtp", "sms"), MicroEur::ZERO);
        assert_eq!("".parse::<Tariffs>().unwrap(), Tariffs::default());
    }

    #[test]
    fn invalid_tariffs_are_rejected_without_echoing_the_input() {
        for bad in [
            "smtp/email",
            "smtp=1",
            "smtp/email=-1",
            "smtp/email=abc",
            "smtp/email=1.5",
            "/email=1",
            "smtp/=1",
            "smtp/email=1,smtp/email=2",
            "smtp/email=99999999999999999999",
        ] {
            let error = bad.parse::<Tariffs>().unwrap_err().to_string();
            assert!(!error.contains(bad), "{error}");
        }
    }
}
