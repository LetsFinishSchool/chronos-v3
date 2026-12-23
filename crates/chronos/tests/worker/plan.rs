//! `PlanConsumer` (#321): the worker plans deliveries only through `notification.plan`.

use chronos_core::{ConsumerRegistry, Environment, Error, Frame, Outbox, OutboxEvent, PersonId};
use chronos_domain::notifications::{Planned, Planner};
use chronos_domain::register_planner;
use chronos_worker::PlanConsumer;
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::support::{insert_event_with, is_processed};

const PLANNED: &str = "worker_plan_test.planned";
const UNPLANNED: &str = "worker_plan_test.unplanned";

/// The only recipient is the person who caused the event.
struct ActorPlanner;

impl Planner for ActorPlanner {
    const EVENT: &'static str = PLANNED;

    async fn plan(_: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        Ok(vec![Planned {
            recipient: PersonId::new(event.actor),
            params: json!({}),
        }])
    }
}
register_planner!(ActorPlanner);

fn registry(pool: &PgPool) -> ConsumerRegistry {
    let frame = Frame::new(pool.clone(), Environment::Production);
    let mut registry = ConsumerRegistry::new();
    registry.register(PLANNED, PlanConsumer::new(frame.clone()));
    registry.register(UNPLANNED, PlanConsumer::new(frame));
    registry
}

#[sqlx::test]
async fn plans_the_event_with_its_correlation_id_and_marks_it_processed(pool: PgPool) {
    let correlation_id = Uuid::new_v4();
    let id = insert_event_with(&pool, PLANNED, correlation_id).await;
    sqlx::query(
        "INSERT INTO push_subscription (person, endpoint, p256dh, auth) \
         SELECT actor, 'https://push.example/a', 'k', 'a' FROM outbox WHERE id = $1",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    let stats = Outbox::new(pool.clone())
        .process_batch(&registry(&pool), 10)
        .await
        .unwrap();

    assert_eq!((stats.processed, stats.failed), (1, 0));
    assert!(is_processed(&pool, id).await);
    let rows: Vec<(String, String, Uuid)> = sqlx::query_as(
        "SELECT channel, status, correlation_id FROM notification WHERE event_id = $1",
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        rows,
        [("push".to_owned(), "pending".to_owned(), correlation_id)]
    );
}

#[sqlx::test]
async fn an_event_the_operation_cannot_plan_stays_unprocessed(pool: PgPool) {
    let id = insert_event_with(&pool, UNPLANNED, Uuid::new_v4()).await;

    let stats = Outbox::new(pool.clone())
        .process_batch(&registry(&pool), 10)
        .await
        .unwrap();

    assert_eq!((stats.processed, stats.failed), (0, 1));
    assert!(!is_processed(&pool, id).await);
}
