//! Operation `team.list` (#95) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
use chronos_domain::teams;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn join_new_team(pool: &PgPool, name: &str, member: &Principal) -> Uuid {
    let mut conn = pool.acquire().await.unwrap();
    let team = teams::create_team(&mut conn, name).await.unwrap();
    teams::add_member(&mut conn, team.id, member.id())
        .await
        .unwrap();
    team.id.uuid()
}

async fn list(frame: &Frame, caller: &Principal) -> Value {
    let outcome = frame
        .execute(caller, "team.list", json!({}), Uuid::new_v4(), Run::Apply)
        .await
        .unwrap();
    outcome.result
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
            { "id": band, "name": "Band" },
            { "id": chor, "name": "Chor" },
            { "id": shared, "name": "Gemeinsam" },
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
    let invited = join_new_team(&pool, "Chor", &guest).await;
    join_new_team(&pool, "Band", &member).await;

    assert_eq!(
        list(&frame, &guest).await,
        json!({ "teams": [{ "id": invited, "name": "Chor" }] })
    );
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
