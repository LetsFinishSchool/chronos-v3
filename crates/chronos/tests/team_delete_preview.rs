//! Operation `team.delete_preview` (#194) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain::teams::{self, TeamId};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn insert_team(pool: &PgPool, name: &str, parent: Option<TeamId>) -> TeamId {
    let id: Uuid =
        sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
            .bind(name)
            .bind(parent.map(TeamId::uuid))
            .fetch_one(pool)
            .await
            .unwrap();
    TeamId::new(id)
}

async fn join(pool: &PgPool, team: TeamId, member: &Principal) {
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, team, member.id())
        .await
        .unwrap();
}

async fn preview(frame: &Frame, caller: &Principal, team: TeamId) -> Result<Value, Value> {
    frame
        .execute(
            caller,
            "team.delete_preview",
            json!({ "team_id": team }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn history_and_outbox_rows(pool: &PgPool) -> (i64, i64) {
    let history = sqlx::query_scalar("SELECT count(*) FROM history")
        .fetch_one(pool)
        .await
        .unwrap();
    let outbox = sqlx::query_scalar("SELECT count(*) FROM outbox")
        .fetch_one(pool)
        .await
        .unwrap();
    (history, outbox)
}

#[sqlx::test]
async fn team_without_sub_teams_counts_zero(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = insert_team(&pool, "Chor", None).await;
    join(&pool, team, &member).await;

    assert_eq!(
        preview(&frame, &member, team).await.unwrap(),
        json!({ "id": team, "name": "Chor", "sub_teams": 0, "appointments": 0 })
    );
}

#[sqlx::test]
async fn root_with_two_levels_below_counts_all_of_them_but_not_itself(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = insert_team(&pool, "Verein", None).await;
    let choir = insert_team(&pool, "Chor", Some(club)).await;
    let band = insert_team(&pool, "Band", Some(club)).await;
    insert_team(&pool, "Sopran", Some(choir)).await;
    insert_team(&pool, "Alt", Some(choir)).await;
    insert_team(&pool, "Schlagzeug", Some(band)).await;
    insert_team(&pool, "Fremd", None).await;
    join(&pool, club, &member).await;

    let result = preview(&frame, &member, club).await.unwrap();

    assert_eq!(result["sub_teams"], 5);
    assert_eq!(result["name"], "Verein");
}

async fn add_appointment(pool: &PgPool, team: TeamId, status: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone, status) \
         VALUES ($1, 'meeting', 'Probe', now() + interval '1 day', now() + interval '2 days', \
                 'Europe/Berlin', $2) RETURNING id",
    )
    .bind(team.uuid())
    .bind(status)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test]
async fn counts_living_appointments_of_the_team_and_its_sub_teams_only(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = insert_team(&pool, "Verein", None).await;
    let choir = insert_team(&pool, "Chor", Some(club)).await;
    let soprano = insert_team(&pool, "Sopran", Some(choir)).await;
    let band = insert_team(&pool, "Band", Some(club)).await;
    let other = insert_team(&pool, "Fremd", None).await;
    let gone = insert_team(&pool, "Weg", Some(choir)).await;
    join(&pool, choir, &member).await;
    join(&pool, club, &member).await;
    add_appointment(&pool, choir, "planned").await;
    add_appointment(&pool, choir, "cancelled").await;
    add_appointment(&pool, soprano, "planned").await;
    add_appointment(&pool, band, "planned").await;
    add_appointment(&pool, other, "planned").await;
    add_appointment(&pool, gone, "planned").await;
    let deleted = add_appointment(&pool, choir, "planned").await;
    sqlx::query(
        "UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() \
         WHERE id = $1",
    )
    .bind(deleted)
    .execute(&pool)
    .await
    .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    teams::delete_team_tree(&mut conn, gone).await.unwrap();
    drop(conn);

    let of_choir = preview(&frame, &member, choir).await.unwrap();
    let of_club = preview(&frame, &member, club).await.unwrap();

    assert_eq!(of_choir["appointments"], 3, "choir: two own, one in Sopran");
    assert_eq!(of_choir["sub_teams"], 1);
    assert_eq!(of_club["appointments"], 4, "not the sibling team Fremd");
}

#[sqlx::test]
async fn member_of_only_a_sub_team_sees_only_its_appointments(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = insert_team(&pool, "Verein", None).await;
    let choir = insert_team(&pool, "Chor", Some(club)).await;
    let soprano = insert_team(&pool, "Sopran", Some(choir)).await;
    join(&pool, soprano, &member).await;
    add_appointment(&pool, club, "planned").await;
    add_appointment(&pool, choir, "planned").await;
    add_appointment(&pool, soprano, "planned").await;

    assert_eq!(
        preview(&frame, &member, soprano).await.unwrap()["appointments"],
        1
    );
    assert_eq!(
        preview(&frame, &member, choir).await.unwrap()["appointments"],
        2
    );
}

#[sqlx::test]
async fn deleted_branch_is_not_counted(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = insert_team(&pool, "Verein", None).await;
    let choir = insert_team(&pool, "Chor", Some(club)).await;
    insert_team(&pool, "Sopran", Some(choir)).await;
    insert_team(&pool, "Band", Some(club)).await;
    join(&pool, club, &member).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::delete_team_tree(&mut conn, choir).await.unwrap();

    let result = preview(&frame, &member, club).await.unwrap();

    assert_eq!(result["sub_teams"], 1);
}

#[sqlx::test]
async fn member_of_only_a_sub_team_may_preview_the_parent(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = insert_team(&pool, "Verein", None).await;
    let choir = insert_team(&pool, "Chor", Some(club)).await;
    let soprano = insert_team(&pool, "Sopran", Some(choir)).await;
    join(&pool, soprano, &member).await;

    assert_eq!(
        preview(&frame, &member, club).await.unwrap(),
        json!({ "id": club, "name": "Verein", "sub_teams": 2, "appointments": 0 })
    );
    assert_eq!(
        preview(&frame, &member, soprano).await.unwrap()["sub_teams"],
        0
    );
}

#[sqlx::test]
async fn member_of_a_sub_team_may_not_preview_its_sibling(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = insert_team(&pool, "Verein", None).await;
    let choir = insert_team(&pool, "Chor", Some(club)).await;
    let band = insert_team(&pool, "Band", Some(club)).await;
    join(&pool, choir, &member).await;

    assert!(preview(&frame, &member, choir).await.is_ok());
    let error = preview(&frame, &member, band).await.unwrap_err();
    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
}

#[sqlx::test]
async fn non_member_unknown_and_deleted_teams_look_the_same(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let stranger = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = insert_team(&pool, "Chor", None).await;
    let gone = insert_team(&pool, "Weg", None).await;
    join(&pool, team, &member).await;
    join(&pool, gone, &member).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::delete_team_tree(&mut conn, gone).await.unwrap();

    let foreign = preview(&frame, &stranger, team).await.unwrap_err();
    let unknown = preview(&frame, &stranger, TeamId::new(Uuid::new_v4()))
        .await
        .unwrap_err();
    let deleted = preview(&frame, &member, gone).await.unwrap_err();

    assert_eq!(foreign["code"], ErrorCode::NotFound.as_str());
    assert_eq!(unknown, foreign);
    assert_eq!(deleted, foreign);
}

#[sqlx::test]
async fn guest_is_rejected_by_the_scope_even_as_member(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let team = insert_team(&pool, "Chor", None).await;
    join(&pool, team, &guest).await;

    let error = preview(&frame, &guest, team).await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
}

#[sqlx::test]
async fn previewing_writes_neither_history_nor_outbox(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = insert_team(&pool, "Verein", None).await;
    insert_team(&pool, "Chor", Some(club)).await;
    join(&pool, club, &member).await;

    let outcome = frame
        .execute(
            &member,
            "team.delete_preview",
            json!({ "team_id": club }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.changes.is_empty());
    assert!(outcome.events.is_empty());
    assert_eq!(history_and_outbox_rows(&pool).await, (0, 0));
    let deleted: i64 = sqlx::query_scalar("SELECT count(*) FROM team WHERE deleted_at IS NOT NULL")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(deleted, 0);
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let operation = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "team.delete_preview")
        .unwrap();
    insta::assert_json_snapshot!(operation);
}
