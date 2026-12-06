//! Abfragen des Fachbereichs „Teams und Mitglieder“ (#92) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::PersonId;
use chronos_domain::teams::{self, TeamId};
use sqlx::PgPool;
use uuid::Uuid;

async fn insert_person(pool: &PgPool) -> PersonId {
    let id: Uuid = sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    PersonId::new(id)
}

#[sqlx::test]
async fn creates_and_finds_team(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let team = teams::create_team(&mut conn, "Jugendchor").await.unwrap();
    assert_eq!(team.name, "Jugendchor");
    assert_eq!(team.parent_team_id, None);
    assert_eq!(
        teams::find_team(&mut conn, team.id).await.unwrap(),
        Some(team)
    );
}

#[sqlx::test]
async fn finds_no_unknown_team(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let unknown = TeamId::new(Uuid::new_v4());
    assert_eq!(teams::find_team(&mut conn, unknown).await.unwrap(), None);
}

#[sqlx::test]
async fn adds_member_once(pool: PgPool) {
    let person = insert_person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let team = teams::create_team(&mut conn, "Jugendchor").await.unwrap();

    assert!(teams::add_member(&mut conn, team.id, person).await.unwrap());
    assert!(!teams::add_member(&mut conn, team.id, person).await.unwrap());
    assert_eq!(
        teams::members_of(&mut conn, team.id).await.unwrap(),
        vec![person]
    );
}

#[sqlx::test]
async fn rejects_team_name_outside_the_limits(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    assert!(teams::create_team(&mut conn, "").await.is_err());
    let too_long = "x".repeat(teams::TEAM_NAME_MAX_CHARS + 1);
    assert!(teams::create_team(&mut conn, &too_long).await.is_err());
    let longest = "x".repeat(teams::TEAM_NAME_MAX_CHARS);
    assert!(teams::create_team(&mut conn, &longest).await.is_ok());
}

#[sqlx::test]
async fn lists_only_the_teams_of_the_person_sorted_by_name(pool: PgPool) {
    let person = insert_person(&pool).await;
    let stranger = insert_person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let chor = teams::create_team(&mut conn, "Chor").await.unwrap();
    let band = teams::create_team(&mut conn, "Band").await.unwrap();
    let foreign = teams::create_team(&mut conn, "Fremd").await.unwrap();
    teams::add_member(&mut conn, chor.id, person).await.unwrap();
    teams::add_member(&mut conn, band.id, person).await.unwrap();
    teams::add_member(&mut conn, foreign.id, stranger)
        .await
        .unwrap();

    assert_eq!(
        teams::teams_of(&mut conn, person).await.unwrap(),
        vec![band, chor]
    );
}

#[sqlx::test]
async fn lists_nothing_without_membership(pool: PgPool) {
    let person = insert_person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::create_team(&mut conn, "Chor").await.unwrap();

    assert!(teams::teams_of(&mut conn, person).await.unwrap().is_empty());
}
