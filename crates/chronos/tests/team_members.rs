//! Operationen `team.members`, `team.remove_member` und `team.leave` (#458) über den Rahmen
//! gegen echtes PostgreSQL. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit die Operationen im Verzeichnis stehen.
use std::time::Duration;

use chronos_core::time::Timestamp;
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain::appointments::{AppointmentKind, NewAppointment, insert_appointment};
use chronos_domain::responses::{ResponseStatus, upsert_response};
use chronos_domain::teams::TeamId;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Fixture {
    frame: Frame,
    team: Uuid,
}

async fn fixture(pool: &PgPool, name: &str) -> Fixture {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(pool, name, None).await;
    Fixture { frame, team }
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

/// Person mit Anzeigename (oder ohne), Mitglied des Teams.
async fn member(frame: &Frame, pool: &PgPool, team: Uuid, name: Option<&str>) -> Principal {
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    sqlx::query("UPDATE person SET display_name = $2 WHERE id = $1")
        .bind(person.id().uuid())
        .bind(name)
        .execute(pool)
        .await
        .unwrap();
    join(pool, team, &person).await;
    person
}

/// Gast mit Mitgliedschaft im Team, der über den Team-Link `link` beigetreten ist.
async fn guest(frame: &Frame, pool: &PgPool, team: Uuid, link: Uuid, name: &str) -> Principal {
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    sqlx::query("UPDATE person SET display_name = $2 WHERE id = $1")
        .bind(guest.id().uuid())
        .bind(name)
        .execute(pool)
        .await
        .unwrap();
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

async fn team_link(pool: &PgPool, team: Uuid, created_by: &Principal) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO invite_link (kind, team_id, token_hash, created_by, expires_at) \
         VALUES ('team', $1, sha256(gen_random_uuid()::text::bytea), $2, \
                 now() + interval '30 days') RETURNING id",
    )
    .bind(team)
    .bind(created_by.id().uuid())
    .fetch_one(pool)
    .await
    .unwrap()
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

async fn members(frame: &Frame, caller: &Principal, team: Uuid) -> Result<Value, Value> {
    call(frame, caller, "team.members", json!({ "team_id": team })).await
}

fn not_found(error: &Value) {
    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert!(
        error
            .get("params")
            .is_none_or(|params| params.is_null() || params == &json!({}))
    );
}

#[sqlx::test]
async fn lists_direct_members_and_guests_sorted_with_self_marker(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let zoe = member(&frame, &pool, team, Some("zoe")).await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let nameless = member(&frame, &pool, team, None).await;
    let link = team_link(&pool, team, &anna).await;
    let gast = guest(&frame, &pool, team, link, "Bea Gast").await;

    let listed = members(&frame, &zoe, team).await.unwrap();

    assert_eq!(
        listed,
        json!({
            "members": [
                { "person_id": anna.id().uuid(), "name": "Anna", "guest": false, "self": false },
                { "person_id": gast.id().uuid(), "name": "Bea Gast", "guest": true, "self": false },
                { "person_id": zoe.id().uuid(), "name": "zoe", "guest": false, "self": true },
                { "person_id": nameless.id().uuid(), "name": null, "guest": false, "self": false },
            ],
            "truncated": false,
        })
    );
}

#[sqlx::test]
async fn members_of_other_teams_in_the_tree_are_not_listed(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Chor").await;
    let child = new_team(&pool, "Sopran", Some(team)).await;
    let parent = new_team(&pool, "Verein", None).await;
    sqlx::query("UPDATE team SET parent_team_id = $1 WHERE id = $2")
        .bind(parent)
        .bind(team)
        .execute(&pool)
        .await
        .unwrap();
    let here = member(&frame, &pool, team, Some("Hier")).await;
    member(&frame, &pool, child, Some("Kind")).await;
    member(&frame, &pool, parent, Some("Eltern")).await;

    let listed = members(&frame, &here, team).await.unwrap();

    assert_eq!(listed["members"].as_array().unwrap().len(), 1);
    assert_eq!(listed["members"][0]["name"], "Hier");
}

#[sqlx::test]
async fn guests_disappear_with_their_link(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let valid = team_link(&pool, team, &anna).await;
    let revoked = team_link(&pool, team, &anna).await;
    let expired = team_link(&pool, team, &anna).await;
    guest(&frame, &pool, team, valid, "Gültig").await;
    guest(&frame, &pool, team, revoked, "Widerrufen").await;
    guest(&frame, &pool, team, expired, "Abgelaufen").await;
    sqlx::query("UPDATE invite_link SET revoked_at = now() WHERE id = $1")
        .bind(revoked)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE invite_link SET expires_at = now() - interval '1 second' WHERE id = $1")
        .bind(expired)
        .execute(&pool)
        .await
        .unwrap();

    let listed = members(&frame, &anna, team).await.unwrap();

    let names: Vec<_> = listed["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Anna", "Gültig"]);
}

#[sqlx::test]
async fn non_members_guests_and_unknown_teams_get_the_same_not_found(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let link = team_link(&pool, team, &anna).await;
    let gast = guest(&frame, &pool, team, link, "Gast").await;
    let stranger = frame.test_actor(ActorKind::Person).await.unwrap();
    let other_team = new_team(&pool, "Orchester", None).await;
    let deleted = new_team(&pool, "Weg", None).await;
    join(&pool, deleted, &anna).await;
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(deleted)
    .execute(&pool)
    .await
    .unwrap();

    let cases = [
        members(&frame, &stranger, team).await,
        members(&frame, &anna, other_team).await,
        members(&frame, &gast, team).await,
        members(&frame, &anna, Uuid::new_v4()).await,
        members(&frame, &anna, deleted).await,
    ];

    for case in cases {
        not_found(&case.unwrap_err());
    }
}

#[sqlx::test]
async fn lists_at_most_500_members_and_reports_truncation(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Großchor").await;
    let caller = member(&frame, &pool, team, Some("A")).await;
    sqlx::query(
        "WITH new_people AS (INSERT INTO person (kind, display_name) \
             SELECT 'person', 'P' || n FROM generate_series(1, 500) n RETURNING id) \
         INSERT INTO membership (person_id, team_id) SELECT id, $1 FROM new_people",
    )
    .bind(team)
    .execute(&pool)
    .await
    .unwrap();

    let listed = members(&frame, &caller, team).await.unwrap();

    assert_eq!(listed["members"].as_array().unwrap().len(), 500);
    assert_eq!(listed["truncated"], true);
}

#[sqlx::test]
async fn listing_writes_neither_history_nor_events(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;

    members(&frame, &anna, team).await.unwrap();

    assert_no_history_or_events(&pool).await;
}

async fn assert_no_history_or_events(pool: &PgPool) {
    for sql in [
        "SELECT count(*) FROM history",
        "SELECT count(*) FROM outbox",
    ] {
        let count: i64 = sqlx::query_scalar(sql).fetch_one(pool).await.unwrap();
        assert_eq!(count, 0, "{sql}");
    }
}

async fn remove(
    frame: &Frame,
    caller: &Principal,
    team: Uuid,
    person: &Principal,
) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "team.remove_member",
        json!({ "team_id": team, "person_id": person.id().uuid() }),
    )
    .await
}

async fn leave(frame: &Frame, caller: &Principal, team: Uuid) -> Result<Value, Value> {
    call(frame, caller, "team.leave", json!({ "team_id": team })).await
}

async fn member_count(pool: &PgPool, team: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM membership WHERE team_id = $1")
        .bind(team)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn rejected(error: &Value, reason: &str) {
    assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
    assert_eq!(error["params"]["field"], "person");
    assert_eq!(error["params"]["reason"], reason);
}

#[sqlx::test]
async fn a_member_removes_another_with_history_and_event(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let ben = member(&frame, &pool, team, Some("Ben")).await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &anna,
            "team.remove_member",
            json!({ "team_id": team, "person_id": ben.id().uuid() }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    assert_eq!(
        outcome.result,
        json!({ "team_id": team, "person_id": ben.id().uuid() })
    );
    let listed = members(&frame, &anna, team).await.unwrap();
    assert_eq!(listed["members"].as_array().unwrap().len(), 1);
    let history: (Uuid, String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id, correlation_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            anna.id().uuid(),
            "team.member_remove".to_owned(),
            "team".to_owned(),
            team,
            correlation_id
        )
    );
    let event: (String, Value) = sqlx::query_as("SELECT event, payload FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(event.0, "team.member_removed");
    assert_eq!(
        event.1,
        json!({
            "team_id": team,
            "person_id": ben.id().uuid(),
            "removed_by": anna.id().uuid(),
        })
    );
}

#[sqlx::test]
async fn the_removed_person_no_longer_sees_the_team(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let ben = member(&frame, &pool, team, Some("Ben")).await;

    remove(&frame, &anna, team, &ben).await.unwrap();

    not_found(&members(&frame, &ben, team).await.unwrap_err());
    let teams = call(&frame, &ben, "team.list", json!({})).await.unwrap();
    assert_eq!(teams["teams"], json!([]));
    not_found(&remove(&frame, &ben, team, &anna).await.unwrap_err());
}

#[sqlx::test]
async fn answers_of_the_removed_person_stay_but_no_longer_count(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let ben = member(&frame, &pool, team, Some("Ben")).await;
    let starts_at = Timestamp::from_second(Timestamp::now().as_second() + 3600).unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let appointment = insert_appointment(
        &mut conn,
        &NewAppointment {
            team_id: TeamId::new(team),
            kind: AppointmentKind::Meeting,
            title: "Probe".to_owned(),
            description: String::new(),
            location: String::new(),
            starts_at,
            ends_at: Some(Timestamp::from_second(starts_at.as_second() + 3600).unwrap()),
            time_zone: "Europe/Berlin".to_owned(),
        },
    )
    .await
    .unwrap()
    .id;
    upsert_response(&mut conn, appointment, ben.id(), ResponseStatus::Accepted)
        .await
        .unwrap();
    drop(conn);
    let summary = |frame: Frame, caller: Principal| async move {
        call(
            &frame,
            &caller,
            "response.summary",
            json!({ "appointment_id": appointment.uuid() }),
        )
        .await
        .unwrap()
    };
    assert_eq!(summary(frame.clone(), anna).await["accepted"]["count"], 1);

    remove(&frame, &anna, team, &ben).await.unwrap();

    let stored: i64 = sqlx::query_scalar("SELECT count(*) FROM response WHERE person_id = $1")
        .bind(ben.id().uuid())
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored, 1);
    let after = summary(frame.clone(), anna).await;
    assert_eq!(after["accepted"]["count"], 0);
    assert_eq!(after["open"]["count"], 1);
}

#[sqlx::test]
async fn a_guest_can_be_removed_and_disappears_from_the_list(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let link = team_link(&pool, team, &anna).await;
    let gast = guest(&frame, &pool, team, link, "Gast").await;

    remove(&frame, &anna, team, &gast).await.unwrap();

    let listed = members(&frame, &anna, team).await.unwrap();
    assert_eq!(listed["members"].as_array().unwrap().len(), 1);
    assert_eq!(member_count(&pool, team).await, 1);
}

#[sqlx::test]
async fn a_guest_with_an_expired_link_can_still_be_removed(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let link = team_link(&pool, team, &anna).await;
    let gast = guest(&frame, &pool, team, link, "Gast").await;
    sqlx::query("UPDATE invite_link SET revoked_at = now() WHERE id = $1")
        .bind(link)
        .execute(&pool)
        .await
        .unwrap();

    remove(&frame, &anna, team, &gast).await.unwrap();

    assert_eq!(member_count(&pool, team).await, 1);
}

#[sqlx::test]
async fn only_people_with_their_own_membership_in_the_team_can_be_removed(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Chor").await;
    let child = new_team(&pool, "Sopran", Some(team)).await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let only_child = member(&frame, &pool, child, Some("Kind")).await;
    let stranger = frame.test_actor(ActorKind::Person).await.unwrap();

    for target in [&only_child, &stranger] {
        rejected(
            &remove(&frame, &anna, team, target).await.unwrap_err(),
            "not_direct",
        );
    }
    let unknown = call(
        &frame,
        &anna,
        "team.remove_member",
        json!({ "team_id": team, "person_id": Uuid::new_v4() }),
    )
    .await
    .unwrap_err();
    rejected(&unknown, "not_direct");

    assert_eq!(member_count(&pool, team).await, 1);
    assert_eq!(member_count(&pool, child).await, 1);
}

#[sqlx::test]
async fn the_last_person_cannot_be_removed_or_leave(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let ben = member(&frame, &pool, team, Some("Ben")).await;
    let link = team_link(&pool, team, &anna).await;
    let gast = guest(&frame, &pool, team, link, "Gast").await;
    remove(&frame, &anna, team, &ben).await.unwrap();

    rejected(
        &remove(&frame, &anna, team, &anna).await.unwrap_err(),
        "last_member",
    );
    rejected(
        &leave(&frame, &anna, team).await.unwrap_err(),
        "last_member",
    );
    // Ein Gast zählt nicht als Ersatz, wohl aber darf er gehen.
    assert_eq!(member_count(&pool, team).await, 2);
    remove(&frame, &anna, team, &gast).await.unwrap();
    rejected(
        &leave(&frame, &anna, team).await.unwrap_err(),
        "last_member",
    );
    assert_eq!(member_count(&pool, team).await, 1);
}

#[sqlx::test]
async fn the_last_person_of_a_team_stays_protected_if_sub_teams_have_members(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Chor").await;
    let child = new_team(&pool, "Sopran", Some(team)).await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    join(&pool, child, &anna).await;
    member(&frame, &pool, child, Some("Kind")).await;

    rejected(
        &leave(&frame, &anna, team).await.unwrap_err(),
        "last_member",
    );

    assert_eq!(member_count(&pool, team).await, 1);
}

#[sqlx::test]
async fn leaving_removes_only_the_own_membership_with_history_and_event(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Chor").await;
    let other = new_team(&pool, "Orchester", None).await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let ben = member(&frame, &pool, team, Some("Ben")).await;
    join(&pool, other, &ben).await;

    let result = leave(&frame, &ben, team).await.unwrap();

    assert_eq!(result, json!({ "team_id": team }));
    not_found(&members(&frame, &ben, team).await.unwrap_err());
    assert_eq!(member_count(&pool, other).await, 1);
    assert_eq!(
        members(&frame, &anna, team).await.unwrap()["members"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let history: (Uuid, String, Uuid) =
        sqlx::query_as("SELECT actor, action, object_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (ben.id().uuid(), "team.member_leave".to_owned(), team)
    );
    let event: (String, Value) = sqlx::query_as("SELECT event, payload FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(event.0, "team.member_left");
    assert_eq!(
        event.1,
        json!({ "team_id": team, "person_id": ben.id().uuid() })
    );
}

#[sqlx::test]
async fn non_members_and_guests_get_not_found_without_changes(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let link = team_link(&pool, team, &anna).await;
    let gast = guest(&frame, &pool, team, link, "Gast").await;
    let stranger = frame.test_actor(ActorKind::Person).await.unwrap();

    for caller in [&stranger, &gast] {
        not_found(&remove(&frame, caller, team, &anna).await.unwrap_err());
        not_found(&leave(&frame, caller, team).await.unwrap_err());
    }
    not_found(
        &call(
            &frame,
            &anna,
            "team.leave",
            json!({ "team_id": Uuid::new_v4() }),
        )
        .await
        .unwrap_err(),
    );

    assert_eq!(member_count(&pool, team).await, 2);
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn a_dry_run_changes_nothing(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let ben = member(&frame, &pool, team, Some("Ben")).await;

    let outcome = frame
        .execute(
            &anna,
            "team.remove_member",
            json!({ "team_id": team, "person_id": ben.id().uuid() }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_eq!(member_count(&pool, team).await, 2);
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn two_members_removing_each_other_never_leave_the_team_empty(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let ben = member(&frame, &pool, team, Some("Ben")).await;

    let (first, second) = tokio::join!(
        remove(&frame, &anna, team, &ben),
        remove(&frame, &ben, team, &anna),
    );

    // Ohne Sperre sehen beide eine zweite Person und löschen beide.
    assert_eq!(
        [first.is_ok(), second.is_ok()]
            .into_iter()
            .filter(|ok| *ok)
            .count(),
        1,
        "{first:?} {second:?}"
    );
    assert_eq!(member_count(&pool, team).await, 1);
}

#[sqlx::test]
async fn two_members_leaving_at_once_never_leave_the_team_empty(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let ben = member(&frame, &pool, team, Some("Ben")).await;

    let (first, second) = tokio::join!(leave(&frame, &anna, team), leave(&frame, &ben, team));

    assert_eq!(
        [first.is_ok(), second.is_ok()]
            .into_iter()
            .filter(|ok| *ok)
            .count(),
        1,
        "{first:?} {second:?}"
    );
    assert_eq!(member_count(&pool, team).await, 1);
}

#[sqlx::test]
async fn a_caller_removed_while_waiting_for_the_lock_is_turned_away(pool: PgPool) {
    let Fixture { frame, team } = fixture(&pool, "Jugendchor").await;
    member(&frame, &pool, team, Some("Anna")).await;
    let ben = member(&frame, &pool, team, Some("Ben")).await;
    let cora = member(&frame, &pool, team, Some("Cora")).await;

    // Die Testtransaktion hält die Sperre des Teams, Ben wartet darauf und wird währenddessen entfernt.
    let mut holding = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM team WHERE id = $1 FOR UPDATE")
        .bind(team)
        .execute(&mut *holding)
        .await
        .unwrap();
    let waiting = tokio::spawn({
        let frame = frame.clone();
        async move { remove(&frame, &ben, team, &cora).await }
    });
    wait_until_statements_wait_for_a_lock(&pool, 1).await;
    sqlx::query("DELETE FROM membership WHERE person_id = $1")
        .bind(ben.id().uuid())
        .execute(&mut *holding)
        .await
        .unwrap();
    holding.commit().await.unwrap();

    not_found(&waiting.await.unwrap().unwrap_err());
    assert_eq!(member_count(&pool, team).await, 2);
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
    for name in ["team.members", "team.remove_member", "team.leave"] {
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
