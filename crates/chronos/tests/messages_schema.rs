//! Schema von `message` (#138) gegen echtes PostgreSQL.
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

async fn insert_outbox_event(pool: &PgPool, actor: Uuid) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ('appointment.created', '{}', $1, gen_random_uuid()) RETURNING id",
    )
    .bind(actor)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn insert_user(
    pool: &PgPool,
    appointment: Uuid,
    author: Uuid,
    body: Option<&str>,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO message (appointment_id, author_id, kind, body, deleted_at) \
         VALUES ($1, $2, 'user', $3, CASE WHEN $4 THEN now() END) RETURNING id",
    )
    .bind(appointment)
    .bind(author)
    .bind(body)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_system(
    pool: &PgPool,
    appointment: Uuid,
    author: Uuid,
    params: Option<&str>,
    event_id: Option<i64>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO message (appointment_id, author_id, kind, params, event_id) \
         VALUES ($1, $2, 'system', $3::jsonb, $4) RETURNING id",
    )
    .bind(appointment)
    .bind(author)
    .bind(params)
    .bind(event_id)
    .fetch_one(pool)
    .await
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
async fn accepts_user_and_system_messages(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    insert_user(&pool, appointment, author, Some("Bin später da"), false)
        .await
        .unwrap();
    insert_system(&pool, appointment, author, Some(r#"{"a":1}"#), None)
        .await
        .unwrap();
}

#[sqlx::test]
async fn rejects_unknown_kind(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    let error = sqlx::query(
        "INSERT INTO message (appointment_id, author_id, kind, body) VALUES ($1, $2, 'other', 'x')",
    )
    .bind(appointment)
    .bind(author)
    .execute(&pool)
    .await
    .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
    assert_eq!(constraint(&error).as_deref(), Some("message_kind_known"));
}

#[sqlx::test]
async fn user_body_must_have_one_to_2000_characters(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    for unit in ["a", "ä", "😀"] {
        insert_user(&pool, appointment, author, Some(&unit.repeat(2000)), false)
            .await
            .unwrap();
        let error = insert_user(&pool, appointment, author, Some(&unit.repeat(2001)), false)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
        assert_eq!(constraint(&error).as_deref(), Some("message_body_length"));
    }
    let error = insert_user(&pool, appointment, author, Some(""), false)
        .await
        .unwrap_err();
    assert_eq!(constraint(&error).as_deref(), Some("message_body_length"));
}

#[sqlx::test]
async fn live_user_message_needs_a_body(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    let error = insert_user(&pool, appointment, author, None, false)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
    assert_eq!(constraint(&error).as_deref(), Some("message_body_length"));
}

#[sqlx::test]
async fn deleted_user_message_has_no_body(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    insert_user(&pool, appointment, author, None, true)
        .await
        .unwrap();
    let error = insert_user(&pool, appointment, author, Some("Text"), true)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
    assert_eq!(constraint(&error).as_deref(), Some("message_body_length"));
}

#[sqlx::test]
async fn deleting_removes_the_text_only_together_with_the_marker(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    let id = insert_user(&pool, appointment, author, Some("Text"), false)
        .await
        .unwrap();
    let error = sqlx::query("UPDATE message SET deleted_at = now() WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
    sqlx::query("UPDATE message SET deleted_at = now(), body = NULL WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
}

#[sqlx::test]
async fn system_message_needs_an_object_as_params_and_no_body(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    for params in [None, Some("[]"), Some("1"), Some("null"), Some(r#""x""#)] {
        let error = insert_system(&pool, appointment, author, params, None)
            .await
            .unwrap_err();
        assert_eq!(
            sqlstate(&error).as_deref(),
            Some(CHECK_VIOLATION),
            "{params:?}"
        );
        assert_eq!(constraint(&error).as_deref(), Some("message_system_shape"));
    }
    let error = sqlx::query(
        "INSERT INTO message (appointment_id, author_id, kind, body, params) \
         VALUES ($1, $2, 'system', 'Text', '{}')",
    )
    .bind(appointment)
    .bind(author)
    .execute(&pool)
    .await
    .unwrap_err();
    assert_eq!(constraint(&error).as_deref(), Some("message_system_shape"));
}

#[sqlx::test]
async fn only_user_messages_can_be_deleted(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    let error = sqlx::query(
        "INSERT INTO message (appointment_id, author_id, kind, params, deleted_at) \
         VALUES ($1, $2, 'system', '{}', now())",
    )
    .bind(appointment)
    .bind(author)
    .execute(&pool)
    .await
    .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
    assert_eq!(
        constraint(&error).as_deref(),
        Some("message_deleted_only_user")
    );
}

#[sqlx::test]
async fn event_id_is_unique_where_set(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    let event = insert_outbox_event(&pool, author).await;
    let other = insert_outbox_event(&pool, author).await;
    insert_system(&pool, appointment, author, Some("{}"), Some(event))
        .await
        .unwrap();
    insert_system(&pool, appointment, author, Some("{}"), Some(other))
        .await
        .unwrap();
    let error = insert_system(&pool, appointment, author, Some("{}"), Some(event))
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(UNIQUE_VIOLATION));
    assert_eq!(constraint(&error).as_deref(), Some("message_event_id_key"));
}

#[sqlx::test]
async fn messages_without_event_do_not_collide(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    for _ in 0..2 {
        insert_user(&pool, appointment, author, Some("Hallo"), false)
            .await
            .unwrap();
        insert_system(&pool, appointment, author, Some("{}"), None)
            .await
            .unwrap();
    }
}

#[sqlx::test]
async fn rejects_unknown_appointment_and_author(pool: PgPool) {
    let appointment = insert_appointment(&pool).await;
    let author = insert_person(&pool).await;
    let error = insert_user(&pool, Uuid::new_v4(), author, Some("x"), false)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
    let error = insert_user(&pool, appointment, Uuid::new_v4(), Some("x"), false)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
}

#[sqlx::test]
async fn app_role_can_read_and_write(pool: PgPool) {
    let (privileged,): (bool,) = sqlx::query_as(
        "SELECT has_table_privilege('chronos_app', 'message', 'SELECT, INSERT, UPDATE, DELETE')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(privileged);
}
