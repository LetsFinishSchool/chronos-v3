//! Operationen `person.get_profile` und `person.update_profile` (#308) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
// Bindet `chronos-domain` ein, damit die Operationen im Verzeichnis der Operationen stehen.
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

async fn get(frame: &Frame, caller: &Principal) -> Result<Value, Value> {
    call(frame, caller, "person.get_profile", json!({}), Run::Apply).await
}

async fn update(
    frame: &Frame,
    caller: &Principal,
    name: &str,
    language: Value,
    run: Run,
) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "person.update_profile",
        json!({ "display_name": name, "language": language }),
        run,
    )
    .await
}

async fn call(
    frame: &Frame,
    caller: &Principal,
    name: &str,
    params: Value,
    run: Run,
) -> Result<Value, Value> {
    frame
        .execute(caller, name, params, Uuid::new_v4(), run)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn row(pool: &PgPool, person: &Principal) -> (Option<String>, Option<String>) {
    sqlx::query_as("SELECT display_name, language FROM person WHERE id = $1")
        .bind(person.id().uuid())
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "history" => "SELECT count(*) FROM history",
        _ => "SELECT count(*) FROM outbox",
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

fn frame(pool: &PgPool) -> Frame {
    Frame::new(pool.clone(), Environment::Test)
}

#[sqlx::test]
async fn get_returns_null_where_nothing_is_set_and_then_the_values(pool: PgPool) {
    let frame = frame(&pool);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();

    assert_eq!(
        get(&frame, &person).await.unwrap(),
        json!({ "display_name": null, "language": null })
    );

    sqlx::query("UPDATE person SET display_name = 'Ada', language = 'en-GB' WHERE id = $1")
        .bind(person.id().uuid())
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        get(&frame, &person).await.unwrap(),
        json!({ "display_name": "Ada", "language": "en-GB" })
    );
}

#[sqlx::test]
async fn guest_is_refused_by_the_frame(pool: PgPool) {
    let frame = frame(&pool);
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();

    for error in [
        get(&frame, &guest).await.unwrap_err(),
        update(&frame, &guest, "Ada", Value::Null, Run::Apply)
            .await
            .unwrap_err(),
    ] {
        assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    }
    assert_eq!(row(&pool, &guest).await, (None, None));
    assert_eq!(count(&pool, "history").await, 0);
}

#[sqlx::test]
async fn update_sets_both_fields_with_history_and_event(pool: PgPool) {
    let frame = frame(&pool);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &person,
            "person.update_profile",
            json!({ "display_name": "  Ada Lovelace ", "language": "en-GB" }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    let expected = json!({ "display_name": "Ada Lovelace", "language": "en-GB" });
    assert_eq!(outcome.result, expected);
    assert_eq!(get(&frame, &person).await.unwrap(), expected);
    assert_eq!(
        row(&pool, &person).await,
        (Some("Ada Lovelace".into()), Some("en-GB".into()))
    );

    let history: (Uuid, String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id, correlation_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            person.id().uuid(),
            "person.update_profile".into(),
            "person".into(),
            person.id().uuid(),
            correlation_id
        )
    );
    // Weder Name noch Sprache im Ereignis (QA-007).
    let event: (String, Value, Uuid, Uuid) =
        sqlx::query_as("SELECT event, payload, actor, correlation_id FROM outbox")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        event,
        (
            "person.profile_updated".into(),
            json!({ "id": person.id().uuid() }),
            person.id().uuid(),
            correlation_id
        )
    );
}

#[sqlx::test]
async fn language_can_be_cleared_again(pool: PgPool) {
    let frame = frame(&pool);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    update(&frame, &person, "Ada", json!("de"), Run::Apply)
        .await
        .unwrap();

    let result = update(&frame, &person, "Ada", Value::Null, Run::Apply)
        .await
        .unwrap();

    assert_eq!(result, json!({ "display_name": "Ada", "language": null }));
    assert_eq!(count(&pool, "history").await, 2);
}

#[sqlx::test]
async fn unchanged_values_write_neither_history_nor_event(pool: PgPool) {
    let frame = frame(&pool);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    update(&frame, &person, "Ada", json!("de"), Run::Apply)
        .await
        .unwrap();

    // Auch der Name mit Leerraum drumherum ist derselbe Wert.
    let result = update(&frame, &person, " Ada ", json!("de"), Run::Apply)
        .await
        .unwrap();

    assert_eq!(result, json!({ "display_name": "Ada", "language": "de" }));
    assert_eq!(count(&pool, "history").await, 1);
    assert_eq!(count(&pool, "outbox").await, 1);
}

#[sqlx::test]
async fn invalid_names_are_validation_errors_with_params(pool: PgPool) {
    let frame = frame(&pool);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();

    for (name, reason) in [
        (String::new(), "empty"),
        ("  \t\n ".to_owned(), "empty"),
        ("a".repeat(65), "too_long"),
    ] {
        let error = update(&frame, &person, &name, Value::Null, Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
        assert_eq!(error["params"]["field"], "display_name");
        assert_eq!(error["params"]["reason"], reason);
        if reason == "too_long" {
            assert_eq!(error["params"]["max"], "64");
        }
    }
    assert_eq!(row(&pool, &person).await, (None, None));
    assert_eq!(count(&pool, "history").await, 0);
}

#[sqlx::test]
async fn sixty_four_characters_with_umlauts_and_emoji_are_valid(pool: PgPool) {
    let frame = frame(&pool);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let name = format!("{}{}{}", "ä".repeat(30), "🎵".repeat(30), "ß".repeat(4));
    assert_eq!(name.chars().count(), 64);

    let result = update(&frame, &person, &name, Value::Null, Run::Apply)
        .await
        .unwrap();

    assert_eq!(result["display_name"], name);
    assert_eq!(row(&pool, &person).await.0, Some(name));
}

#[sqlx::test]
async fn invalid_language_tags_are_validation_errors(pool: PgPool) {
    let frame = frame(&pool);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();

    for tag in ["", "de_DE", "x", "1de", "d e", &"a".repeat(36)] {
        let error = update(&frame, &person, "Ada", json!(tag), Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::ValidationError.as_str(), "{tag}");
        assert_eq!(error["params"]["field"], "language");
        assert_eq!(error["params"]["reason"], "invalid");
    }
    assert_eq!(row(&pool, &person).await, (None, None));

    for tag in [
        json!("de"),
        json!("en-GB"),
        Value::Null,
        json!("a".repeat(35)),
    ] {
        update(&frame, &person, "Ada", tag, Run::Apply)
            .await
            .unwrap();
    }
}

#[sqlx::test]
async fn every_call_touches_only_the_own_row(pool: PgPool) {
    let frame = frame(&pool);
    let first = frame.test_actor(ActorKind::Person).await.unwrap();
    let second = frame.test_actor(ActorKind::Person).await.unwrap();
    update(&frame, &first, "Erste", json!("de"), Run::Apply)
        .await
        .unwrap();
    update(&frame, &second, "Zweite", json!("en"), Run::Apply)
        .await
        .unwrap();

    update(&frame, &first, "Erste neu", Value::Null, Run::Apply)
        .await
        .unwrap();

    assert_eq!(
        get(&frame, &first).await.unwrap(),
        json!({ "display_name": "Erste neu", "language": null })
    );
    assert_eq!(
        get(&frame, &second).await.unwrap(),
        json!({ "display_name": "Zweite", "language": "en" })
    );
    assert_eq!(
        row(&pool, &second).await,
        (Some("Zweite".into()), Some("en".into()))
    );
    // Es gibt keine Eingabe für eine Personenkennung; eine mitgeschickte wird nie ausgewertet.
    call(
        &frame,
        &first,
        "person.update_profile",
        json!({ "person_id": second.id().uuid(), "display_name": "X", "language": null }),
        Run::Apply,
    )
    .await
    .unwrap();
    assert_eq!(row(&pool, &first).await, (Some("X".into()), None));
    assert_eq!(row(&pool, &second).await.0, Some("Zweite".into()));
}

#[sqlx::test]
async fn a_missing_language_field_is_rejected_instead_of_clearing_the_language(pool: PgPool) {
    let frame = frame(&pool);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    update(&frame, &person, "Ada", json!("de"), Run::Apply)
        .await
        .unwrap();

    let error = call(
        &frame,
        &person,
        "person.update_profile",
        json!({ "display_name": "Ada" }),
        Run::Apply,
    )
    .await
    .unwrap_err();

    assert_eq!(error["code"], ErrorCode::InvalidParams.as_str());
    assert_eq!(row(&pool, &person).await.1, Some("de".into()));
}

#[sqlx::test]
async fn dry_run_changes_nothing(pool: PgPool) {
    let frame = frame(&pool);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();

    let result = update(&frame, &person, "Ada", json!("en"), Run::DryRun)
        .await
        .unwrap();

    assert_eq!(result, json!({ "display_name": "Ada", "language": "en" }));
    assert_eq!(row(&pool, &person).await, (None, None));
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

#[sqlx::test]
async fn http_updates_and_reads_the_profile_of_the_test_principal(pool: PgPool) {
    let app = chronos_web::router(
        std::path::Path::new("/nonexistent-frontend"),
        frame(&pool),
        None,
        chronos_core::guest::GuestStore::new(pool.clone()),
        chronos_web::Instance::default(),
    );
    let send = |name: &'static str, body: Value| {
        let app = app.clone();
        async move {
            let request = Request::builder()
                .method(Method::POST)
                .uri(format!("/api/v1/operations/{name}"))
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap();
            let response = app.oneshot(request).await.unwrap();
            let status = response.status();
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            (status, serde_json::from_slice::<Value>(&body).unwrap())
        }
    };

    let (status, body) = send(
        "person.update_profile",
        json!({ "display_name": " Ada ", "language": "en" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "display_name": "Ada", "language": "en" }));

    let (status, body) = send("person.get_profile", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "display_name": "Ada", "language": "en" }));

    let (status, body) = send(
        "person.update_profile",
        json!({ "display_name": "", "language": null }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "validation_error");
    assert_eq!(body["params"]["field"], "display_name");
}

#[test]
fn operation_schema_snapshots() {
    let operations = Frame::describe();
    let operations: Vec<&Value> = operations
        .as_array()
        .unwrap()
        .iter()
        .filter(|operation| {
            matches!(
                operation["name"].as_str(),
                Some("person.get_profile" | "person.update_profile")
            )
        })
        .collect();
    assert_eq!(operations.len(), 2);
    insta::assert_json_snapshot!(operations);
}
