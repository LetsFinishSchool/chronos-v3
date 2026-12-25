//! Operation `notification.plan` (#321) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::accounts::find_or_create_by_subject;
use chronos_core::{
    ActorKind, Environment, ErrorCode, Frame, OutboxEvent, PersonId, Principal, Run,
};
use chronos_domain::notifications::{Planned, Planner, planned_events};
use chronos_domain::register_planner;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use tower::ServiceExt;
use uuid::Uuid;

const EVENT: &str = "plan_test.happened";

/// Nimmt die Empfänger aus `payload.recipients` (Personenkennungen).
struct TestPlanner;

impl Planner for TestPlanner {
    const EVENT: &'static str = EVENT;

    async fn plan(
        _: &mut PgConnection,
        event: &OutboxEvent,
    ) -> Result<Vec<Planned>, chronos_core::Error> {
        let recipients = event.payload["recipients"].as_array().unwrap();
        Ok(recipients
            .iter()
            .map(|id| Planned {
                recipient: PersonId::new(id.as_str().unwrap().parse().unwrap()),
                params: json!({ "title": "Probe" }),
            })
            .collect())
    }
}
register_planner!(TestPlanner);

async fn person(pool: &PgPool, subject: &str) -> PersonId {
    let mut connection = pool.acquire().await.unwrap();
    find_or_create_by_subject(&mut connection, subject, None)
        .await
        .unwrap()
}

async fn subscribe(pool: &PgPool, person: PersonId, endpoint: &str) {
    sqlx::query(
        "INSERT INTO push_subscription (person, endpoint, p256dh, auth) VALUES ($1, $2, 'k', 'a')",
    )
    .bind(person.uuid())
    .bind(endpoint)
    .execute(pool)
    .await
    .unwrap();
}

async fn set_email(pool: &PgPool, person: PersonId, confirmed: bool) {
    sqlx::query(
        "UPDATE person SET notify_email = 'p@example.org', \
         notify_email_confirmed_at = CASE WHEN $2 THEN now() END WHERE id = $1",
    )
    .bind(person.uuid())
    .bind(confirmed)
    .execute(pool)
    .await
    .unwrap();
}

struct Emitted {
    id: i64,
    correlation_id: Uuid,
    actor: PersonId,
}

async fn emit(pool: &PgPool, name: &str, recipients: &[PersonId]) -> Emitted {
    let actor = person(pool, "trigger").await;
    let correlation_id = Uuid::new_v4();
    let ids: Vec<String> = recipients.iter().map(|r| r.uuid().to_string()).collect();
    let id = sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(name)
    .bind(json!({ "recipients": ids }))
    .bind(actor.uuid())
    .bind(correlation_id)
    .fetch_one(pool)
    .await
    .unwrap();
    Emitted {
        id,
        correlation_id,
        actor,
    }
}

async fn plan(frame: &Frame, event: &Emitted) -> Value {
    frame
        .execute(
            &frame.rule_principal(),
            "notification.plan",
            json!({ "event_id": event.id }),
            event.correlation_id,
            Run::Apply,
        )
        .await
        .unwrap()
        .result
}

/// (Empfänger, Kanal, Status, Grund) aller Zeilen, nach Empfänger und Kanal sortiert.
async fn rows(pool: &PgPool) -> Vec<(Uuid, String, String, Option<String>)> {
    sqlx::query_as(
        "SELECT recipient, channel, status, last_error FROM notification ORDER BY recipient, channel",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

fn frame(pool: &PgPool) -> Frame {
    Frame::new(pool.clone(), Environment::Test)
}

#[sqlx::test]
async fn creates_one_row_per_recipient_and_allowed_channel_and_repeating_adds_nothing(
    pool: PgPool,
) {
    let both = person(&pool, "both").await;
    let push_only = person(&pool, "push-only").await;
    subscribe(&pool, both, "https://push.example/both").await;
    subscribe(&pool, push_only, "https://push.example/push-only").await;
    set_email(&pool, both, true).await;
    let event = emit(&pool, EVENT, &[both, push_only]).await;
    let frame = frame(&pool);

    let first = plan(&frame, &event).await;
    let after_first = rows(&pool).await;
    let second = plan(&frame, &event).await;

    assert_eq!(first, json!({ "planned": 3, "skipped": 0, "existing": 0 }));
    assert_eq!(second, json!({ "planned": 0, "skipped": 0, "existing": 3 }));
    assert_eq!(after_first.len(), 3);
    assert_eq!(rows(&pool).await, after_first);
}

#[sqlx::test]
async fn chooses_channels_by_subscription_and_confirmed_address(pool: PgPool) {
    let nothing = person(&pool, "nothing").await;
    let unconfirmed = person(&pool, "unconfirmed").await;
    let push_only = person(&pool, "push-only").await;
    let both = person(&pool, "both").await;
    set_email(&pool, unconfirmed, false).await;
    subscribe(&pool, push_only, "https://push.example/push-only").await;
    subscribe(&pool, both, "https://push.example/both").await;
    set_email(&pool, both, true).await;
    let event = emit(&pool, EVENT, &[nothing, unconfirmed, push_only, both]).await;

    let summary = plan(&frame(&pool), &event).await;

    assert_eq!(
        summary,
        json!({ "planned": 3, "skipped": 2, "existing": 0 })
    );
    let all = rows(&pool).await;
    let of = |id: PersonId| -> Vec<(&str, &str, Option<&str>)> {
        all.iter()
            .filter(|row| row.0 == id.uuid())
            .map(|row| (row.1.as_str(), row.2.as_str(), row.3.as_deref()))
            .collect()
    };
    assert_eq!(of(nothing), [("push", "skipped", Some("no_target"))]);
    assert_eq!(of(unconfirmed), [("push", "skipped", Some("no_target"))]);
    assert_eq!(of(push_only), [("push", "pending", None)]);
    assert_eq!(
        of(both),
        [("email", "pending", None), ("push", "pending", None)]
    );
}

#[sqlx::test]
async fn rows_carry_trigger_actor_correlation_id_and_event_and_the_history_has_an_entry(
    pool: PgPool,
) {
    let recipient = person(&pool, "recipient").await;
    subscribe(&pool, recipient, "https://push.example/r").await;
    let event = emit(&pool, EVENT, &[recipient]).await;

    plan(&frame(&pool), &event).await;

    let row: (i64, String, Uuid, Uuid, Value) = sqlx::query_as(
        "SELECT event_id, kind, trigger_actor, correlation_id, params FROM notification",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        row,
        (
            event.id,
            EVENT.to_owned(),
            event.actor.uuid(),
            event.correlation_id,
            json!({ "title": "Probe" })
        )
    );
    let history: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM history WHERE action = 'notification.plan' AND correlation_id = $1",
    )
    .bind(event.correlation_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(history, 1);
}

#[sqlx::test]
async fn a_recipient_listed_twice_gets_one_set_of_rows(pool: PgPool) {
    let recipient = person(&pool, "recipient").await;
    subscribe(&pool, recipient, "https://push.example/r").await;
    let event = emit(&pool, EVENT, &[recipient, recipient]).await;

    let summary = plan(&frame(&pool), &event).await;

    assert_eq!(
        summary,
        json!({ "planned": 1, "skipped": 0, "existing": 0 })
    );
}

#[sqlx::test]
async fn an_unknown_event_or_one_without_planner_is_an_error_and_writes_nothing(pool: PgPool) {
    let recipient = person(&pool, "recipient").await;
    let without_planner = emit(&pool, "plan_test.unplanned", &[recipient]).await;
    let frame = frame(&pool);
    let rule = frame.rule_principal();
    let run = |id: i64| {
        frame.execute(
            &rule,
            "notification.plan",
            json!({ "event_id": id }),
            Uuid::new_v4(),
            Run::Apply,
        )
    };

    let missing = run(i64::MAX).await.unwrap_err();
    let unplanned = run(without_planner.id).await.unwrap_err();

    assert_eq!(missing.code, ErrorCode::NotFound);
    assert_eq!(unplanned.code, ErrorCode::ValidationError);
    assert!(rows(&pool).await.is_empty());
}

#[sqlx::test]
async fn only_the_rule_runs_it_and_http_cannot_reach_it(pool: PgPool) {
    let recipient = person(&pool, "recipient").await;
    subscribe(&pool, recipient, "https://push.example/r").await;
    let event = emit(&pool, EVENT, &[recipient]).await;
    let frame = frame(&pool);
    let person_principal = frame.test_actor(ActorKind::Person).await.unwrap();
    let operator: Principal = frame.test_operator().await.unwrap();
    for actor in [person_principal, operator] {
        let error = frame
            .execute(
                &actor,
                "notification.plan",
                json!({ "event_id": event.id }),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::NotFound);
    }

    let app = chronos_web::router(
        std::path::Path::new("/nonexistent-frontend"),
        frame,
        None,
        chronos_core::guest::GuestStore::new(pool.clone()),
        chronos_web::Instance::default(),
    );
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/operations/notification.plan")
        .header("content-type", "application/json")
        .body(Body::from(json!({ "event_id": event.id }).to_string()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let body: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "not_found");
    assert!(rows(&pool).await.is_empty());
}

#[test]
fn the_planner_is_listed_by_its_event() {
    assert!(planned_events().contains(&EVENT));
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let plan = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "notification.plan")
        .unwrap();
    insta::assert_json_snapshot!(plan);
}

async fn disable(pool: &PgPool, person: PersonId, event: &str, channel: &str) {
    sqlx::query(
        "INSERT INTO notification_preference (person, event, channel, enabled) \
         VALUES ($1, $2, $3, false)",
    )
    .bind(person.uuid())
    .bind(event)
    .bind(channel)
    .execute(pool)
    .await
    .unwrap();
}

type RowOf = (String, String, Option<String>);

async fn of(pool: &PgPool, id: PersonId) -> Vec<RowOf> {
    rows(pool)
        .await
        .into_iter()
        .filter(|row| row.0 == id.uuid())
        .map(|row| (row.1, row.2, row.3))
        .collect()
}

fn row_of(channel: &str, status: &str, reason: Option<&str>) -> RowOf {
    (
        channel.to_owned(),
        status.to_owned(),
        reason.map(str::to_owned),
    )
}

#[sqlx::test]
async fn a_disabled_channel_is_not_planned_but_leaves_a_channel_disabled_row(pool: PgPool) {
    let push_off = person(&pool, "push-off").await;
    let email_off = person(&pool, "email-off").await;
    let both_on = person(&pool, "both-on").await;
    for who in [push_off, email_off, both_on] {
        subscribe(&pool, who, &format!("https://push.example/{}", who.uuid())).await;
        set_email(&pool, who, true).await;
    }
    disable(&pool, push_off, EVENT, "push").await;
    disable(&pool, email_off, EVENT, "email").await;
    let event = emit(&pool, EVENT, &[push_off, email_off, both_on]).await;

    let summary = plan(&frame(&pool), &event).await;

    assert_eq!(
        summary,
        json!({ "planned": 4, "skipped": 2, "existing": 0 })
    );
    assert_eq!(
        of(&pool, push_off).await,
        [
            row_of("email", "pending", None),
            row_of("push", "skipped", Some("channel_disabled"))
        ]
    );
    assert_eq!(
        of(&pool, email_off).await,
        [
            row_of("email", "skipped", Some("channel_disabled")),
            row_of("push", "pending", None)
        ]
    );
    assert_eq!(
        of(&pool, both_on).await,
        [
            row_of("email", "pending", None),
            row_of("push", "pending", None)
        ]
    );
}

#[sqlx::test]
async fn with_both_channels_off_only_channel_disabled_rows_exist_and_repeating_adds_nothing(
    pool: PgPool,
) {
    let who = person(&pool, "both-off").await;
    subscribe(&pool, who, "https://push.example/both-off").await;
    set_email(&pool, who, true).await;
    disable(&pool, who, EVENT, "push").await;
    disable(&pool, who, EVENT, "email").await;
    let event = emit(&pool, EVENT, &[who]).await;
    let frame = frame(&pool);

    let first = plan(&frame, &event).await;
    let second = plan(&frame, &event).await;

    assert_eq!(first, json!({ "planned": 0, "skipped": 2, "existing": 0 }));
    assert_eq!(second, json!({ "planned": 0, "skipped": 0, "existing": 2 }));
    assert_eq!(
        of(&pool, who).await,
        [
            row_of("email", "skipped", Some("channel_disabled")),
            row_of("push", "skipped", Some("channel_disabled"))
        ]
    );
}

#[sqlx::test]
async fn settings_for_other_events_do_not_apply_and_no_target_stays_no_target(pool: PgPool) {
    let other_event = person(&pool, "other-event").await;
    let no_target = person(&pool, "no-target").await;
    subscribe(&pool, other_event, "https://push.example/other-event").await;
    disable(&pool, other_event, "other.event", "push").await;
    disable(&pool, no_target, EVENT, "push").await;
    disable(&pool, no_target, EVENT, "email").await;
    let event = emit(&pool, EVENT, &[other_event, no_target]).await;

    plan(&frame(&pool), &event).await;

    assert_eq!(
        of(&pool, other_event).await,
        [row_of("push", "pending", None)]
    );
    assert_eq!(
        of(&pool, no_target).await,
        [row_of("push", "skipped", Some("no_target"))]
    );
}

#[sqlx::test]
async fn a_switched_off_confirmation_mail_is_logged_without_its_link(pool: PgPool) {
    let who = person(&pool, "who").await;
    set_email(&pool, who, false).await;
    disable(&pool, who, "person.email_confirmation_requested", "email").await;
    let correlation_id = Uuid::new_v4();
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ('person.email_confirmation_requested', $1, $2, $3) RETURNING id",
    )
    .bind(json!({
        "id": who.uuid().to_string(),
        "confirmation": Uuid::new_v4().to_string(),
        "secret_token": "geheim"
    }))
    .bind(who.uuid())
    .bind(correlation_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let event = Emitted {
        id,
        correlation_id,
        actor: who,
    };

    let summary = plan(&frame(&pool), &event).await;

    assert_eq!(
        summary,
        json!({ "planned": 0, "skipped": 1, "existing": 0 })
    );
    assert_eq!(
        of(&pool, who).await,
        [row_of("email", "skipped", Some("channel_disabled"))]
    );
    let params: Value = sqlx::query_scalar("SELECT params::jsonb FROM notification")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(params.get("url").is_none(), "{params}");
}
