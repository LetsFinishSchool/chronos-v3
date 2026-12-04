//! Schema von `session` und `person.oidc_subject` (#156) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;

const UNIQUE_VIOLATION: &str = "23505";
const CHECK_VIOLATION: &str = "23514";

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned())
}

async fn insert_person(pool: &PgPool, subject: Option<&str>) -> Result<uuid::Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO person (kind, oidc_subject) VALUES ('person', $1) RETURNING id")
        .bind(subject)
        .fetch_one(pool)
        .await
}

#[sqlx::test]
async fn oidc_subject_is_unique_but_optional(pool: PgPool) {
    insert_person(&pool, Some("kc-1")).await.unwrap();
    let duplicate = insert_person(&pool, Some("kc-1")).await.unwrap_err();
    assert_eq!(sqlstate(&duplicate).as_deref(), Some(UNIQUE_VIOLATION));

    insert_person(&pool, None).await.unwrap();
    insert_person(&pool, None).await.unwrap();

    let empty = insert_person(&pool, Some("")).await.unwrap_err();
    assert_eq!(sqlstate(&empty).as_deref(), Some(CHECK_VIOLATION));
}

#[sqlx::test]
async fn session_hash_must_be_a_sha256_digest(pool: PgPool) {
    let person = insert_person(&pool, None).await.unwrap();
    let insert = |hash: Vec<u8>| {
        let pool = pool.clone();
        async move {
            sqlx::query(
                "INSERT INTO session (token_hash, person_id, refresh_token_ciphertext, \
                 refresh_token_nonce, key_id, created_at, last_seen_at, next_refresh_at) \
                 VALUES ($1, $2, '\\x00', '\\x000000000000000000000000', 'k', now(), now(), now())",
            )
            .bind(hash)
            .bind(person)
            .execute(&pool)
            .await
        }
    };
    let short = insert(vec![0; 31]).await.unwrap_err();
    assert_eq!(sqlstate(&short).as_deref(), Some(CHECK_VIOLATION));
    insert(vec![0; 32]).await.unwrap();
}
