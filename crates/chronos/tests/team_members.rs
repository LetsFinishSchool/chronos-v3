//! Operationen `team.members`, `team.remove_member` und `team.leave` (#458) über den Rahmen
//! gegen echtes PostgreSQL. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit die Operationen im Verzeichnis stehen.
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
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

#[test]
fn members_operation_schema_snapshot() {
    insta::assert_json_snapshot!(operation_description("team.members"));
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
