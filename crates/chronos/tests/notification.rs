//! Tabelle `notification` und Modul `notifications` (#315) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::PersonId;
use chronos_core::accounts::find_or_create_by_subject;
use chronos_domain::notifications::{
    Channel, EventId, NotificationId, PlannedNotification, insert_planned,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn person(pool: &PgPool, subject: &str) -> PersonId {
    let mut connection = pool.acquire().await.unwrap();
    find_or_create_by_subject(&mut connection, subject, None)
        .await
        .unwrap()
}

async fn event(pool: &PgPool, actor: PersonId) -> EventId {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ('appointment.created', '{}', $1, $2) RETURNING id",
    )
    .bind(actor.uuid())
    .bind(Uuid::new_v4())
    .fetch_one(pool)
    .await
    .unwrap();
    EventId::new(id)
}

fn planned(
    event_id: EventId,
    recipient: PersonId,
    trigger_actor: PersonId,
    channel: Channel,
) -> PlannedNotification {
    PlannedNotification {
        event_id,
        kind: "appointment.created".to_owned(),
        recipient,
        channel,
        trigger_actor,
        correlation_id: Uuid::new_v4(),
        params: json!({ "title": "Probe" }),
        fallback_of: None,
    }
}

async fn count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM notification")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn inserting_the_same_event_recipient_and_channel_twice_yields_one_row(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let recipient = person(&pool, "recipient").await;
    let event_id = event(&pool, actor).await;
    let first = planned(event_id, recipient, actor, Channel::Push);
    let mut again = planned(event_id, recipient, actor, Channel::Push);
    again.params = json!({ "title": "Andere Parameter" });
    let mut connection = pool.acquire().await.unwrap();

    assert!(insert_planned(&mut connection, &first).await.unwrap());
    assert!(!insert_planned(&mut connection, &again).await.unwrap());

    assert_eq!(count(&pool).await, 1);
    let params: serde_json::Value = sqlx::query_scalar("SELECT params FROM notification")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        params,
        json!({ "title": "Probe" }),
        "bestehende Zeile bleibt unverändert"
    );
}

#[sqlx::test]
async fn another_channel_or_recipient_is_a_separate_row(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let recipient = person(&pool, "recipient").await;
    let other = person(&pool, "other").await;
    let event_id = event(&pool, actor).await;
    let mut connection = pool.acquire().await.unwrap();

    for (who, channel) in [
        (recipient, Channel::Push),
        (recipient, Channel::Email),
        (other, Channel::Push),
    ] {
        assert!(
            insert_planned(&mut connection, &planned(event_id, who, actor, channel))
                .await
                .unwrap()
        );
    }

    assert_eq!(count(&pool).await, 3);
}

#[sqlx::test]
async fn a_new_row_is_pending_without_attempts_and_keeps_the_log_fields(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let recipient = person(&pool, "recipient").await;
    let event_id = event(&pool, actor).await;
    let planned = planned(event_id, recipient, actor, Channel::Email);
    let mut connection = pool.acquire().await.unwrap();
    insert_planned(&mut connection, &planned).await.unwrap();

    let row: (String, i32, Uuid, Uuid, Uuid, String, Option<i64>) = sqlx::query_as(
        "SELECT status, attempts, trigger_actor, recipient, correlation_id, channel, fallback_of \
         FROM notification",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(
        row,
        (
            "pending".to_owned(),
            0,
            actor.uuid(),
            recipient.uuid(),
            planned.correlation_id,
            "email".to_owned(),
            None
        )
    );
}

#[sqlx::test]
async fn the_database_rejects_unknown_channel_status_and_empty_kind(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let event_id = event(&pool, actor).await;
    let insert = |channel: &'static str, status: &'static str, kind: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query(
                "INSERT INTO notification \
                     (event_id, kind, recipient, channel, trigger_actor, correlation_id, params, \
                      status) \
                 VALUES ($1, $2, $3, $4, $3, $5, '{}', $6)",
            )
            .bind(event_id.get())
            .bind(kind)
            .bind(actor.uuid())
            .bind(channel)
            .bind(Uuid::new_v4())
            .bind(status)
            .execute(&pool)
            .await
        }
    };

    assert!(insert("sms", "pending", "x").await.is_err());
    assert!(insert("push", "done", "x").await.is_err());
    assert!(insert("push", "pending", "").await.is_err());
    assert!(insert("push", "pending", "x").await.is_ok());
}

#[sqlx::test]
async fn a_fallback_refers_to_an_existing_row(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let recipient = person(&pool, "recipient").await;
    let event_id = event(&pool, actor).await;
    let mut connection = pool.acquire().await.unwrap();
    let mut fallback = planned(event_id, recipient, actor, Channel::Email);
    fallback.fallback_of = Some(NotificationId::new(9999));

    assert!(insert_planned(&mut connection, &fallback).await.is_err());
}
