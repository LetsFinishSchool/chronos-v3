//! Schema von `response` (#300) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;
use uuid::Uuid;

const FOREIGN_KEY_VIOLATION: &str = "23503";
const UNIQUE_VIOLATION: &str = "23505";
const CHECK_VIOLATION: &str = "23514";

async fn insert_appointment(pool: &PgPool) -> Uuid {
    let team: Uuid =
        sqlx::query_scalar("INSERT INTO team (name) VALUES ('Jugendchor') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap();
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, 'meeting', 'Probe', '2027-03-01T18:00:00Z', '2027-03-01T19:00:00Z', \
                 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn insert_person(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn insert(
    pool: &PgPool,
    appointment: Uuid,
    person: Uuid,
    status: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO response (appointment_id, person_id, status) VALUES ($1, $2, $3) \
         RETURNING id",
    )
    .bind(appointment)
    .bind(person)
    .bind(status)
    .fetch_one(pool)
    .await
}

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned())
}

#[sqlx::test]
async fn accepts_both_statuses_with_defaults(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let first = insert_person(&pool).await;
    let second = insert_person(&pool).await;
    insert(&pool, appointment, first, "accepted").await.unwrap();
    let id = insert(&pool, appointment, second, "declined")
        .await
        .unwrap();

    let (created_equals_updated,): (bool,) =
        sqlx::query_as("SELECT created_at = updated_at FROM response WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(created_equals_updated);
}

#[sqlx::test]
async fn rejects_unknown_status(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let person = insert_person(&pool).await;
    for status in ["open", "tentative", "", "Accepted"] {
        let error = insert(&pool, appointment, person, status)
            .await
            .unwrap_err();
        assert_eq!(
            sqlstate(&error).as_deref(),
            Some(CHECK_VIOLATION),
            "{status}"
        );
        assert!(
            error.to_string().contains("response_status_known"),
            "{error}"
        );
    }
}

#[sqlx::test]
async fn rejects_second_row_for_same_pair(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let person = insert_person(&pool).await;
    insert(&pool, appointment, person, "accepted")
        .await
        .unwrap();
    let error = insert(&pool, appointment, person, "declined")
        .await
        .unwrap_err();
    assert_eq!(
        sqlstate(&error).as_deref(),
        Some(UNIQUE_VIOLATION),
        "{error}"
    );
}

#[sqlx::test]
async fn rejects_unknown_appointment_or_person(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let person = insert_person(&pool).await;
    for (appointment, person) in [(Uuid::new_v4(), person), (appointment, Uuid::new_v4())] {
        let error = insert(&pool, appointment, person, "accepted")
            .await
            .unwrap_err();
        assert_eq!(
            sqlstate(&error).as_deref(),
            Some(FOREIGN_KEY_VIOLATION),
            "{error}"
        );
    }
}
