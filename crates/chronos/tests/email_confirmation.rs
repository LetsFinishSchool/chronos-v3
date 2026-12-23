//! Operationen `person.request_email_confirmation` und `person.confirm_email` (#329) über den
//! Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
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

async fn set_email(frame: &Frame, caller: &Principal, email: &str) {
    call(frame, caller, "person.set_email", json!({ "email": email }))
        .await
        .unwrap();
}

async fn request(frame: &Frame, caller: &Principal) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "person.request_email_confirmation",
        json!({}),
    )
    .await
}

async fn confirm(frame: &Frame, caller: &Principal, token: &str) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "person.confirm_email",
        json!({ "token": token }),
    )
    .await
}

async fn setup(pool: &PgPool) -> (Frame, Principal) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    (frame, person)
}

/// Das Token der jüngsten Anfrage der Person, so wie es der Planer aus der Outbox liest.
async fn latest_token(pool: &PgPool, person: &Principal) -> String {
    sqlx::query_scalar(
        "SELECT payload ->> 'secret_token' FROM outbox \
         WHERE event = 'person.email_confirmation_requested' AND actor = $1 ORDER BY id DESC LIMIT 1",
    )
    .bind(person.id().uuid())
    .fetch_one(pool)
    .await
    .unwrap()
}

fn reason(error: &Value) -> (&str, &str) {
    (
        error["code"].as_str().unwrap(),
        error["params"]["reason"].as_str().unwrap_or_default(),
    )
}

#[sqlx::test]
async fn setting_the_address_requests_a_confirmation_and_the_token_confirms_it(pool: PgPool) {
    let (frame, person) = setup(&pool).await;

    set_email(&frame, &person, "anna@example.org").await;
    let token = latest_token(&pool, &person).await;
    let confirmed = confirm(&frame, &person, &token).await.unwrap();

    assert_eq!(
        confirmed,
        json!({ "email": "anna@example.org", "email_confirmed": true, "push_count": 0 })
    );
    let used: bool = sqlx::query_scalar("SELECT used_at IS NOT NULL FROM email_confirmation")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(used);
}

#[sqlx::test]
async fn the_token_is_32_random_bytes_in_base64url_and_valid_for_24_hours(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "anna@example.org").await;
    let token = latest_token(&pool, &person).await;

    assert_eq!(token.len(), 43);
    assert!(
        token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    );
    let hours: f64 = sqlx::query_scalar(
        "SELECT extract(epoch FROM expires_at - created_at)::float8 / 3600 FROM email_confirmation",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(hours, 24.0);
}

#[sqlx::test]
async fn requesting_again_sends_a_new_link_and_both_work_until_used(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "anna@example.org").await;
    let first = latest_token(&pool, &person).await;

    request(&frame, &person).await.unwrap();
    let second = latest_token(&pool, &person).await;

    assert_ne!(first, second);
    confirm(&frame, &person, &first).await.unwrap();
    let error = confirm(&frame, &person, &second).await;
    assert!(error.is_ok(), "ein zweiter gültiger Link bleibt gültig");
}

#[sqlx::test]
async fn requesting_needs_an_unconfirmed_address(pool: PgPool) {
    let (frame, person) = setup(&pool).await;

    let without = request(&frame, &person).await.unwrap_err();
    set_email(&frame, &person, "anna@example.org").await;
    let token = latest_token(&pool, &person).await;
    confirm(&frame, &person, &token).await.unwrap();
    let confirmed = request(&frame, &person).await.unwrap_err();

    assert_eq!(
        reason(&without),
        (ErrorCode::ValidationError.as_str(), "missing")
    );
    assert_eq!(
        reason(&confirmed),
        (ErrorCode::ValidationError.as_str(), "already_confirmed")
    );
}

#[sqlx::test]
async fn an_expired_token_is_refused_with_the_reason_expired(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "anna@example.org").await;
    let token = latest_token(&pool, &person).await;
    sqlx::query("UPDATE email_confirmation SET expires_at = now() - interval '1 second'")
        .execute(&pool)
        .await
        .unwrap();

    let error = confirm(&frame, &person, &token).await.unwrap_err();

    assert_eq!(
        reason(&error),
        (ErrorCode::ValidationError.as_str(), "expired")
    );
    assert_eq!(error["params"]["field"], "token");
}

#[sqlx::test]
async fn a_used_token_is_refused_with_the_reason_used(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "anna@example.org").await;
    let token = latest_token(&pool, &person).await;
    confirm(&frame, &person, &token).await.unwrap();

    let error = confirm(&frame, &person, &token).await.unwrap_err();

    assert_eq!(
        reason(&error),
        (ErrorCode::ValidationError.as_str(), "used")
    );
}

#[sqlx::test]
async fn an_unknown_or_foreign_token_is_not_found_and_changes_nothing(pool: PgPool) {
    let (frame, anna) = setup(&pool).await;
    let ben = frame.test_actor(ActorKind::Person).await.unwrap();
    set_email(&frame, &anna, "anna@example.org").await;
    set_email(&frame, &ben, "ben@example.org").await;
    let annas = latest_token(&pool, &anna).await;

    let foreign = confirm(&frame, &ben, &annas).await.unwrap_err();
    let unknown = confirm(&frame, &ben, "gibt-es-nicht").await.unwrap_err();

    assert_eq!(foreign["code"], ErrorCode::NotFound.as_str());
    assert_eq!(unknown["code"], ErrorCode::NotFound.as_str());
    // Der Versuch verbraucht das Token nicht: Anna kann es noch benutzen.
    confirm(&frame, &anna, &annas).await.unwrap();
    let confirmed: Vec<bool> = sqlx::query_scalar(
        "SELECT notify_email_confirmed_at IS NOT NULL FROM person WHERE id = $1",
    )
    .bind(ben.id().uuid())
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(confirmed, [false]);
}

#[sqlx::test]
async fn a_changed_address_makes_the_earlier_token_invalid(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "alt@example.org").await;
    let old = latest_token(&pool, &person).await;
    set_email(&frame, &person, "neu@example.org").await;

    let error = confirm(&frame, &person, &old).await.unwrap_err();
    let new = latest_token(&pool, &person).await;
    let confirmed = confirm(&frame, &person, &new).await.unwrap();

    assert_eq!(
        reason(&error),
        (ErrorCode::ValidationError.as_str(), "address_changed")
    );
    assert_eq!(confirmed["email"], "neu@example.org");
    assert_eq!(confirmed["email_confirmed"], true);
}

#[sqlx::test]
async fn a_cleared_address_makes_the_token_invalid(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "alt@example.org").await;
    let token = latest_token(&pool, &person).await;
    call(&frame, &person, "person.clear_email", json!({}))
        .await
        .unwrap();

    let error = confirm(&frame, &person, &token).await.unwrap_err();

    assert_eq!(
        reason(&error),
        (ErrorCode::ValidationError.as_str(), "address_changed")
    );
}

#[sqlx::test]
async fn at_most_five_open_confirmations_per_person_and_hour(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    set_email(&frame, &person, "anna@example.org").await;
    for _ in 1..5 {
        request(&frame, &person).await.unwrap();
    }

    let error = request(&frame, &person).await.unwrap_err();
    // Auch das Setzen einer Adresse zählt und schlägt dann fehl, ohne die Adresse zu ändern.
    let set = call(
        &frame,
        &person,
        "person.set_email",
        json!({ "email": "neu@example.org" }),
    )
    .await
    .unwrap_err();

    assert_eq!(
        reason(&error),
        (ErrorCode::ValidationError.as_str(), "rate_limited")
    );
    assert_eq!(error["params"]["max"], "5");
    assert_eq!(reason(&set).1, "rate_limited");
    let stored: String = sqlx::query_scalar("SELECT notify_email FROM person WHERE id = $1")
        .bind(person.id().uuid())
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored, "anna@example.org");
    // Die Grenze gilt je Person.
    set_email(&frame, &other, "ben@example.org").await;
}

#[sqlx::test]
async fn confirmations_older_than_an_hour_or_used_do_not_count(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "anna@example.org").await;
    for _ in 1..5 {
        request(&frame, &person).await.unwrap();
    }
    sqlx::query("UPDATE email_confirmation SET created_at = now() - interval '61 minutes'")
        .execute(&pool)
        .await
        .unwrap();

    request(&frame, &person).await.unwrap();
}

#[sqlx::test]
async fn the_plain_token_is_neither_in_the_table_nor_in_the_history(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "anna@example.org").await;
    request(&frame, &person).await.unwrap();
    let tokens: Vec<String> = sqlx::query_scalar(
        "SELECT payload ->> 'secret_token' FROM outbox WHERE event = 'person.email_confirmation_requested'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(tokens.len(), 2);
    confirm(&frame, &person, &tokens[0]).await.unwrap();

    let stored: String = sqlx::query_scalar(
        "SELECT coalesce((SELECT string_agg(c::text, ' ') FROM email_confirmation c), '') \
         || coalesce((SELECT string_agg(h::text, ' ') FROM history h), '')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    for token in tokens {
        assert!(!stored.contains(&token), "{stored}");
    }
}

#[sqlx::test]
async fn guests_and_the_rule_are_refused(pool: PgPool) {
    let (frame, _) = setup(&pool).await;
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let rule = frame.rule_principal();

    for caller in [&guest, &rule] {
        for (operation, params) in [
            ("person.request_email_confirmation", json!({})),
            ("person.confirm_email", json!({ "token": "x" })),
        ] {
            let error = call(&frame, caller, operation, params).await.unwrap_err();
            assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{operation}");
        }
    }
}
