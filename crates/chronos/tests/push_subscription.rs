//! Operationen `push_subscription.*` (#328) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

async fn call(
    frame: &Frame,
    caller: &Principal,
    operation: &str,
    params: Value,
) -> Result<Value, Value> {
    frame
        .execute(caller, operation, params, Uuid::new_v4(), Run::Apply)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

fn subscription(endpoint: &str) -> Value {
    json!({ "endpoint": endpoint, "p256dh": "SECRET-P256DH", "auth": "SECRET-AUTH", "user_agent": "Firefox" })
}

async fn add(frame: &Frame, caller: &Principal, endpoint: &str) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "push_subscription.add",
        subscription(endpoint),
    )
    .await
}

async fn persons(pool: &PgPool) -> (Frame, Principal, Principal) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let anna = frame.test_actor(ActorKind::Person).await.unwrap();
    let ben = frame.test_actor(ActorKind::Person).await.unwrap();
    (frame, anna, ben)
}

async fn count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM push_subscription")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn adding_lists_the_subscription_without_endpoint_or_keys(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    let added = add(&frame, &anna, "https://push.example/a").await.unwrap();
    let listed = call(&frame, &anna, "push_subscription.list", json!({}))
        .await
        .unwrap();

    let entry = &listed["subscriptions"][0];
    assert_eq!(entry["id"], added["id"]);
    assert_eq!(entry["user_agent"], "Firefox");
    assert!(entry["created_at"].as_str().unwrap().ends_with('Z'));
    let text = listed.to_string();
    for secret in ["SECRET", "push.example"] {
        assert!(!text.contains(secret), "{text}");
    }
    let targets = call(&frame, &anna, "person.notification_targets", json!({}))
        .await
        .unwrap();
    assert_eq!(targets["push_count"], 1);
}

#[sqlx::test]
async fn the_same_endpoint_of_the_same_person_updates_the_subscription(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;
    let first = add(&frame, &anna, "https://push.example/a").await.unwrap();

    let second = call(
        &frame,
        &anna,
        "push_subscription.add",
        json!({ "endpoint": "https://push.example/a", "p256dh": "NEW", "auth": "NEW2", "user_agent": "Chrome" }),
    )
    .await
    .unwrap();

    assert_eq!(first, second);
    assert_eq!(count(&pool).await, 1);
    let row: (String, String, String) =
        sqlx::query_as("SELECT p256dh, auth, user_agent FROM push_subscription")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(row, ("NEW".into(), "NEW2".into(), "Chrome".into()));
}

#[sqlx::test]
async fn an_endpoint_of_another_person_is_a_validation_error_and_stays_untouched(pool: PgPool) {
    let (frame, anna, ben) = persons(&pool).await;
    add(&frame, &anna, "https://push.example/a").await.unwrap();

    let error = call(
        &frame,
        &ben,
        "push_subscription.add",
        json!({ "endpoint": "https://push.example/a", "p256dh": "BEN", "auth": "BEN" }),
    )
    .await
    .unwrap_err();

    assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
    assert_eq!(error["params"]["field"], "endpoint");
    let owner_keys: (Uuid, String) = sqlx::query_as("SELECT person, p256dh FROM push_subscription")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(owner_keys, (anna.id().uuid(), "SECRET-P256DH".to_owned()));
}

#[sqlx::test]
async fn invalid_input_is_refused(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;
    let cases = [
        json!({ "endpoint": "http://push.example/a", "p256dh": "k", "auth": "a" }),
        json!({ "endpoint": "https://", "p256dh": "k", "auth": "a" }),
        json!({ "endpoint": "", "p256dh": "k", "auth": "a" }),
        json!({ "endpoint": "https://push.example/a", "p256dh": " ", "auth": "a" }),
        json!({ "endpoint": "https://push.example/a", "p256dh": "k", "auth": "" }),
    ];

    for params in cases {
        let error = call(&frame, &anna, "push_subscription.add", params.clone())
            .await
            .unwrap_err();
        assert_eq!(
            error["code"],
            ErrorCode::ValidationError.as_str(),
            "{params}"
        );
    }
    assert_eq!(count(&pool).await, 0);
}

#[sqlx::test]
async fn at_most_ten_subscriptions_per_person(pool: PgPool) {
    let (frame, anna, ben) = persons(&pool).await;
    for n in 0..10 {
        add(&frame, &anna, &format!("https://push.example/{n}"))
            .await
            .unwrap();
    }

    let error = add(&frame, &anna, "https://push.example/10")
        .await
        .unwrap_err();
    // Ein bekannter Endpunkt zählt nicht doppelt, und andere Personen sind frei.
    add(&frame, &anna, "https://push.example/3").await.unwrap();
    add(&frame, &ben, "https://push.example/ben").await.unwrap();

    assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
    assert_eq!(error["params"]["reason"], "limit_reached");
    assert_eq!(error["params"]["max"], "10");
    assert_eq!(count(&pool).await, 11);
}

#[sqlx::test]
async fn a_subscription_of_another_person_can_neither_be_read_nor_removed(pool: PgPool) {
    let (frame, anna, ben) = persons(&pool).await;
    let id = add(&frame, &anna, "https://push.example/a").await.unwrap()["id"].clone();

    let listed = call(&frame, &ben, "push_subscription.list", json!({}))
        .await
        .unwrap();
    let removed = call(
        &frame,
        &ben,
        "push_subscription.remove",
        json!({ "id": id }),
    )
    .await
    .unwrap_err();
    let unknown = call(
        &frame,
        &ben,
        "push_subscription.remove",
        json!({ "id": Uuid::new_v4() }),
    )
    .await
    .unwrap_err();

    assert_eq!(listed["subscriptions"], json!([]));
    assert_eq!(removed["code"], ErrorCode::NotFound.as_str());
    assert_eq!(removed, unknown);
    assert_eq!(count(&pool).await, 1);
}

#[sqlx::test]
async fn removing_the_own_subscription_works_once(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;
    let id = add(&frame, &anna, "https://push.example/a").await.unwrap()["id"].clone();

    let removed = call(
        &frame,
        &anna,
        "push_subscription.remove",
        json!({ "id": id }),
    )
    .await
    .unwrap();
    let again = call(
        &frame,
        &anna,
        "push_subscription.remove",
        json!({ "id": id }),
    )
    .await
    .unwrap_err();

    assert_eq!(removed, json!({ "id": id }));
    assert_eq!(again["code"], ErrorCode::NotFound.as_str());
    assert_eq!(count(&pool).await, 0);
}

#[sqlx::test]
async fn remove_expired_is_for_the_rule_only(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;
    let id = add(&frame, &anna, "https://push.example/a").await.unwrap()["id"].clone();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();

    for caller in [&anna, &guest] {
        let error = call(
            &frame,
            caller,
            "push_subscription.remove_expired",
            json!({ "id": id }),
        )
        .await
        .unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    }
    assert_eq!(count(&pool).await, 1);

    let rule = frame.rule_principal();
    call(
        &frame,
        &rule,
        "push_subscription.remove_expired",
        json!({ "id": id }),
    )
    .await
    .unwrap();
    call(
        &frame,
        &rule,
        "push_subscription.remove_expired",
        json!({ "id": id }),
    )
    .await
    .unwrap();
    assert_eq!(count(&pool).await, 0);
}

#[sqlx::test]
async fn remove_expired_cannot_be_run_over_http(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;
    let id = add(&frame, &anna, "https://push.example/a").await.unwrap()["id"].clone();
    let app = chronos_web::router(
        std::path::Path::new("/nonexistent-frontend"),
        Frame::new(pool.clone(), Environment::Test),
        None,
        chronos_core::guest::GuestStore::new(pool.clone()),
        chronos_web::Instance::default(),
    );

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/v1/operations/push_subscription.remove_expired")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "id": id }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let _ = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(count(&pool).await, 1);
}

#[sqlx::test]
async fn history_contains_no_key_material_or_endpoint(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;
    let id = add(&frame, &anna, "https://push.example/a").await.unwrap()["id"].clone();
    call(
        &frame,
        &anna,
        "push_subscription.remove",
        json!({ "id": id }),
    )
    .await
    .unwrap();

    let actions: Vec<String> = sqlx::query_scalar("SELECT action FROM history ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    let dump: String = sqlx::query_scalar(
        "SELECT coalesce(string_agg(h::text, ' '), '') || coalesce((SELECT string_agg(o::text, ' ') FROM outbox o), '') FROM history h",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(
        actions,
        ["push_subscription.add", "push_subscription.remove"]
    );
    for secret in ["SECRET", "push.example"] {
        assert!(!dump.contains(secret), "{dump}");
    }
}

#[sqlx::test]
async fn two_simultaneous_adds_of_the_same_endpoint_leave_one_subscription(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    let (a, b) = tokio::join!(
        add(&frame, &anna, "https://push.example/a"),
        add(&frame, &anna, "https://push.example/a")
    );

    assert_eq!(a.unwrap(), b.unwrap());
    assert_eq!(count(&pool).await, 1);
}

#[sqlx::test]
async fn simultaneous_adds_never_exceed_the_limit(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;

    let mut tasks = tokio::task::JoinSet::new();
    for n in 0..14 {
        let (frame, anna) = (frame.clone(), anna);
        tasks.spawn(async move { add(&frame, &anna, &format!("https://push.example/{n}")).await });
    }
    let mut accepted = 0;
    while let Some(result) = tasks.join_next().await {
        accepted += usize::from(result.unwrap().is_ok());
    }

    assert_eq!(accepted, 10);
    assert_eq!(count(&pool).await, 10);
}

async fn find(frame: &Frame, caller: &Principal, endpoint: &str) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "push_subscription.find",
        json!({ "endpoint": endpoint }),
    )
    .await
}

#[sqlx::test]
async fn find_returns_the_id_of_the_own_subscription(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;
    let added = add(&frame, &anna, "https://push.example/a").await.unwrap();

    let found = find(&frame, &anna, "https://push.example/a").await.unwrap();

    assert_eq!(found, json!({ "id": added["id"] }));
}

#[sqlx::test]
async fn find_answers_unknown_and_foreign_endpoints_alike(pool: PgPool) {
    let (frame, anna, ben) = persons(&pool).await;
    add(&frame, &anna, "https://push.example/a").await.unwrap();

    let foreign = find(&frame, &ben, "https://push.example/a").await.unwrap();
    let unknown = find(&frame, &ben, "https://push.example/none")
        .await
        .unwrap();

    assert_eq!(foreign, json!({ "id": null }));
    assert_eq!(foreign, unknown);
}

#[sqlx::test]
async fn find_refuses_an_invalid_endpoint(pool: PgPool) {
    let (frame, anna, _) = persons(&pool).await;
    let too_long = format!("https://push.example/{}", "a".repeat(2048));

    for endpoint in ["http://push.example/a", "https://", "", too_long.as_str()] {
        let error = find(&frame, &anna, endpoint).await.unwrap_err();
        assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
        assert_eq!(error["params"]["field"], "endpoint");
    }
}

#[sqlx::test]
async fn find_leaves_no_trace_of_the_endpoint(pool: PgPool) {
    let (frame, anna, ben) = persons(&pool).await;
    add(&frame, &anna, "https://push.example/a").await.unwrap();
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM history")
        .fetch_one(&pool)
        .await
        .unwrap();

    find(&frame, &anna, "https://push.example/a").await.unwrap();
    find(&frame, &ben, "https://push.example/a").await.unwrap();

    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM history")
        .fetch_one(&pool)
        .await
        .unwrap();
    let dump: String = sqlx::query_scalar(
        "SELECT coalesce(string_agg(h::text, ' '), '') || coalesce((SELECT string_agg(o::text, ' ') FROM outbox o), '') FROM history h",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(before, after);
    assert!(!dump.contains("push.example"), "{dump}");
}
