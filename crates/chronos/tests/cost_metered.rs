//! Hülle `CostRecorder::metered` (#316) gegen echtes PostgreSQL und einen simulierten Anbieter.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use std::io;
use std::sync::{Arc, Mutex};

use chronos_core::costs::{
    Attribution, Billing, CallMeta, CostError, CostRecorder, Metered, MicroEur,
};
use chronos_domain as _;
use serde_json::Value;
use sqlx::PgPool;
use tracing::instrument::WithSubscriber;
use tracing_subscriber::fmt::MakeWriter;
use uuid::Uuid;

/// Simulated provider: what it answers and what it charges are fixed by the test.
enum Simulated {
    Success { quantity: u64, micro_eur: i64 },
    ChargedFailure { quantity: u64, micro_eur: i64 },
    UnchargedFailure,
}

impl Simulated {
    async fn call(self) -> Metered<&'static str, &'static str> {
        let billing = |quantity, micro_eur| Billing {
            quantity,
            amount: MicroEur::new(micro_eur).unwrap(),
        };
        match self {
            Self::Success {
                quantity,
                micro_eur,
            } => Metered::Succeeded {
                value: "sent",
                billing: billing(quantity, micro_eur),
            },
            Self::ChargedFailure {
                quantity,
                micro_eur,
            } => Metered::Failed {
                error: "rejected",
                billing: Some(billing(quantity, micro_eur)),
            },
            Self::UnchargedFailure => Metered::Failed {
                error: "unreachable",
                billing: None,
            },
        }
    }
}

fn meta(correlation_id: Uuid) -> CallMeta {
    CallMeta {
        attribution: Attribution::Team(Uuid::new_v4()),
        trigger_name: "appointment.created".to_owned(),
        correlation_id,
        provider: "mail".to_owned(),
        unit: "email".to_owned(),
    }
}

async fn items(pool: &PgPool) -> Vec<(String, i64, i64, Uuid)> {
    sqlx::query_as(
        "SELECT outcome, quantity, amount_micro_eur, correlation_id FROM cost_item ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test]
async fn cost_hull_books_a_successful_call_as_succeeded(pool: PgPool) {
    let correlation_id = Uuid::new_v4();
    let settled = CostRecorder::new(pool.clone())
        .metered(
            meta(correlation_id),
            Simulated::Success {
                quantity: 2,
                micro_eur: 1500,
            }
            .call(),
        )
        .await;

    assert_eq!(settled.result, Ok("sent"));
    assert!(settled.booking.unwrap().is_some());
    assert_eq!(
        items(&pool).await,
        [("succeeded".to_owned(), 2, 1500, correlation_id)]
    );
}

#[sqlx::test]
async fn cost_hull_books_a_charged_failure_as_failed_with_its_amount(pool: PgPool) {
    let correlation_id = Uuid::new_v4();
    let settled = CostRecorder::new(pool.clone())
        .metered(
            meta(correlation_id),
            Simulated::ChargedFailure {
                quantity: 1,
                micro_eur: 40_000,
            }
            .call(),
        )
        .await;

    assert_eq!(settled.result, Err("rejected"));
    assert!(settled.booking.unwrap().is_some());
    assert_eq!(
        items(&pool).await,
        [("failed".to_owned(), 1, 40_000, correlation_id)]
    );
}

#[sqlx::test]
async fn cost_hull_books_nothing_for_an_uncharged_failure(pool: PgPool) {
    let settled = CostRecorder::new(pool.clone())
        .metered(meta(Uuid::new_v4()), Simulated::UnchargedFailure.call())
        .await;

    assert_eq!(settled.result, Err("unreachable"));
    assert!(settled.booking.unwrap().is_none());
    assert!(items(&pool).await.is_empty());
}

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl LogBuffer {
    fn lines(&self) -> Vec<Value> {
        let bytes = self.0.lock().unwrap().clone();
        String::from_utf8(bytes)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
}

impl io::Write for LogBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for LogBuffer {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[sqlx::test]
async fn cost_hull_returns_result_and_booking_error_and_logs_the_correlation_id(pool: PgPool) {
    let correlation_id = Uuid::new_v4();
    let buffer = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_ansi(false)
        .with_writer(buffer.clone())
        .finish();

    // A quantity beyond the database column makes booking fail, the call itself succeeded.
    let settled = CostRecorder::new(pool.clone())
        .metered(
            meta(correlation_id),
            Simulated::Success {
                quantity: u64::MAX,
                micro_eur: 1500,
            }
            .call(),
        )
        .with_subscriber(subscriber)
        .await;

    assert_eq!(settled.result, Ok("sent"));
    assert!(matches!(
        settled.booking,
        Err(CostError::QuantityOutOfRange(u64::MAX))
    ));
    assert!(items(&pool).await.is_empty());

    let errors: Vec<Value> = buffer
        .lines()
        .into_iter()
        .filter(|line| line["level"] == "ERROR")
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors[0]["fields"]["correlation_id"],
        correlation_id.to_string()
    );
}
