//! Operation `team.create` (#93) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit `team.create` im Verzeichnis der Operationen steht.
use std::time::Duration;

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

    let history: (Uuid, String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id, correlation_id FROM history")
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
            json!({ "id": team_id, "name": "Jugendchor", "parent_team_id": null }),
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

async fn create_under(
    frame: &Frame,
    caller: &Principal,
    name: &str,
    parent: Uuid,
    run: Run,
) -> Result<Value, Value> {
    frame
        .execute(
            caller,
            "team.create",
            json!({ "name": name, "parent_team_id": parent }),
            Uuid::new_v4(),
            run,
        )
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

fn id_of(result: &Value) -> Uuid {
    serde_json::from_value(result["id"].clone()).unwrap()
}

async fn insert_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn insert_membership(pool: &PgPool, person: &Principal, team: Uuid) {
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(person.id().uuid())
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
}

async fn assert_nothing_written_beyond(pool: &PgPool, teams: i64, memberships: i64) {
    assert_eq!(count(pool, "team").await, teams, "table team");
    assert_eq!(
        count(pool, "membership").await,
        memberships,
        "table membership"
    );
    assert_eq!(count(pool, "history").await, 0, "table history");
    assert_eq!(count(pool, "outbox").await, 0, "table outbox");
}

#[sqlx::test]
async fn member_creates_a_sub_team_with_membership_history_and_event(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    insert_membership(&pool, &caller, parent).await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &caller,
            "team.create",
            json!({ "name": " Chor ", "parent_team_id": parent }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    let team_id = id_of(&outcome.result);
    assert_eq!(outcome.result["name"], "Chor");
    assert_eq!(outcome.result["parent_team_id"], json!(parent));
    let stored: (String, Option<Uuid>) =
        sqlx::query_as("SELECT name, parent_team_id FROM team WHERE id = $1")
            .bind(team_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored, ("Chor".to_owned(), Some(parent)));
    let members: Vec<Uuid> =
        sqlx::query_scalar("SELECT person_id FROM membership WHERE team_id = $1")
            .bind(team_id)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(members, [caller.id().uuid()]);
    let history: (Uuid, String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id, correlation_id FROM history")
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
            json!({ "id": team_id, "name": "Chor", "parent_team_id": parent }),
            caller.id().uuid(),
        )
    );
}

#[sqlx::test]
async fn only_the_own_membership_counts_across_a_chain_of_four_levels(pool: PgPool) {
    let (frame, founder) = frame_and_caller(&pool).await;
    let deep_member = frame.test_actor(ActorKind::Person).await.unwrap();
    let mut chain = vec![
        create(&frame, &founder, "Ebene 1", Run::Apply)
            .await
            .unwrap(),
    ];
    for level in 2..=4 {
        let parent = id_of(chain.last().unwrap());
        let name = format!("Ebene {level}");
        chain.push(
            create_under(&frame, &founder, &name, parent, Run::Apply)
                .await
                .unwrap(),
        );
    }
    let [root, _, _, leaf] = [0, 1, 2, 3].map(|index| id_of(&chain[index]));
    insert_membership(&pool, &deep_member, leaf).await;

    let below_root = create_under(&frame, &deep_member, "Neu unter Wurzel", root, Run::Apply)
        .await
        .unwrap_err();
    assert_eq!(below_root["code"], ErrorCode::NotFound.as_str());
    let below_leaf = create_under(&frame, &deep_member, "Ebene 5", leaf, Run::Apply)
        .await
        .unwrap();

    assert_eq!(below_leaf["parent_team_id"], json!(leaf));
    let depth: i32 = sqlx::query_scalar(
        "WITH RECURSIVE up (id, depth) AS (
             SELECT id, 1 FROM team WHERE id = $1
           UNION ALL
             SELECT team.id, up.depth + 1 FROM up
             JOIN team ON team.id = (SELECT parent_team_id FROM team WHERE id = up.id)
         ) SELECT max(depth) FROM up",
    )
    .bind(id_of(&below_leaf))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(depth, 5);
}

#[sqlx::test]
async fn non_member_guest_unknown_and_deleted_parents_look_the_same_and_write_nothing(
    pool: PgPool,
) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = insert_team(&pool, "Verein", None).await;
    let choir = insert_team(&pool, "Chor", Some(club)).await;
    let gone = insert_team(&pool, "Weg", None).await;
    insert_membership(&pool, &caller, club).await;
    insert_membership(&pool, &caller, gone).await;
    insert_membership(&pool, &guest, club).await;
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(gone)
    .execute(&pool)
    .await
    .unwrap();
    let cases = [
        ("non-member", &outsider, club),
        ("guest with own row", &guest, club),
        ("unknown", &caller, Uuid::new_v4()),
        ("deleted", &caller, gone),
        // Die Mitgliedschaft im Oberteam macht nicht zum Mitglied des Unter-Teams.
        ("member of the parent only", &caller, choir),
    ];

    for (case, who, parent) in cases {
        let error = create_under(&frame, who, "Neu", parent, Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{case}");
        assert_eq!(error["params"], json!({}), "{case}");
    }

    assert_nothing_written_beyond(&pool, 3, 3).await;
}

#[sqlx::test]
async fn non_member_sees_not_found_even_for_an_invalid_name(pool: PgPool) {
    let (frame, _) = frame_and_caller(&pool).await;
    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = insert_team(&pool, "Verein", None).await;

    let error = create_under(&frame, &outsider, "", club, Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_nothing_written_beyond(&pool, 1, 0).await;
}

#[sqlx::test]
async fn name_rules_apply_to_sub_teams_and_a_missing_parent_keeps_the_old_behaviour(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let club = insert_team(&pool, "Verein", None).await;
    insert_membership(&pool, &caller, club).await;

    for (name, reason) in [("  ", "empty"), (&"😀".repeat(33), "too_long")] {
        let error = create_under(&frame, &caller, name, club, Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
        assert_eq!(error["params"]["field"], "name");
        assert_eq!(error["params"]["reason"], reason);
    }
    assert_nothing_written_beyond(&pool, 1, 1).await;

    let longest = "😀".repeat(32);
    let child = create_under(&frame, &caller, &longest, club, Run::Apply)
        .await
        .unwrap();
    assert_eq!(child["name"], longest.as_str());

    let explicit_null = frame
        .execute(
            &caller,
            "team.create",
            json!({ "name": "Wurzel", "parent_team_id": null }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap();
    assert_eq!(explicit_null.result["parent_team_id"], Value::Null);
}

#[sqlx::test]
async fn dry_run_of_a_sub_team_returns_the_result_without_writing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let club = insert_team(&pool, "Verein", None).await;
    insert_membership(&pool, &caller, club).await;

    let outcome = frame
        .execute(
            &caller,
            "team.create",
            json!({ "name": "Chor", "parent_team_id": club }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result["parent_team_id"], json!(club));
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_nothing_written_beyond(&pool, 1, 1).await;
}

#[sqlx::test]
async fn creating_waits_for_a_concurrent_delete_and_then_finds_the_parent_gone(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let club = insert_team(&pool, "Verein", None).await;
    insert_membership(&pool, &caller, club).await;
    // Wie `delete_team_tree`: die Zeile des Elternteams wird aktualisiert und bleibt gesperrt.
    let mut deleting = pool.begin().await.unwrap();
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(club)
    .execute(&mut *deleting)
    .await
    .unwrap();

    let creating = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { create_under(&frame, &caller, "Chor", club, Run::Apply).await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;
    deleting.commit().await.unwrap();
    let error = creating.await.unwrap().unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_nothing_written_beyond(&pool, 1, 1).await;
}

async fn wait_until_a_statement_waits_for_a_lock(pool: &PgPool) {
    for _ in 0..100 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity \
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        if waiting > 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("no statement waited for the lock within five seconds");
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
