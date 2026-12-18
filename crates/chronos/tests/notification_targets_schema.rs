//! Schema der Zustellziele (#328) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;
use uuid::Uuid;

const FOREIGN_KEY_VIOLATION: &str = "23503";
const UNIQUE_VIOLATION: &str = "23505";
const CHECK_VIOLATION: &str = "23514";

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned())
}

async fn person(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn subscribe(pool: &PgPool, person: Uuid, endpoint: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO push_subscription (person, endpoint, p256dh, auth) VALUES ($1, $2, 'k', 'a')",
    )
    .bind(person)
    .bind(endpoint)
    .execute(pool)
    .await
    .map(|_| ())
}

async fn set_email(
    pool: &PgPool,
    person: Uuid,
    email: Option<&str>,
    confirmed: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE person SET notify_email = $2, \
         notify_email_confirmed_at = CASE WHEN $3 THEN now() END WHERE id = $1",
    )
    .bind(person)
    .bind(email)
    .bind(confirmed)
    .execute(pool)
    .await
    .map(|_| ())
}

#[sqlx::test]
async fn a_new_person_has_no_address_and_no_confirmation(pool: PgPool) {
    let person = person(&pool).await;

    let row: (Option<String>, bool) = sqlx::query_as(
        "SELECT notify_email, notify_email_confirmed_at IS NULL FROM person WHERE id = $1",
    )
    .bind(person)
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(row.0, None);
    assert!(row.1);
}

#[sqlx::test]
async fn a_confirmation_needs_an_address(pool: PgPool) {
    let person = person(&pool).await;

    let without = sqlx::query("UPDATE person SET notify_email_confirmed_at = now() WHERE id = $1")
        .bind(person)
        .execute(&pool)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&without).as_deref(), Some(CHECK_VIOLATION));

    set_email(&pool, person, Some("a@example.org"), true)
        .await
        .unwrap();
}

#[sqlx::test]
async fn the_address_has_at_most_254_characters(pool: PgPool) {
    let person = person(&pool).await;
    let longest = format!("{}@x.org", "a".repeat(254 - 6));
    let too_long = format!("{longest}x");

    set_email(&pool, person, Some(&longest), false)
        .await
        .unwrap();
    let error = set_email(&pool, person, Some(&too_long), false)
        .await
        .unwrap_err();
    let empty = set_email(&pool, person, Some(""), false).await.unwrap_err();

    assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
    assert_eq!(sqlstate(&empty).as_deref(), Some(CHECK_VIOLATION));
}

#[sqlx::test]
async fn a_subscription_needs_an_existing_person(pool: PgPool) {
    let error = subscribe(&pool, Uuid::new_v4(), "https://push.example/1")
        .await
        .unwrap_err();

    assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
}

#[sqlx::test]
async fn an_endpoint_exists_once_across_persons(pool: PgPool) {
    let (a, b) = (person(&pool).await, person(&pool).await);
    subscribe(&pool, a, "https://push.example/1").await.unwrap();

    let error = subscribe(&pool, b, "https://push.example/1")
        .await
        .unwrap_err();

    assert_eq!(sqlstate(&error).as_deref(), Some(UNIQUE_VIOLATION));
}

#[sqlx::test]
async fn an_endpoint_must_be_https(pool: PgPool) {
    let person = person(&pool).await;

    for endpoint in ["http://push.example/1", "push.example", ""] {
        let error = subscribe(&pool, person, endpoint).await.unwrap_err();
        assert_eq!(
            sqlstate(&error).as_deref(),
            Some(CHECK_VIOLATION),
            "{endpoint}"
        );
    }
}
