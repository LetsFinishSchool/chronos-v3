//! Schema von `guest` (#447) gegen echtes PostgreSQL.
//! Voraussetzung: `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;
use uuid::Uuid;

const FOREIGN_KEY_VIOLATION: &str = "23503";
const UNIQUE_VIOLATION: &str = "23505";
const CHECK_VIOLATION: &str = "23514";

struct Fixture {
    link: Uuid,
}

async fn person(pool: &PgPool, kind: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO person (kind) VALUES ($1) RETURNING id")
        .bind(kind)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn fixture(pool: &PgPool) -> Fixture {
    let team: Uuid =
        sqlx::query_scalar("INSERT INTO team (name) VALUES ('Jugendchor') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap();
    let creator = person(pool, "person").await;
    let link: Uuid = sqlx::query_scalar(
        "INSERT INTO invite_link (kind, team_id, token_hash, created_by, expires_at) \
         VALUES ('team', $1, $2, $3, now() + interval '30 days') RETURNING id",
    )
    .bind(team)
    .bind([1_u8; 32].as_slice())
    .bind(creator)
    .fetch_one(pool)
    .await
    .unwrap();
    Fixture { link }
}

async fn insert(
    pool: &PgPool,
    person: Uuid,
    link: Uuid,
    session: &[u8],
    ret: &[u8],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO guest (person_id, link_id, session_hash, return_hash) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(person)
    .bind(link)
    .bind(session)
    .bind(ret)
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

#[sqlx::test(migrations = "./migrations")]
async fn a_guest_row_stores_link_and_both_hashes(pool: PgPool) {
    let f = fixture(&pool).await;
    let guest = person(&pool, "guest").await;
    insert(&pool, guest, f.link, &[2; 32], &[3; 32])
        .await
        .unwrap();
}

#[sqlx::test(migrations = "./migrations")]
async fn session_and_return_hash_are_unique(pool: PgPool) {
    let f = fixture(&pool).await;
    let first = person(&pool, "guest").await;
    insert(&pool, first, f.link, &[2; 32], &[3; 32])
        .await
        .unwrap();
    let second = person(&pool, "guest").await;
    for (session, ret) in [([2; 32], [4; 32]), ([5; 32], [3; 32])] {
        let error = insert(&pool, second, f.link, &session, &ret)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some(UNIQUE_VIOLATION));
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_person_has_at_most_one_guest_row(pool: PgPool) {
    let f = fixture(&pool).await;
    let guest = person(&pool, "guest").await;
    insert(&pool, guest, f.link, &[2; 32], &[3; 32])
        .await
        .unwrap();
    let error = insert(&pool, guest, f.link, &[4; 32], &[5; 32])
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(UNIQUE_VIOLATION));
}

#[sqlx::test(migrations = "./migrations")]
async fn hashes_must_have_32_bytes(pool: PgPool) {
    let f = fixture(&pool).await;
    let guest = person(&pool, "guest").await;
    for (session, ret) in [(&[2_u8; 31][..], &[3_u8; 32][..]), (&[2; 32], &[3; 33])] {
        let error = insert(&pool, guest, f.link, session, ret)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn person_and_link_must_exist(pool: PgPool) {
    let f = fixture(&pool).await;
    let guest = person(&pool, "guest").await;
    for (person, link) in [(Uuid::new_v4(), f.link), (guest, Uuid::new_v4())] {
        let error = insert(&pool, person, link, &[2; 32], &[3; 32])
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn the_app_role_can_use_the_table(pool: PgPool) {
    let f = fixture(&pool).await;
    let guest = person(&pool, "guest").await;
    insert(&pool, guest, f.link, &[2; 32], &[3; 32])
        .await
        .unwrap();
    let allowed: bool = sqlx::query_scalar(
        "SELECT bool_and(has_table_privilege('chronos_app', 'guest', p)) \
         FROM unnest(ARRAY['SELECT', 'INSERT', 'UPDATE']) AS p",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(allowed);
}
