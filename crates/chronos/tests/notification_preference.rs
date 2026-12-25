//! Operationen `notification_preference.list|set` (#394) und die Lesefunktionen für Planen und
//! Versand gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, OutboxEvent, Principal, Run};
use chronos_domain::notification_preferences::{disabled_channels, is_enabled};
use chronos_domain::notifications::{Channel, Planned, Planner};
use chronos_domain::register_planner;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use tower::ServiceExt;
use uuid::Uuid;

const EVENT: &str = "preference_test.happened";
const OTHER_EVENT: &str = "preference_test.other";

struct TestPlanner;

impl Planner for TestPlanner {
    const EVENT: &'static str = EVENT;

    async fn plan(
        _: &mut PgConnection,
        _: &OutboxEvent,
    ) -> Result<Vec<Planned>, chronos_core::Error> {
        Ok(Vec::new())
    }
}
register_planner!(TestPlanner);

struct OtherPlanner;

impl Planner for OtherPlanner {
    const EVENT: &'static str = OTHER_EVENT;

    async fn plan(
        _: &mut PgConnection,
        _: &OutboxEvent,
    ) -> Result<Vec<Planned>, chronos_core::Error> {
        Ok(Vec::new())
    }
}
register_planner!(OtherPlanner);

async fn call(
    frame: &Frame,
    caller: &Principal,
    operation: &str,
    params: Value,
    run: Run,
) -> Result<Value, Value> {
    frame
        .execute(caller, operation, params, Uuid::new_v4(), run)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn set(
    frame: &Frame,
    caller: &Principal,
    event: &str,
    channel: &str,
    enabled: bool,
) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "notification_preference.set",
        json!({ "event": event, "channel": channel, "enabled": enabled }),
        Run::Apply,
    )
    .await
}

async fn list(frame: &Frame, caller: &Principal) -> Value {
    call(
        frame,
        caller,
        "notification_preference.list",
        json!({}),
        Run::Apply,
    )
    .await
    .unwrap()
}

async fn persons(pool: &PgPool) -> (Frame, Principal, Principal) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let anna = frame.test_actor(ActorKind::Person).await.unwrap();
    let ben = frame.test_actor(ActorKind::Person).await.unwrap();
    (frame, anna, ben)
}

async fn stored(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM notification_preference")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn history_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM history WHERE action = 'notification_preference.set'")
        .fetch_one(pool)
        .await
        .unwrap()
}

fn entry<'a>(listed: &'a Value, event: &str) -> &'a Value {
    listed["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["event"] == event)
        .unwrap_or_else(|| panic!("{event} is missing in {listed}"))
}

#[sqlx::test]
async fn without_a_choice_every_event_is_on_for_both_channels(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    let listed = list(&frame, &anna).await;

    let events: Vec<_> = listed["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["event"].as_str().unwrap().to_owned())
        .collect();
    let mut sorted = events.clone();
    sorted.sort();
    assert_eq!(events, sorted);
    for event in [
        "appointment.created",
        "appointment.updated",
        "appointment.cancelled",
        EVENT,
        OTHER_EVENT,
    ] {
        assert_eq!(
            entry(&listed, event),
            &json!({ "event": event, "push": true, "email": true })
        );
    }
    assert_eq!(stored(&pool).await, 0);
}

#[sqlx::test]
async fn turning_a_channel_off_and_on_again_keeps_only_deviations(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    let off = set(&frame, &anna, EVENT, "email", false).await.unwrap();
    assert_eq!(
        off,
        json!({ "event": EVENT, "channel": "email", "enabled": false })
    );
    let listed = list(&frame, &anna).await;
    assert_eq!(
        entry(&listed, EVENT),
        &json!({ "event": EVENT, "push": true, "email": false })
    );
    assert_eq!(entry(&listed, OTHER_EVENT)["email"], true);
    assert_eq!(stored(&pool).await, 1);

    let on = set(&frame, &anna, EVENT, "email", true).await.unwrap();
    assert_eq!(
        on,
        json!({ "event": EVENT, "channel": "email", "enabled": true })
    );
    assert_eq!(entry(&list(&frame, &anna).await, EVENT)["email"], true);
    assert_eq!(stored(&pool).await, 0);
}

#[sqlx::test]
async fn a_choice_of_one_person_does_not_touch_another(pool: PgPool) {
    let (frame, anna, ben) = persons(&pool).await;

    set(&frame, &anna, EVENT, "push", false).await.unwrap();
    set(&frame, &ben, EVENT, "push", true).await.unwrap();

    assert_eq!(entry(&list(&frame, &anna).await, EVENT)["push"], false);
    assert_eq!(entry(&list(&frame, &ben).await, EVENT)["push"], true);
    assert_eq!(stored(&pool).await, 1);
}

#[sqlx::test]
async fn an_unknown_event_is_a_validation_error_on_the_event(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    for event in ["appointment.unknown", ""] {
        let error = set(&frame, &anna, event, "push", false).await.unwrap_err();
        assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
        assert_eq!(error["params"]["field"], "event");
        assert_eq!(error["params"]["reason"], "unknown");
    }
    assert_eq!(stored(&pool).await, 0);
}

#[sqlx::test]
async fn an_unknown_channel_is_a_validation_error_on_the_channel(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    for channel in ["sms", "", "PUSH"] {
        let error = set(&frame, &anna, EVENT, channel, false).await.unwrap_err();
        assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
        assert_eq!(error["params"]["field"], "channel");
        assert_eq!(error["params"]["reason"], "unknown");
    }
    assert_eq!(stored(&pool).await, 0);
}

#[sqlx::test]
async fn history_has_one_entry_per_change_and_none_for_a_repeat(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    set(&frame, &anna, EVENT, "push", true).await.unwrap();
    assert_eq!(history_count(&pool).await, 0, "already on");
    set(&frame, &anna, EVENT, "push", false).await.unwrap();
    set(&frame, &anna, EVENT, "push", false).await.unwrap();
    assert_eq!(history_count(&pool).await, 1);
    set(&frame, &anna, EVENT, "push", true).await.unwrap();
    set(&frame, &anna, EVENT, "push", true).await.unwrap();
    assert_eq!(history_count(&pool).await, 2);

    let kinds: (String, Uuid) = sqlx::query_as(
        "SELECT object_kind, object_id FROM history WHERE action = 'notification_preference.set' LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(kinds, ("person".to_owned(), anna.id().uuid()));
    let events: i64 = sqlx::query_scalar("SELECT count(*) FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(events, 0);
}

#[sqlx::test]
async fn a_dry_run_stores_nothing(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    call(
        &frame,
        &anna,
        "notification_preference.set",
        json!({ "event": EVENT, "channel": "push", "enabled": false }),
        Run::DryRun,
    )
    .await
    .unwrap();

    assert_eq!(stored(&pool).await, 0);
    assert_eq!(history_count(&pool).await, 0);
}

#[sqlx::test]
async fn parallel_calls_count_as_one_change(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..8 {
        let (frame, anna) = (frame.clone(), anna);
        tasks.spawn(async move { set(&frame, &anna, EVENT, "email", false).await });
    }
    while let Some(result) = tasks.join_next().await {
        result.unwrap().unwrap();
    }

    assert_eq!(stored(&pool).await, 1);
    assert_eq!(history_count(&pool).await, 1);
}

#[sqlx::test]
async fn guests_and_the_rule_are_refused(pool: PgPool) {
    let (frame, _, _) = persons(&pool).await;
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let rule = frame.rule_principal();

    for caller in [&guest, &rule] {
        for (operation, params) in [
            (
                "notification_preference.set",
                json!({ "event": EVENT, "channel": "push", "enabled": false }),
            ),
            ("notification_preference.list", json!({})),
        ] {
            let error = call(&frame, caller, operation, params, Run::Apply)
                .await
                .unwrap_err();
            assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{operation}");
        }
    }
    assert_eq!(stored(&pool).await, 0);
}

#[sqlx::test]
async fn the_read_functions_follow_the_stored_choices(pool: PgPool) {
    let (frame, anna, ben) = persons(&pool).await;
    set(&frame, &anna, EVENT, "email", false).await.unwrap();
    set(&frame, &anna, OTHER_EVENT, "push", false)
        .await
        .unwrap();
    let mut connection = pool.acquire().await.unwrap();

    assert!(
        !is_enabled(&mut connection, anna.id(), EVENT, Channel::Email)
            .await
            .unwrap()
    );
    assert!(
        is_enabled(&mut connection, anna.id(), EVENT, Channel::Push)
            .await
            .unwrap()
    );
    assert!(
        is_enabled(&mut connection, ben.id(), EVENT, Channel::Email)
            .await
            .unwrap()
    );
    assert!(
        is_enabled(&mut connection, anna.id(), "never.stored", Channel::Push)
            .await
            .unwrap()
    );
    assert_eq!(
        disabled_channels(&mut connection, anna.id(), EVENT)
            .await
            .unwrap(),
        [Channel::Email]
    );
    assert_eq!(
        disabled_channels(&mut connection, anna.id(), OTHER_EVENT)
            .await
            .unwrap(),
        [Channel::Push]
    );
    assert!(
        disabled_channels(&mut connection, ben.id(), EVENT)
            .await
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test]
async fn both_operations_are_reachable_over_http(pool: PgPool) {
    let app = chronos_web::router(
        std::path::Path::new("/nonexistent-frontend"),
        Frame::new(pool.clone(), Environment::Test),
        None,
        chronos_core::guest::GuestStore::new(pool.clone()),
        chronos_web::Instance::default(),
    );
    let post = |operation: &'static str, body: Value| {
        let app = app.clone();
        async move {
            let response = app
                .oneshot(
                    Request::builder()
                        .method(Method::POST)
                        .uri(format!("/api/v1/operations/{operation}"))
                        .header("content-type", "application/json")
                        .body(Body::from(body.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            let status = response.status();
            let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            (status, serde_json::from_slice::<Value>(&bytes).unwrap())
        }
    };

    let (status, body) = post(
        "notification_preference.set",
        json!({ "event": EVENT, "channel": "push", "enabled": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, listed) = post("notification_preference.list", json!({})).await;

    assert_eq!(status, StatusCode::OK, "{listed}");
    assert_eq!(entry(&listed, EVENT)["push"], false);
}

const CONFIRMATION: &str = "person.email_confirmation_requested";

#[sqlx::test]
async fn the_confirmation_mail_is_not_listed(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    let listed = list(&frame, &anna).await;

    assert!(
        listed["events"]
            .as_array()
            .unwrap()
            .iter()
            .all(|entry| entry["event"] != CONFIRMATION),
        "{listed}"
    );
}

#[sqlx::test]
async fn the_confirmation_mail_cannot_be_switched_off_or_on(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    for enabled in [false, true] {
        for channel in ["email", "push"] {
            let error = set(&frame, &anna, CONFIRMATION, channel, enabled)
                .await
                .unwrap_err();
            assert_eq!(error["code"], "validation_error");
            assert_eq!(error["params"]["field"], "event");
            assert_eq!(error["params"]["reason"], "unknown");
        }
    }
    assert_eq!(stored(&pool).await, 0);
    assert_eq!(history_count(&pool).await, 0);
}
