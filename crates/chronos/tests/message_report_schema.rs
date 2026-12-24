//! Schema von `message_report` (#427) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;
use uuid::Uuid;

const FOREIGN_KEY_VIOLATION: &str = "23503";
const UNIQUE_VIOLATION: &str = "23505";
const CHECK_VIOLATION: &str = "23514";

struct Fixture {
    message: Uuid,
    reporter: Uuid,
}

async fn fixture(pool: &PgPool) -> Fixture {
    let team: Uuid = sqlx::query_scalar("INSERT INTO team (name) VALUES ('Chor') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    let appointment: Uuid = sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, 'meeting', 'Probe', '2027-03-01T18:00:00Z', '2027-03-01T19:00:00Z', \
                 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .fetch_one(pool)
    .await
    .unwrap();
    let author = person(pool).await;
    let message = sqlx::query_scalar(
        "INSERT INTO message (appointment_id, author_id, kind, body) \
         VALUES ($1, $2, 'user', 'Hallo') RETURNING id",
    )
    .bind(appointment)
    .bind(author)
    .fetch_one(pool)
    .await
    .unwrap();
    Fixture {
        message,
        reporter: person(pool).await,
    }
}

async fn person(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn report(
    pool: &PgPool,
    message: Uuid,
    reporter: Uuid,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO message_report (message_id, reporter_id, reason, body_copy) \
         VALUES ($1, $2, $3, 'Hallo')",
    )
    .bind(message)
    .bind(reporter)
    .bind(reason)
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

fn constraint(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|e| e.constraint())
        .map(str::to_owned)
}

#[sqlx::test]
async fn reason_must_have_one_to_500_characters(pool: PgPool) {
    let f = fixture(&pool).await;
    for reason in ["x".repeat(500), "ä".repeat(500), "😀".repeat(500)] {
        let other = person(&pool).await;
        report(&pool, f.message, other, &reason).await.unwrap();
    }
    for reason in [String::new(), "x".repeat(501), "😀".repeat(501)] {
        let error = report(&pool, f.message, f.reporter, &reason)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
        assert_eq!(
            constraint(&error).as_deref(),
            Some("message_report_reason_length")
        );
    }
}

#[sqlx::test]
async fn one_report_per_person_and_message(pool: PgPool) {
    let f = fixture(&pool).await;
    report(&pool, f.message, f.reporter, "Beleidigung")
        .await
        .unwrap();
    let error = report(&pool, f.message, f.reporter, "Noch einmal")
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(UNIQUE_VIOLATION));
    let other = person(&pool).await;
    report(&pool, f.message, other, "Beleidigung")
        .await
        .unwrap();
}

#[sqlx::test]
async fn rejects_unknown_message_and_reporter(pool: PgPool) {
    let f = fixture(&pool).await;
    let error = report(&pool, Uuid::new_v4(), f.reporter, "x")
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
    let error = report(&pool, f.message, Uuid::new_v4(), "x")
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
}

#[sqlx::test]
async fn copy_and_reason_are_required(pool: PgPool) {
    let f = fixture(&pool).await;
    for statement in [
        "INSERT INTO message_report (message_id, reporter_id, reason) VALUES ($1, $2, 'x')",
        "INSERT INTO message_report (message_id, reporter_id, body_copy) VALUES ($1, $2, 'x')",
    ] {
        let error = sqlx::query(statement)
            .bind(f.message)
            .bind(f.reporter)
            .execute(&pool)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some("23502"));
    }
}

#[sqlx::test]
async fn app_role_can_insert_and_read_but_not_update(pool: PgPool) {
    let privileges: Vec<(String, bool)> = sqlx::query_as(
        "SELECT p, has_table_privilege('chronos_app', 'message_report', p) \
         FROM unnest(ARRAY['SELECT', 'INSERT', 'UPDATE', 'DELETE']) AS p",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        privileges,
        [
            ("SELECT".to_owned(), true),
            ("INSERT".to_owned(), true),
            ("UPDATE".to_owned(), false),
            ("DELETE".to_owned(), true),
        ]
    );
}
