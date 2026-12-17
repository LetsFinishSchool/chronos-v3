//! Schema von `appointment` (#241) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;
use uuid::Uuid;

const FOREIGN_KEY_VIOLATION: &str = "23503";
const CHECK_VIOLATION: &str = "23514";

struct Row<'a> {
    team: Uuid,
    kind: &'a str,
    title: &'a str,
    status: &'a str,
    ends_at: Option<&'a str>,
}

impl<'a> Row<'a> {
    fn meeting(team: Uuid) -> Self {
        Self {
            team,
            kind: "meeting",
            title: "Probe",
            status: "planned",
            ends_at: Some("2027-03-01T19:00:00Z"),
        }
    }

    fn deadline(team: Uuid) -> Self {
        Self {
            kind: "deadline",
            ends_at: None,
            ..Self::meeting(team)
        }
    }
}

async fn insert_team(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name) VALUES ('Jugendchor') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn insert(pool: &PgPool, row: Row<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone, status) \
         VALUES ($1, $2, $3, '2027-03-01T18:00:00Z', $4::timestamptz, 'Europe/Berlin', $5) \
         RETURNING id",
    )
    .bind(row.team)
    .bind(row.kind)
    .bind(row.title)
    .bind(row.ends_at)
    .bind(row.status)
    .fetch_one(pool)
    .await
}

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned())
}

async fn assert_check_violation(result: Result<Uuid, sqlx::Error>) {
    let error = result.unwrap_err();
    assert_eq!(
        sqlstate(&error).as_deref(),
        Some(CHECK_VIOLATION),
        "{error}"
    );
}

#[sqlx::test]
async fn inserts_meeting_and_deadline_with_defaults(pool: PgPool) {
    let team = insert_team(&pool).await;
    insert(&pool, Row::meeting(team)).await.unwrap();
    let id = insert(&pool, Row::deadline(team)).await.unwrap();

    let (description, location, status): (String, String, String) =
        sqlx::query_as("SELECT description, location, status FROM appointment WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        (description.as_str(), location.as_str(), status.as_str()),
        ("", "", "planned")
    );
}

#[sqlx::test]
async fn rejects_unknown_team(pool: PgPool) {
    let error = insert(&pool, Row::meeting(Uuid::new_v4()))
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
}

#[sqlx::test]
async fn rejects_unknown_kind_and_status(pool: PgPool) {
    let team = insert_team(&pool).await;
    assert_check_violation(
        insert(
            &pool,
            Row {
                kind: "party",
                ..Row::meeting(team)
            },
        )
        .await,
    )
    .await;
    assert_check_violation(
        insert(
            &pool,
            Row {
                status: "deleted",
                ..Row::meeting(team)
            },
        )
        .await,
    )
    .await;
}

#[sqlx::test]
async fn rejects_meeting_without_end_or_with_end_not_after_start(pool: PgPool) {
    let team = insert_team(&pool).await;
    for ends_at in [
        None,
        Some("2027-03-01T18:00:00Z"),
        Some("2027-03-01T17:00:00Z"),
    ] {
        assert_check_violation(
            insert(
                &pool,
                Row {
                    ends_at,
                    ..Row::meeting(team)
                },
            )
            .await,
        )
        .await;
    }
}

#[sqlx::test]
async fn rejects_deadline_with_end(pool: PgPool) {
    let team = insert_team(&pool).await;
    assert_check_violation(
        insert(
            &pool,
            Row {
                ends_at: Some("2027-03-01T19:00:00Z"),
                ..Row::deadline(team)
            },
        )
        .await,
    )
    .await;
}

#[sqlx::test]
async fn title_length_counts_characters_not_bytes(pool: PgPool) {
    let team = insert_team(&pool).await;
    for title in [String::new(), "a".repeat(101)] {
        assert_check_violation(
            insert(
                &pool,
                Row {
                    title: &title,
                    ..Row::meeting(team)
                },
            )
            .await,
        )
        .await;
    }
    for title in ["ä".repeat(100), "😀".repeat(100)] {
        insert(
            &pool,
            Row {
                title: &title,
                ..Row::meeting(team)
            },
        )
        .await
        .unwrap();
    }
}

#[sqlx::test]
async fn rejects_too_long_location_and_description_and_empty_time_zone(pool: PgPool) {
    let team = insert_team(&pool).await;
    let id = insert(&pool, Row::meeting(team)).await.unwrap();
    for (column, sql, value, ok) in [
        (
            "location",
            "UPDATE appointment SET location = $1 WHERE id = $2",
            "ä".repeat(100),
            true,
        ),
        (
            "location",
            "UPDATE appointment SET location = $1 WHERE id = $2",
            "ä".repeat(101),
            false,
        ),
        (
            "description",
            "UPDATE appointment SET description = $1 WHERE id = $2",
            "😀".repeat(2000),
            true,
        ),
        (
            "description",
            "UPDATE appointment SET description = $1 WHERE id = $2",
            "😀".repeat(2001),
            false,
        ),
        (
            "time_zone",
            "UPDATE appointment SET time_zone = $1 WHERE id = $2",
            String::new(),
            false,
        ),
    ] {
        let result = sqlx::query(sql).bind(value).bind(id).execute(&pool).await;
        match (ok, result) {
            (true, Ok(_)) => {}
            (false, Err(error)) => {
                assert_eq!(
                    sqlstate(&error).as_deref(),
                    Some(CHECK_VIOLATION),
                    "{column}"
                );
            }
            (ok, result) => panic!("{column}: ok={ok}, result={result:?}"),
        }
    }
}

#[sqlx::test]
async fn deletion_state_is_both_set_or_both_null(pool: PgPool) {
    let team = insert_team(&pool).await;
    let id = insert(&pool, Row::meeting(team)).await.unwrap();
    let state: (bool, bool) =
        sqlx::query_as("SELECT deleted_at IS NULL, deletion_group_id IS NULL FROM appointment")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        state,
        (true, true),
        "living appointments carry no deletion state"
    );

    for statement in [
        "UPDATE appointment SET deleted_at = now() WHERE id = $1",
        "UPDATE appointment SET deletion_group_id = gen_random_uuid() WHERE id = $1",
    ] {
        let error = sqlx::query(statement)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap_err();
        assert_eq!(
            sqlstate(&error).as_deref(),
            Some(CHECK_VIOLATION),
            "{error}"
        );
        assert_eq!(
            error.as_database_error().and_then(|e| e.constraint()),
            Some("appointment_deletion_state")
        );
    }

    sqlx::query(
        "UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() \
         WHERE id = $1",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE appointment SET deleted_at = NULL, deletion_group_id = NULL WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
}
