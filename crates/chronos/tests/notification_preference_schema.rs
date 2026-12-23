//! Schema der Benachrichtigungseinstellungen (#394) gegen echtes PostgreSQL.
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

async fn prefer(
    pool: &PgPool,
    person: Uuid,
    event: &str,
    channel: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO notification_preference (person, event, channel, enabled) \
         VALUES ($1, $2, $3, false)",
    )
    .bind(person)
    .bind(event)
    .bind(channel)
    .execute(pool)
    .await
    .map(|_| ())
}

#[sqlx::test]
async fn a_preference_needs_an_existing_person(pool: PgPool) {
    let error = prefer(&pool, Uuid::new_v4(), "appointment.created", "push")
        .await
        .unwrap_err();

    assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
}

#[sqlx::test]
async fn a_preference_exists_once_per_person_event_and_channel(pool: PgPool) {
    let person = person(&pool).await;
    prefer(&pool, person, "appointment.created", "push")
        .await
        .unwrap();

    prefer(&pool, person, "appointment.created", "email")
        .await
        .unwrap();
    prefer(&pool, person, "appointment.updated", "push")
        .await
        .unwrap();
    let error = prefer(&pool, person, "appointment.created", "push")
        .await
        .unwrap_err();

    assert_eq!(sqlstate(&error).as_deref(), Some(UNIQUE_VIOLATION));
}

#[sqlx::test]
async fn the_channel_is_push_or_email(pool: PgPool) {
    let person = person(&pool).await;

    for channel in ["sms", "", "PUSH"] {
        let error = prefer(&pool, person, "appointment.created", channel)
            .await
            .unwrap_err();
        assert_eq!(
            sqlstate(&error).as_deref(),
            Some(CHECK_VIOLATION),
            "{channel}"
        );
    }
}

#[sqlx::test]
async fn the_event_has_one_to_100_characters(pool: PgPool) {
    let person = person(&pool).await;

    prefer(&pool, person, &"e".repeat(100), "push")
        .await
        .unwrap();
    for event in [String::new(), "e".repeat(101)] {
        let error = prefer(&pool, person, &event, "email").await.unwrap_err();
        assert_eq!(
            sqlstate(&error).as_deref(),
            Some(CHECK_VIOLATION),
            "{}",
            event.len()
        );
    }
}
