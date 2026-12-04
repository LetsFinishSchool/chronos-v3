//! Operation `team.create` (#93) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit `team.create` im Verzeichnis der Operationen steht.
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const FOREIGN_KEY_VIOLATION: &str = "23503";

async fn frame_and_caller(pool: &PgPool) -> (Frame, Principal) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let caller = frame.test_actor(ActorKind::Person).await.unwrap();
    (frame, caller)
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "team" => "SELECT count(*) FROM team",
        "membership" => "SELECT count(*) FROM membership",
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn assert_nothing_written(pool: &PgPool) {
    for table in ["team", "membership", "history", "outbox"] {
        assert_eq!(count(pool, table).await, 0, "table {table}");
    }
}

async fn create(frame: &Frame, caller: &Principal, name: &str, run: Run) -> Result<Value, Value> {
    frame
        .execute(
            caller,
            "team.create",
            json!({ "name": name }),
            Uuid::new_v4(),
            run,
        )
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

#[sqlx::test]
async fn creates_team_membership_history_and_event_in_one_transaction(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &caller,
            "team.create",
            json!({ "name": "  Jugendchor " }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    let team_id: Uuid = serde_json::from_value(outcome.result["id"].clone()).unwrap();
    assert_eq!(outcome.result["name"], "Jugendchor");

    let team: (String, Option<Uuid>) =
        sqlx::query_as("SELECT name, parent_team_id FROM team WHERE id = $1")
            .bind(team_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(team, ("Jugendchor".to_owned(), None));

    let members: Vec<Uuid> =
        sqlx::query_scalar("SELECT person_id FROM membership WHERE team_id = $1")
            .bind(team_id)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(members, [caller.id().uuid()]);

    let history: (Uuid, String, String, Uuid, Option<Value>, Uuid) = sqlx::query_as(
        "SELECT actor, action, object_kind, object_id, previous_state, correlation_id FROM history",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        history,
        (
            caller.id().uuid(),
            "team.create".to_owned(),
            "team".to_owned(),
            team_id,
            None,
            correlation_id,
        )
    );

    let event: (String, Value, Uuid) = sqlx::query_as("SELECT event, payload, actor FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        event,
        (
            "team.created".to_owned(),
            json!({ "id": team_id, "name": "Jugendchor" }),
            caller.id().uuid(),
        )
    );
}

#[sqlx::test]
async fn failure_after_the_insert_leaves_neither_team_nor_membership(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    // Ohne `person`-Zeile scheitert die Mitgliedschaft am Fremdschlüssel, nachdem das Team
    // schon eingefügt wurde.
    sqlx::query("DELETE FROM person WHERE id = $1")
        .bind(caller.id().uuid())
        .execute(&pool)
        .await
        .unwrap();

    let error = create(&frame, &caller, "Jugendchor", Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], "database");
    assert_eq!(error["params"]["sqlstate"], FOREIGN_KEY_VIOLATION);
    assert_nothing_written(&pool).await;
}

#[sqlx::test]
async fn invalid_names_fail_with_a_stable_validation_code(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let cases = [
        ("", "empty"),
        ("   \t ", "empty"),
        (&"a".repeat(33), "too_long"),
        (&"ä".repeat(33), "too_long"),
        (&"😀".repeat(33), "too_long"),
    ];

    for (name, reason) in cases {
        let error = create(&frame, &caller, name, Run::Apply).await.unwrap_err();
        assert_eq!(
            error["code"],
            ErrorCode::ValidationError.as_str(),
            "name {name:?}"
        );
        assert_eq!(error["params"]["field"], "name", "name {name:?}");
        assert_eq!(error["params"]["reason"], reason, "name {name:?}");
    }
    assert_nothing_written(&pool).await;
}

#[sqlx::test]
async fn names_of_exactly_32_characters_are_accepted_even_if_multibyte(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;

    for name in ["a".repeat(32), "ä".repeat(32), "😀".repeat(32)] {
        let result = create(&frame, &caller, &name, Run::Apply).await.unwrap();
        assert_eq!(result["name"], name.as_str());
    }

    let lengths: Vec<i32> =
        sqlx::query_scalar("SELECT char_length(name) FROM team ORDER BY created_at, name")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(lengths, [32, 32, 32]);
}

#[sqlx::test]
async fn guest_is_refused_and_nothing_is_written(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();

    let error = create(&frame, &guest, "Jugendchor", Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_nothing_written(&pool).await;
}

#[sqlx::test]
async fn dry_run_returns_the_result_without_writing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;

    let outcome = frame
        .execute(
            &caller,
            "team.create",
            json!({ "name": "Jugendchor" }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result["name"], "Jugendchor");
    assert!(outcome.result["id"].is_string());
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_nothing_written(&pool).await;
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let create = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "team.create")
        .unwrap();
    insta::assert_json_snapshot!(create);
}
