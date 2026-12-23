//! Operationen `person.set_email`, `person.clear_email` und `person.notification_targets`
//! (#328) über den Rahmen gegen echtes PostgreSQL.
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
    run: Run,
) -> Result<Value, Value> {
    frame
        .execute(caller, operation, params, Uuid::new_v4(), run)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn set_email(frame: &Frame, caller: &Principal, email: &str) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "person.set_email",
        json!({ "email": email }),
        Run::Apply,
    )
    .await
}

async fn setup(pool: &PgPool) -> (Frame, Principal) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    (frame, person)
}

async fn confirm(pool: &PgPool, person: &Principal) {
    sqlx::query("UPDATE person SET notify_email_confirmed_at = now() WHERE id = $1")
        .bind(person.id().uuid())
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test]
async fn setting_the_address_stores_it_unconfirmed(pool: PgPool) {
    let (frame, person) = setup(&pool).await;

    let result = set_email(&frame, &person, "  Anna@Example.org ")
        .await
        .unwrap();

    assert_eq!(
        result,
        json!({ "email": "Anna@Example.org", "email_confirmed": false, "push_count": 0 })
    );
    let stored: Option<String> =
        sqlx::query_scalar("SELECT notify_email FROM person WHERE id = $1")
            .bind(person.id().uuid())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored.as_deref(), Some("Anna@Example.org"));
}

#[sqlx::test]
async fn setting_the_address_resets_the_confirmation_even_for_the_same_address(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "a@example.org").await.unwrap();
    confirm(&pool, &person).await;
    let confirmed = call(
        &frame,
        &person,
        "person.notification_targets",
        json!({}),
        Run::Apply,
    )
    .await
    .unwrap();
    assert_eq!(confirmed["email_confirmed"], true);

    for email in ["b@example.org", "b@example.org"] {
        confirm(&pool, &person).await;
        let result = set_email(&frame, &person, email).await.unwrap();
        assert_eq!(result["email_confirmed"], false, "{email}");
    }
}

#[sqlx::test]
async fn invalid_addresses_are_refused_with_the_field_email(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    let too_long = format!("{}@x.org", "a".repeat(250));
    let longest = format!("{}@x.org", "a".repeat(254 - 6));
    let cases = [
        ("", "empty"),
        ("   ", "empty"),
        ("no-at-sign", "invalid"),
        ("a@@b.org", "invalid"),
        ("a@b@c.org", "invalid"),
        ("@example.org", "invalid"),
        ("anna@", "invalid"),
        ("a b@example.org", "invalid"),
        ("a@example.org\nBcc: x@y.org", "invalid"),
        ("a@exa\tmple.org", "invalid"),
        (too_long.as_str(), "too_long"),
    ];

    for (email, reason) in cases {
        let error = set_email(&frame, &person, email).await.unwrap_err();
        assert_eq!(
            error["code"],
            ErrorCode::ValidationError.as_str(),
            "{email}"
        );
        assert_eq!(error["params"]["field"], "email", "{email}");
        assert_eq!(error["params"]["reason"], reason, "{email}");
    }
    assert_eq!(
        set_email(&frame, &person, &too_long).await.unwrap_err()["params"]["max"],
        "254"
    );
    set_email(&frame, &person, &longest).await.unwrap();
}

#[sqlx::test]
async fn a_refused_address_changes_nothing(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "a@example.org").await.unwrap();
    confirm(&pool, &person).await;

    set_email(&frame, &person, "kaputt").await.unwrap_err();

    let targets = call(
        &frame,
        &person,
        "person.notification_targets",
        json!({}),
        Run::Apply,
    )
    .await
    .unwrap();
    assert_eq!(targets["email"], "a@example.org");
    assert_eq!(targets["email_confirmed"], true);
}

#[sqlx::test]
async fn history_and_event_never_contain_the_address(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    let address = "geheim.adresse@example.org";

    set_email(&frame, &person, address).await.unwrap();

    let history: Vec<(String, String, Uuid)> =
        sqlx::query_as("SELECT action, object_kind, object_id FROM history ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    let person_id = person.id().uuid();
    assert_eq!(
        history,
        [
            ("person.set_email", "person", person_id),
            ("person.request_email_confirmation", "person", person_id),
        ]
        .map(|(action, kind, id)| (action.to_owned(), kind.to_owned(), id))
    );
    let event: (String, Value) =
        sqlx::query_as("SELECT event, payload FROM outbox WHERE event = 'person.email_changed'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(event.0, "person.email_changed");
    assert_eq!(event.1, json!({ "id": person_id }));
    // Alles, was gespeichert wurde, nach der Adresse durchsuchen.
    let dump: String = sqlx::query_scalar(
        "SELECT coalesce(string_agg(h::text, ' '), '') || coalesce((SELECT string_agg(o::text, ' ') FROM outbox o), '') FROM history h",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!dump.contains("geheim"), "{dump}");
}

#[sqlx::test]
async fn clearing_removes_address_and_confirmation_and_is_idempotent(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    set_email(&frame, &person, "a@example.org").await.unwrap();
    confirm(&pool, &person).await;

    let cleared = call(&frame, &person, "person.clear_email", json!({}), Run::Apply)
        .await
        .unwrap();
    let again = call(&frame, &person, "person.clear_email", json!({}), Run::Apply)
        .await
        .unwrap();

    let expected = json!({ "email": null, "email_confirmed": false, "push_count": 0 });
    assert_eq!(cleared, expected);
    assert_eq!(again, expected);
    let actions: Vec<String> = sqlx::query_scalar("SELECT action FROM history ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(
        actions,
        [
            "person.set_email",
            "person.request_email_confirmation",
            "person.clear_email"
        ]
    );
}

#[sqlx::test]
async fn addresses_belong_to_the_caller_only(pool: PgPool) {
    let (frame, anna) = setup(&pool).await;
    let ben = frame.test_actor(ActorKind::Person).await.unwrap();
    set_email(&frame, &anna, "anna@example.org").await.unwrap();

    let seen_by_ben = call(
        &frame,
        &ben,
        "person.notification_targets",
        json!({}),
        Run::Apply,
    )
    .await
    .unwrap();
    call(&frame, &ben, "person.clear_email", json!({}), Run::Apply)
        .await
        .unwrap();

    assert_eq!(seen_by_ben["email"], Value::Null);
    let anna_targets = call(
        &frame,
        &anna,
        "person.notification_targets",
        json!({}),
        Run::Apply,
    )
    .await
    .unwrap();
    assert_eq!(anna_targets["email"], "anna@example.org");
}

#[sqlx::test]
async fn guests_and_the_rule_are_refused(pool: PgPool) {
    let (frame, _) = setup(&pool).await;
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let rule = frame.rule_principal();

    for caller in [&guest, &rule] {
        for (operation, params) in [
            ("person.set_email", json!({ "email": "a@example.org" })),
            ("person.clear_email", json!({})),
            ("person.notification_targets", json!({})),
        ] {
            let error = call(&frame, caller, operation, params, Run::Apply)
                .await
                .unwrap_err();
            assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{operation}");
        }
    }
}

#[sqlx::test]
async fn a_dry_run_changes_nothing(pool: PgPool) {
    let (frame, person) = setup(&pool).await;

    call(
        &frame,
        &person,
        "person.set_email",
        json!({ "email": "a@example.org" }),
        Run::DryRun,
    )
    .await
    .unwrap();

    let targets = call(
        &frame,
        &person,
        "person.notification_targets",
        json!({}),
        Run::Apply,
    )
    .await
    .unwrap();
    assert_eq!(targets["email"], Value::Null);
}
