//! Schema von `team` und `membership` (#92) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;
use uuid::Uuid;

const UNIQUE_VIOLATION: &str = "23505";
const CHECK_VIOLATION: &str = "23514";

async fn insert_team(pool: &PgPool, name: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO team (name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(pool)
        .await
}

async fn insert_person(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn add_member(pool: &PgPool, person: Uuid, team: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(person)
        .bind(team)
        .execute(pool)
        .await
        .map(|_| ())
}

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned())
}

#[sqlx::test]
async fn inserts_team_and_membership(pool: PgPool) {
    let team = insert_team(&pool, "Jugendchor").await.unwrap();
    let person = insert_person(&pool).await;
    add_member(&pool, person, team).await.unwrap();

    let members: i64 = sqlx::query_scalar("SELECT count(*) FROM membership WHERE team_id = $1")
        .bind(team)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(members, 1);
}

#[sqlx::test]
async fn parent_team_is_optional(pool: PgPool) {
    let team = insert_team(&pool, "Jugendchor").await.unwrap();
    let parent: Option<Uuid> = sqlx::query_scalar("SELECT parent_team_id FROM team WHERE id = $1")
        .bind(team)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(parent, None);
}

#[sqlx::test]
async fn rejects_duplicate_membership(pool: PgPool) {
    let team = insert_team(&pool, "Jugendchor").await.unwrap();
    let person = insert_person(&pool).await;
    add_member(&pool, person, team).await.unwrap();

    let error = add_member(&pool, person, team).await.unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(UNIQUE_VIOLATION));
}

#[sqlx::test]
async fn rejects_empty_team_name(pool: PgPool) {
    let error = insert_team(&pool, "").await.unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
}

#[sqlx::test]
async fn team_name_limit_counts_characters_not_bytes(pool: PgPool) {
    // 32 Zeichen, jedes zwei Bytes lang: nur eine Zeichenzählung lässt das zu.
    insert_team(&pool, &"ä".repeat(32)).await.unwrap();
    insert_team(&pool, &"a".repeat(32)).await.unwrap();

    let error = insert_team(&pool, &"ä".repeat(33)).await.unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
}
