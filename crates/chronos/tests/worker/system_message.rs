//! `SystemMessageConsumer` (#426): der Worker legt Systemnachrichten nur über
//! `message.record_system` an, und eine Absage kommt als Nachricht im Termin an.

use chronos_core::{ActorKind, ConsumerRegistry, Environment, Frame, Outbox, Run};
use chronos_domain::messages::SYSTEM_MESSAGE_EVENTS;
use chronos_worker::SystemMessageConsumer;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::support::{insert_event_with, is_processed};

fn registry(frame: &Frame) -> ConsumerRegistry {
    let mut registry = ConsumerRegistry::new();
    for event in SYSTEM_MESSAGE_EVENTS {
        registry.register(event, SystemMessageConsumer::new(frame.clone()));
    }
    registry
}

#[sqlx::test]
async fn a_cancelled_appointment_shows_its_system_message_after_the_worker_ran(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let caller = frame.test_actor(ActorKind::Person).await.unwrap();
    let team: Uuid = sqlx::query_scalar("INSERT INTO team (name) VALUES ('Chor') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(caller.id().uuid())
        .bind(team)
        .execute(&pool)
        .await
        .unwrap();
    let appointment: Uuid = sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, 'meeting', 'Probe', now() + interval '1 day', now() + interval '2 days', \
                 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .fetch_one(&pool)
    .await
    .unwrap();
    let correlation_id = Uuid::new_v4();
    frame
        .execute(
            &caller,
            "appointment.cancel",
            json!({ "id": appointment }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    let stats = Outbox::new(pool.clone())
        .process_batch(&registry(&frame), 10)
        .await
        .unwrap();

    assert_eq!((stats.processed, stats.failed), (1, 0));
    let page = frame
        .execute(
            &caller,
            "message.list",
            json!({ "appointment_id": appointment }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap()
        .result;
    let messages = page["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["kind"], "system");
    assert_eq!(messages[0]["author"], json!(null));
    assert_eq!(messages[0]["params"], json!({ "type": "cancelled" }));
    let history_correlation: Uuid = sqlx::query_scalar(
        "SELECT correlation_id FROM history WHERE action = 'message.record_system'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(history_correlation, correlation_id);
}

#[sqlx::test]
async fn an_event_the_operation_rejects_stays_unprocessed(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let id = insert_event_with(&pool, "appointment.cancelled", Uuid::new_v4()).await;

    let stats = Outbox::new(pool.clone())
        .process_batch(&registry(&frame), 10)
        .await
        .unwrap();

    assert_eq!((stats.processed, stats.failed), (0, 1));
    assert!(!is_processed(&pool, id).await);
}
