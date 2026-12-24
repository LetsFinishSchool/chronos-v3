//! Operation `team.list` (#95) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
use chronos_domain::teams;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn join_new_team(pool: &PgPool, name: &str, member: &Principal) -> Uuid {
    let mut conn = pool.acquire().await.unwrap();
    let team = teams::create_team(&mut conn, name, None).await.unwrap();
    teams::add_member(&mut conn, team.id, member.id())
        .await
        .unwrap();
    team.id.uuid()
}

/// Bindet den Test-Gast an einen frischen, gültigen Team-Link: Die Mitgliedschaft eines Gastes
/// zählt nur, solange sein Link gilt (#447). Gibt die Kennung des Links zurück.
async fn bind_to_valid_link(pool: &PgPool, guest: &Principal) -> Uuid {
    let creator: Uuid =
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap();
    let team: Uuid =
        sqlx::query_scalar("INSERT INTO team (name) VALUES ('Einladung') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap();
    let link: Uuid = sqlx::query_scalar(
        "INSERT INTO invite_link (kind, team_id, token_hash, created_by, expires_at) \
         VALUES ('team', $1, sha256(gen_random_uuid()::text::bytea), $2, now() + interval '30 days') \
         RETURNING id",
    )
    .bind(team)
    .bind(creator)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO guest (person_id, link_id, session_hash, return_hash) \
         VALUES ($1, $2, sha256(gen_random_uuid()::text::bytea), sha256(gen_random_uuid()::text::bytea))",
    )
    .bind(guest.id().uuid())
    .bind(link)
    .execute(pool)
    .await
    .unwrap();
    link
}

async fn list(frame: &Frame, caller: &Principal) -> Value {
    let outcome = frame
        .execute(caller, "team.list", json!({}), Uuid::new_v4(), Run::Apply)
        .await
        .unwrap();
    outcome.result
}

fn entry(id: Uuid, name: &str, parent: Option<Uuid>, member: bool) -> Value {
    json!({ "id": id, "name": name, "parent_team_id": parent, "member": member })
}

fn root(id: Uuid, name: &str, member: bool) -> Value {
    entry(id, name, None, member)
}

/// Die Liste ist ein vollständiger Wald: Jedes Elternteil steht in der Liste, und zwar vor
/// seinen Kindern, und jede Kennung kommt einmal vor.
fn assert_complete_forest(listed: &Value) {
    let mut seen = std::collections::HashSet::new();
    for team in listed["teams"].as_array().unwrap() {
        if let Some(parent) = team["parent_team_id"].as_str() {
            assert!(
                seen.contains(parent),
                "parent {parent} missing or after child"
            );
        }
        assert!(seen.insert(team["id"].as_str().unwrap()), "duplicate team");
    }
}

async fn child_team(pool: &PgPool, name: &str, parent: Uuid) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn delete_tree(pool: &PgPool, team: Uuid) {
    let mut conn = pool.acquire().await.unwrap();
    teams::delete_team_tree(&mut conn, teams::TeamId::new(team))
        .await
        .unwrap();
}

#[sqlx::test]
async fn person_without_membership_gets_an_empty_list(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    join_new_team(&pool, "Fremd", &other).await;

    assert_eq!(list(&frame, &person).await, json!({ "teams": [] }));
}

#[sqlx::test]
async fn person_sees_own_teams_sorted_by_name_and_not_those_of_others(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let chor = join_new_team(&pool, "Chor", &person).await;
    let band = join_new_team(&pool, "Band", &person).await;
    let shared = join_new_team(&pool, "Gemeinsam", &person).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, teams::TeamId::new(shared), other.id())
        .await
        .unwrap();
    join_new_team(&pool, "Fremd", &other).await;

    assert_eq!(
        list(&frame, &person).await,
        json!({ "teams": [
            root(band, "Band", true),
            root(chor, "Chor", true),
            root(shared, "Gemeinsam", true),
        ] })
    );
    let others = list(&frame, &other).await;
    let names: Vec<_> = others["teams"]
        .as_array()
        .unwrap()
        .iter()
        .map(|team| team["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Fremd", "Gemeinsam"]);
}

#[sqlx::test]
async fn guest_gets_only_the_team_it_is_invited_to(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    bind_to_valid_link(&pool, &guest).await;
    let invited = join_new_team(&pool, "Chor", &guest).await;
    join_new_team(&pool, "Band", &member).await;

    assert_eq!(
        list(&frame, &guest).await,
        json!({ "teams": [root(invited, "Chor", true)] })
    );
}

async fn join_child_team(pool: &PgPool, name: &str, parent: Uuid, member: &Principal) -> Uuid {
    let team: Uuid =
        sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
            .bind(name)
            .bind(parent)
            .fetch_one(pool)
            .await
            .unwrap();
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(member.id().uuid())
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
    team
}

#[sqlx::test]
async fn member_of_a_root_sees_all_levels_below_in_depth_first_order(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = join_new_team(&pool, "Verein", &person).await;
    // Angelegt in umgekehrter Reihenfolge, damit die Sortierung sichtbar wird.
    let orchestra = child_team(&pool, "Orchester", club).await;
    let choir = child_team(&pool, "Chor", club).await;
    let old = child_team(&pool, "Alt", choir).await;
    let soprano = child_team(&pool, "Sopran", choir).await;
    let violins = child_team(&pool, "Geigen", orchestra).await;
    let solo = child_team(&pool, "Solo", soprano).await;
    join_new_team(&pool, "Fremd", &other).await;

    let listed = list(&frame, &person).await;

    assert_eq!(
        listed,
        json!({ "teams": [
            root(club, "Verein", true),
            entry(choir, "Chor", Some(club), false),
            entry(old, "Alt", Some(choir), false),
            entry(soprano, "Sopran", Some(choir), false),
            entry(solo, "Solo", Some(soprano), false),
            entry(orchestra, "Orchester", Some(club), false),
            entry(violins, "Geigen", Some(orchestra), false),
        ] })
    );
    assert_complete_forest(&listed);
}

#[sqlx::test]
async fn member_of_a_sub_team_sees_parents_as_members_and_all_sub_teams_of_them(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = join_new_team(&pool, "Verein", &other).await;
    let choir = join_child_team(&pool, "Chor", club, &other).await;
    let soprano = join_child_team(&pool, "Sopran", choir, &person).await;
    let solo = child_team(&pool, "Solo", soprano).await;
    // Geschwister auf jeder Ebene, ohne Mitgliedschaft der Person, samt Unterbaum.
    let orchestra = child_team(&pool, "Orchester", club).await;
    let violins = child_team(&pool, "Geigen", orchestra).await;
    let alto = child_team(&pool, "Alt", choir).await;
    // Andere Wurzel der anderen Person.
    let stranger = join_new_team(&pool, "Fremd", &other).await;
    child_team(&pool, "Fremd-Kind", stranger).await;

    let listed = list(&frame, &person).await;

    assert_eq!(
        listed,
        json!({ "teams": [
            root(club, "Verein", true),
            entry(choir, "Chor", Some(club), true),
            entry(alto, "Alt", Some(choir), false),
            entry(soprano, "Sopran", Some(choir), true),
            entry(solo, "Solo", Some(soprano), false),
            entry(orchestra, "Orchester", Some(club), false),
            entry(violins, "Geigen", Some(orchestra), false),
        ] })
    );
    assert_complete_forest(&listed);
}

#[sqlx::test]
async fn teams_reachable_by_several_paths_appear_once_with_their_own_flag(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    // Mitglied der Wurzel und zweier Unter-Teams, eines davon eine Ebene tiefer.
    let club = join_new_team(&pool, "Verein", &person).await;
    let choir = join_child_team(&pool, "Chor", club, &person).await;
    let orchestra = join_child_team(&pool, "Orchester", club, &person).await;
    let soprano = join_child_team(&pool, "Sopran", choir, &person).await;
    let alto = child_team(&pool, "Alt", choir).await;
    let violins = child_team(&pool, "Geigen", orchestra).await;

    let listed = list(&frame, &person).await;

    assert_eq!(
        listed,
        json!({ "teams": [
            root(club, "Verein", true),
            entry(choir, "Chor", Some(club), true),
            entry(alto, "Alt", Some(choir), false),
            entry(soprano, "Sopran", Some(choir), true),
            entry(orchestra, "Orchester", Some(club), true),
            entry(violins, "Geigen", Some(orchestra), false),
        ] })
    );
    assert_complete_forest(&listed);
}

#[sqlx::test]
async fn several_roots_are_sorted_by_name_then_id_and_each_followed_by_its_branch(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let twin_a = join_new_team(&pool, "Chor", &person).await;
    let twin_b = join_new_team(&pool, "Chor", &person).await;
    let (first, second) = if twin_a < twin_b {
        (twin_a, twin_b)
    } else {
        (twin_b, twin_a)
    };
    let band = join_new_team(&pool, "Band", &person).await;
    let drums = child_team(&pool, "Schlagzeug", band).await;
    let child_of_second = child_team(&pool, "Kinder", second).await;

    assert_eq!(
        list(&frame, &person).await,
        json!({ "teams": [
            root(band, "Band", true),
            entry(drums, "Schlagzeug", Some(band), false),
            root(first, "Chor", true),
            root(second, "Chor", true),
            entry(child_of_second, "Kinder", Some(second), false),
        ] })
    );
}

#[sqlx::test]
async fn deep_trees_are_listed_completely(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let top = join_new_team(&pool, "Ebene 0", &person).await;
    let mut parent = top;
    let mut expected = vec![root(top, "Ebene 0", true)];
    for level in 1..=12 {
        let name = format!("Ebene {level}");
        let id = child_team(&pool, &name, parent).await;
        expected.push(entry(id, &name, Some(parent), false));
        parent = id;
    }

    assert_eq!(list(&frame, &person).await, json!({ "teams": expected }));
}

#[sqlx::test]
async fn deleted_branches_are_missing_with_their_sub_teams(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = join_new_team(&pool, "Verein", &person).await;
    let choir = child_team(&pool, "Chor", club).await;
    child_team(&pool, "Sopran", choir).await;
    let orchestra = child_team(&pool, "Orchester", club).await;
    delete_tree(&pool, choir).await;

    assert_eq!(
        list(&frame, &person).await,
        json!({ "teams": [
            root(club, "Verein", true),
            entry(orchestra, "Orchester", Some(club), false),
        ] })
    );
}

#[sqlx::test]
async fn membership_in_a_deleted_sub_team_shows_nothing_of_it(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = join_new_team(&pool, "Verein", &other).await;
    let choir = join_child_team(&pool, "Chor", club, &person).await;
    delete_tree(&pool, choir).await;

    assert_eq!(list(&frame, &person).await, json!({ "teams": [] }));
}

#[sqlx::test]
async fn deleted_root_with_living_member_sub_team_never_points_outside(pool: PgPool) {
    // Wird nur ein Teil des Baums gelöscht, darf das lebende Unter-Team nicht auf das
    // gelöschte Elternteil zeigen; es wird zur Wurzel der Antwort.
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = child_team(
        &pool,
        "Verein",
        join_new_team(&pool, "Alles", &person).await,
    )
    .await;
    let choir = join_child_team(&pool, "Chor", club, &person).await;
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(club)
    .execute(&pool)
    .await
    .unwrap();

    let listed = list(&frame, &person).await;

    assert_complete_forest(&listed);
    assert!(
        listed["teams"]
            .as_array()
            .unwrap()
            .iter()
            .all(|team| team["id"] != json!(club))
    );
    let choir_entry = listed["teams"]
        .as_array()
        .unwrap()
        .iter()
        .find(|team| team["id"] == json!(choir))
        .expect("living sub-team of a deleted parent stays visible to its member");
    assert_eq!(choir_entry["parent_team_id"], Value::Null);
}

#[sqlx::test]
async fn guest_in_a_sub_team_sees_only_that_team(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    bind_to_valid_link(&pool, &guest).await;
    let club = join_new_team(&pool, "Verein", &member).await;
    let choir = join_child_team(&pool, "Chor", club, &guest).await;

    assert_eq!(
        list(&frame, &guest).await,
        json!({ "teams": [root(choir, "Chor", true)] })
    );
}

#[sqlx::test]
async fn guest_sees_neither_sub_teams_nor_a_tree_even_with_two_related_teams(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    bind_to_valid_link(&pool, &guest).await;
    let club = join_new_team(&pool, "Verein", &member).await;
    child_team(&pool, "Orchester", club).await;
    let choir = join_child_team(&pool, "Chor", club, &guest).await;
    teams::add_member(
        &mut pool.acquire().await.unwrap(),
        teams::TeamId::new(club),
        guest.id(),
    )
    .await
    .unwrap();
    child_team(&pool, "Sopran", choir).await;

    assert_eq!(
        list(&frame, &guest).await,
        json!({ "teams": [root(choir, "Chor", true), root(club, "Verein", true)] })
    );
}

#[sqlx::test]
async fn guest_with_a_revoked_or_expired_link_gets_an_empty_list(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let link = bind_to_valid_link(&pool, &guest).await;
    join_new_team(&pool, "Chor", &guest).await;
    assert_eq!(
        list(&frame, &guest).await["teams"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    sqlx::query("UPDATE invite_link SET revoked_at = now() WHERE id = $1")
        .bind(link)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(list(&frame, &guest).await, json!({ "teams": [] }));

    sqlx::query("UPDATE invite_link SET revoked_at = NULL, expires_at = now() - interval '1 second' WHERE id = $1")
        .bind(link)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(list(&frame, &guest).await, json!({ "teams": [] }));
}

#[sqlx::test]
async fn guest_without_a_link_has_no_teams_even_with_a_membership_row(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    join_new_team(&pool, "Chor", &guest).await;

    assert_eq!(list(&frame, &guest).await, json!({ "teams": [] }));
}

#[sqlx::test]
async fn guest_without_invitation_gets_an_empty_list(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    join_new_team(&pool, "Band", &member).await;

    assert_eq!(list(&frame, &guest).await, json!({ "teams": [] }));
}

#[sqlx::test]
async fn reading_writes_neither_history_nor_outbox(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    join_new_team(&pool, "Chor", &person).await;

    let outcome = frame
        .execute(&person, "team.list", json!({}), Uuid::new_v4(), Run::Apply)
        .await
        .unwrap();

    assert!(outcome.changes.is_empty());
    assert!(outcome.events.is_empty());
    let history: i64 = sqlx::query_scalar("SELECT count(*) FROM history")
        .fetch_one(&pool)
        .await
        .unwrap();
    let outbox: i64 = sqlx::query_scalar("SELECT count(*) FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!((history, outbox), (0, 0));
}

#[sqlx::test]
async fn a_parameter_naming_another_person_does_not_widen_the_result(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    join_new_team(&pool, "Fremd", &other).await;

    let outcome = frame
        .execute(
            &person,
            "team.list",
            json!({ "person": other.id().uuid() }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap();

    assert_eq!(outcome.result, json!({ "teams": [] }));
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let list = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "team.list")
        .unwrap();
    insta::assert_json_snapshot!(list);
}
