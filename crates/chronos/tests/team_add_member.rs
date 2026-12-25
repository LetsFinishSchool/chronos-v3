//! Operationen `team.add_candidates` und `team.add_member` (#460) über den Rahmen gegen echtes
//! PostgreSQL. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit die Operationen im Verzeichnis stehen.
use std::time::Duration;

use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain::teams::delete_team_tree;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Wurzel-Team "Verein" mit dem Unter-Team "Chor".
struct Fixture {
    frame: Frame,
    parent: Uuid,
    child: Uuid,
}

async fn fixture(pool: &PgPool) -> Fixture {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let parent = new_team(pool, "Verein", None).await;
    let child = new_team(pool, "Chor", Some(parent)).await;
    Fixture {
        frame,
        parent,
        child,
    }
}

async fn new_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn join(pool: &PgPool, team: Uuid, person: &Principal) {
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(person.id().uuid())
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
}

async fn person(frame: &Frame, pool: &PgPool, name: Option<&str>, teams: &[Uuid]) -> Principal {
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    sqlx::query("UPDATE person SET display_name = $2 WHERE id = $1")
        .bind(person.id().uuid())
        .bind(name)
        .execute(pool)
        .await
        .unwrap();
    for team in teams {
        join(pool, *team, &person).await;
    }
    person
}

/// Gast mit Mitgliedschaft im Team, beigetreten über einen Team-Link.
async fn guest_in(frame: &Frame, pool: &PgPool, team: Uuid, creator: &Principal) -> Principal {
    let link: Uuid = sqlx::query_scalar(
        "INSERT INTO invite_link (kind, team_id, token_hash, created_by, expires_at) \
         VALUES ('team', $1, sha256(gen_random_uuid()::text::bytea), $2, \
                 now() + interval '30 days') RETURNING id",
    )
    .bind(team)
    .bind(creator.id().uuid())
    .fetch_one(pool)
    .await
    .unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    sqlx::query(
        "INSERT INTO guest (person_id, link_id, session_hash, return_hash) \
         VALUES ($1, $2, sha256(gen_random_uuid()::text::bytea), \
                 sha256(gen_random_uuid()::text::bytea))",
    )
    .bind(guest.id().uuid())
    .bind(link)
    .execute(pool)
    .await
    .unwrap();
    join(pool, team, &guest).await;
    guest
}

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

async fn candidates(
    frame: &Frame,
    caller: &Principal,
    team: Uuid,
    query: Option<&str>,
) -> Result<Value, Value> {
    let params = match query {
        Some(query) => json!({ "team_id": team, "query": query }),
        None => json!({ "team_id": team }),
    };
    call(frame, caller, "team.add_candidates", params).await
}

async fn add(
    frame: &Frame,
    caller: &Principal,
    team: Uuid,
    person: &Principal,
) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "team.add_member",
        json!({ "team_id": team, "person_id": person.id().uuid() }),
    )
    .await
}

fn names(listed: &Value) -> Vec<Option<&str>> {
    listed["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str())
        .collect()
}

fn not_found(error: &Value) {
    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert!(
        error
            .get("params")
            .is_none_or(|params| params.is_null() || params == &json!({}))
    );
}

fn rejected(error: &Value, field: &str, reason: &str) {
    assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
    assert_eq!(error["params"]["field"], field);
    assert_eq!(error["params"]["reason"], reason);
}

async fn is_member_row(pool: &PgPool, team: Uuid, person: &Principal) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM membership WHERE team_id = $1 AND person_id = $2)",
    )
    .bind(team)
    .bind(person.id().uuid())
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn count(pool: &PgPool, table: &'static str) -> i64 {
    let sql = match table {
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        other => panic!("unexpected table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[sqlx::test]
async fn lists_parent_members_not_yet_in_the_team_sorted(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let caller = person(&frame, &pool, Some("Anna"), &[parent, child]).await;
    person(&frame, &pool, Some("zoe"), &[parent]).await;
    person(&frame, &pool, Some("Bea"), &[parent]).await;
    person(&frame, &pool, None, &[parent]).await;
    person(&frame, &pool, Some("schon da"), &[parent, child]).await;
    person(&frame, &pool, Some("nur Chor"), &[child]).await;
    person(&frame, &pool, Some("fremd"), &[]).await;

    let listed = candidates(&frame, &caller, child, None).await.unwrap();

    assert_eq!(names(&listed), [Some("Bea"), Some("zoe"), None]);
    assert_eq!(listed["truncated"], false);
    assert!(listed["candidates"][0]["person_id"].is_string());
}

#[sqlx::test]
async fn search_matches_part_of_the_name_ignoring_case_and_wildcards(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let caller = person(&frame, &pool, Some("Anna"), &[parent, child]).await;
    person(&frame, &pool, Some("Barbara Müller"), &[parent]).await;
    person(&frame, &pool, Some("Bernd"), &[parent]).await;
    person(&frame, &pool, Some("100%"), &[parent]).await;

    let by_part = candidates(&frame, &caller, child, Some("BAR"))
        .await
        .unwrap();
    let percent = candidates(&frame, &caller, child, Some("%")).await.unwrap();
    let blank = candidates(&frame, &caller, child, Some("  "))
        .await
        .unwrap();
    let none = candidates(&frame, &caller, child, Some("xyz"))
        .await
        .unwrap();

    assert_eq!(names(&by_part), [Some("Barbara Müller")]);
    assert_eq!(names(&percent), [Some("100%")]);
    assert_eq!(blank["candidates"].as_array().unwrap().len(), 3);
    assert_eq!(names(&none), Vec::<Option<&str>>::new());
}

#[sqlx::test]
async fn lists_at_most_200_candidates_and_reports_truncation(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let caller = person(&frame, &pool, Some("A"), &[parent, child]).await;
    sqlx::query(
        "WITH new_people AS (INSERT INTO person (kind, display_name) \
             SELECT 'person', 'P' || n FROM generate_series(1, 201) n RETURNING id) \
         INSERT INTO membership (person_id, team_id) SELECT id, $1 FROM new_people",
    )
    .bind(parent)
    .execute(&pool)
    .await
    .unwrap();

    let listed = candidates(&frame, &caller, child, None).await.unwrap();

    assert_eq!(listed["candidates"].as_array().unwrap().len(), 200);
    assert_eq!(listed["truncated"], true);
}

#[sqlx::test]
async fn guests_of_the_parent_are_never_candidates(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let caller = person(&frame, &pool, Some("Anna"), &[parent, child]).await;
    guest_in(&frame, &pool, parent, &caller).await;

    let listed = candidates(&frame, &caller, child, None).await.unwrap();

    assert_eq!(names(&listed), Vec::<Option<&str>>::new());
}

#[sqlx::test]
async fn only_the_direct_parent_counts(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let grandchild = new_team(&pool, "Sopran", Some(child)).await;
    let caller = person(&frame, &pool, Some("Anna"), &[child, grandchild]).await;
    person(&frame, &pool, Some("Verein"), &[parent]).await;
    person(&frame, &pool, Some("Chor"), &[child]).await;

    let listed = candidates(&frame, &caller, grandchild, None).await.unwrap();

    assert_eq!(names(&listed), [Some("Chor")]);
}

#[sqlx::test]
async fn a_root_team_has_no_candidates_and_cannot_add(pool: PgPool) {
    let Fixture { frame, parent, .. } = fixture(&pool).await;
    let caller = person(&frame, &pool, Some("Anna"), &[parent]).await;
    let other = person(&frame, &pool, Some("Ben"), &[]).await;

    let listed = candidates(&frame, &caller, parent, None).await.unwrap_err();
    let added = add(&frame, &caller, parent, &other).await.unwrap_err();

    rejected(&listed, "team_id", "no_parent");
    rejected(&added, "team_id", "no_parent");
    assert!(!is_member_row(&pool, parent, &other).await);
}

#[sqlx::test]
async fn a_member_adds_a_parent_member_with_history_and_event(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let anna = person(&frame, &pool, Some("Anna"), &[parent, child]).await;
    let ben = person(&frame, &pool, Some("Ben"), &[parent]).await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &anna,
            "team.add_member",
            json!({ "team_id": child, "person_id": ben.id().uuid() }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    assert_eq!(
        outcome.result,
        json!({ "team_id": child, "person_id": ben.id().uuid(), "added": true })
    );
    assert!(is_member_row(&pool, child, &ben).await);
    let history: (Uuid, String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id, correlation_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            anna.id().uuid(),
            "team.member_add".to_owned(),
            "team".to_owned(),
            child,
            correlation_id
        )
    );
    let event: (String, Value) = sqlx::query_as("SELECT event, payload FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(event.0, "team.member_added");
    assert_eq!(
        event.1,
        json!({
            "team_id": child,
            "person_id": ben.id().uuid(),
            "via": "direct",
            "added_by": anna.id().uuid(),
        })
    );
    let listed = candidates(&frame, &anna, child, None).await.unwrap();
    assert_eq!(names(&listed), Vec::<Option<&str>>::new());
}

#[sqlx::test]
async fn adding_twice_changes_nothing_the_second_time(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let anna = person(&frame, &pool, Some("Anna"), &[parent, child]).await;
    let ben = person(&frame, &pool, Some("Ben"), &[parent]).await;
    add(&frame, &anna, child, &ben).await.unwrap();

    let again = add(&frame, &anna, child, &ben).await.unwrap();
    let existing = add(&frame, &anna, child, &anna).await.unwrap();

    assert_eq!(again["added"], false);
    assert_eq!(existing["added"], false);
    assert_eq!(count(&pool, "history").await, 1);
    assert_eq!(count(&pool, "outbox").await, 1);
}

#[sqlx::test]
async fn people_outside_the_parent_and_guests_cannot_be_added(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let anna = person(&frame, &pool, Some("Anna"), &[parent, child]).await;
    let stranger = person(&frame, &pool, Some("Fremd"), &[]).await;
    let sibling = new_team(&pool, "Orchester", Some(parent)).await;
    let sibling_only = person(&frame, &pool, Some("Orchester"), &[sibling]).await;
    let other_root = new_team(&pool, "Anderer Verein", None).await;
    let elsewhere = person(&frame, &pool, Some("Woanders"), &[other_root]).await;
    let guest = guest_in(&frame, &pool, parent, &anna).await;

    for candidate in [&stranger, &sibling_only, &elsewhere, &guest] {
        let error = add(&frame, &anna, child, candidate).await.unwrap_err();
        rejected(&error, "person", "not_in_parent");
        assert!(!is_member_row(&pool, child, candidate).await);
    }
    let unknown = call(
        &frame,
        &anna,
        "team.add_member",
        json!({ "team_id": child, "person_id": Uuid::new_v4() }),
    )
    .await
    .unwrap_err();
    rejected(&unknown, "person", "not_in_parent");
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

#[sqlx::test]
async fn membership_in_a_sub_sub_team_does_not_allow_adding(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let grandchild = new_team(&pool, "Sopran", Some(child)).await;
    let deep = person(&frame, &pool, Some("Tief"), &[grandchild]).await;
    let ben = person(&frame, &pool, Some("Ben"), &[parent]).await;

    not_found(&candidates(&frame, &deep, child, None).await.unwrap_err());
    not_found(&add(&frame, &deep, child, &ben).await.unwrap_err());
    assert!(!is_member_row(&pool, child, &ben).await);
}

#[sqlx::test]
async fn non_members_guests_and_unknown_or_deleted_teams_get_not_found(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let anna = person(&frame, &pool, Some("Anna"), &[parent, child]).await;
    let ben = person(&frame, &pool, Some("Ben"), &[parent]).await;
    let only_parent = person(&frame, &pool, Some("Eltern"), &[parent]).await;
    let guest = guest_in(&frame, &pool, child, &anna).await;
    let deleted = new_team(&pool, "Weg", Some(parent)).await;
    join(&pool, deleted, &anna).await;
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(deleted)
    .execute(&pool)
    .await
    .unwrap();

    let cases = [
        candidates(&frame, &only_parent, child, None).await,
        candidates(&frame, &guest, child, None).await,
        candidates(&frame, &anna, Uuid::new_v4(), None).await,
        candidates(&frame, &anna, deleted, None).await,
        add(&frame, &only_parent, child, &ben)
            .await
            .map(|_| json!(null)),
        add(&frame, &guest, child, &ben).await.map(|_| json!(null)),
        add(&frame, &anna, Uuid::new_v4(), &ben)
            .await
            .map(|_| json!(null)),
        add(&frame, &anna, deleted, &ben).await.map(|_| json!(null)),
    ];

    for case in cases {
        not_found(&case.unwrap_err());
    }
    assert!(!is_member_row(&pool, child, &ben).await);
    assert_eq!(count(&pool, "history").await, 0);
}

#[sqlx::test]
async fn listing_writes_neither_history_nor_events(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let anna = person(&frame, &pool, Some("Anna"), &[parent, child]).await;

    candidates(&frame, &anna, child, None).await.unwrap();

    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

#[sqlx::test]
async fn a_dry_run_changes_nothing(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let anna = person(&frame, &pool, Some("Anna"), &[parent, child]).await;
    let ben = person(&frame, &pool, Some("Ben"), &[parent]).await;

    let outcome = frame
        .execute(
            &anna,
            "team.add_member",
            json!({ "team_id": child, "person_id": ben.id().uuid() }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert!(!is_member_row(&pool, child, &ben).await);
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

#[sqlx::test]
async fn adding_while_the_team_is_deleted_leaves_no_membership_in_a_living_team(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let anna = person(&frame, &pool, Some("Anna"), &[parent, child]).await;
    let ben = person(&frame, &pool, Some("Ben"), &[parent]).await;

    // Das Löschen hält die Teamzeile, bis die Testtransaktion endet; das Hinzufügen wartet an
    // der geteilten Sperre und sieht danach `deleted_at`.
    let mut deleting = pool.begin().await.unwrap();
    delete_team_tree(&mut deleting, chronos_domain::teams::TeamId::new(child))
        .await
        .unwrap();
    let waiting = tokio::spawn({
        let frame = frame.clone();
        async move { add(&frame, &anna, child, &ben).await }
    });
    wait_until_statements_wait_for_a_lock(&pool, 1).await;
    deleting.commit().await.unwrap();

    not_found(&waiting.await.unwrap().unwrap_err());
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM membership WHERE team_id = $1")
        .bind(child)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
}

#[sqlx::test]
async fn a_candidate_removed_from_the_parent_while_waiting_is_not_added(pool: PgPool) {
    let Fixture {
        frame,
        parent,
        child,
    } = fixture(&pool).await;
    let anna = person(&frame, &pool, Some("Anna"), &[parent, child]).await;
    let ben = person(&frame, &pool, Some("Ben"), &[parent]).await;

    // Die Testtransaktion hält die Mitgliedschaftszeile des Kandidaten im Oberteam; das
    // Hinzufügen wartet darauf und darf Ben nach dem Entfernen nicht mehr aufnehmen.
    let mut holding = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM membership WHERE team_id = $1 AND person_id = $2 FOR UPDATE")
        .bind(parent)
        .bind(ben.id().uuid())
        .execute(&mut *holding)
        .await
        .unwrap();
    let adding = tokio::spawn({
        let frame = frame.clone();

        async move { add(&frame, &anna, child, &ben).await }
    });
    wait_until_statements_wait_for_a_lock(&pool, 1).await;
    sqlx::query("DELETE FROM membership WHERE team_id = $1 AND person_id = $2")
        .bind(parent)
        .bind(ben.id().uuid())
        .execute(&mut *holding)
        .await
        .unwrap();
    holding.commit().await.unwrap();

    rejected(
        &adding.await.unwrap().unwrap_err(),
        "person",
        "not_in_parent",
    );
    assert!(!is_member_row(&pool, child, &ben).await);
}

async fn wait_until_statements_wait_for_a_lock(pool: &PgPool, expected: i64) {
    for _ in 0..100 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity \
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        if waiting >= expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("fewer than {expected} statements waited for a lock within five seconds");
}

#[test]
fn operation_schema_snapshots() {
    for name in ["team.add_candidates", "team.add_member"] {
        insta::assert_json_snapshot!(name, operation_description(name));
    }
}

fn operation_description(name: &str) -> Value {
    Frame::describe()
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == name)
        .unwrap()
        .clone()
}
