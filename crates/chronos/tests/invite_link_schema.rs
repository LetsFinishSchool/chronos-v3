//! Schema von `invite_link` (#443) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;
use uuid::Uuid;

const FOREIGN_KEY_VIOLATION: &str = "23503";
const UNIQUE_VIOLATION: &str = "23505";
const CHECK_VIOLATION: &str = "23514";

struct Fixture {
    team: Uuid,
    appointment: Uuid,
    person: Uuid,
}

async fn fixture(pool: &PgPool) -> Fixture {
    let team: Uuid =
        sqlx::query_scalar("INSERT INTO team (name) VALUES ('Jugendchor') RETURNING id")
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
    let person: Uuid =
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap();
    Fixture {
        team,
        appointment,
        person,
    }
}

async fn insert(
    pool: &PgPool,
    kind: &str,
    team: Option<Uuid>,
    appointment: Option<Uuid>,
    hash: &[u8],
    created_by: Uuid,
    expires: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO invite_link (kind, team_id, appointment_id, token_hash, created_by, expires_at) \
         VALUES ($1, $2, $3, $4, $5, CASE WHEN $6 THEN now() + interval '30 days' END) \
         RETURNING id",
    )
    .bind(kind)
    .bind(team)
    .bind(appointment)
    .bind(hash)
    .bind(created_by)
    .bind(expires)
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
async fn accepts_both_kinds(pool: PgPool) {
    let f = fixture(&pool).await;
    insert(&pool, "team", Some(f.team), None, &[1; 32], f.person, true)
        .await
        .unwrap();
    insert(
        &pool,
        "appointment",
        None,
        Some(f.appointment),
        &[2; 32],
        f.person,
        false,
    )
    .await
    .unwrap();
    // Je Ziel mehrere Links gleichzeitig.
    insert(&pool, "team", Some(f.team), None, &[3; 32], f.person, true)
        .await
        .unwrap();
}

#[sqlx::test]
async fn rejects_unknown_kind(pool: PgPool) {
    let f = fixture(&pool).await;
    let error = insert(&pool, "other", Some(f.team), None, &[1; 32], f.person, true)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION));
}

#[sqlx::test]
async fn target_must_match_the_kind(pool: PgPool) {
    let f = fixture(&pool).await;
    let cases = [
        ("team", None, None, true),
        ("team", None, Some(f.appointment), true),
        ("team", Some(f.team), Some(f.appointment), true),
        ("appointment", None, None, false),
        ("appointment", Some(f.team), None, false),
        ("appointment", Some(f.team), Some(f.appointment), false),
    ];
    for (kind, team, appointment, expires) in cases {
        let error = insert(&pool, kind, team, appointment, &[1; 32], f.person, expires)
            .await
            .unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION), "{kind}");
        assert_eq!(constraint(&error).as_deref(), Some("invite_link_target"));
    }
}

#[sqlx::test]
async fn team_links_expire_and_appointment_links_do_not_store_expiry(pool: PgPool) {
    let f = fixture(&pool).await;
    let error = insert(&pool, "team", Some(f.team), None, &[1; 32], f.person, false)
        .await
        .unwrap_err();
    assert_eq!(constraint(&error).as_deref(), Some("invite_link_expiry"));
    let error = insert(
        &pool,
        "appointment",
        None,
        Some(f.appointment),
        &[1; 32],
        f.person,
        true,
    )
    .await
    .unwrap_err();
    assert_eq!(constraint(&error).as_deref(), Some("invite_link_expiry"));
}

#[sqlx::test]
async fn token_hash_is_unique_and_32_bytes(pool: PgPool) {
    let f = fixture(&pool).await;
    insert(&pool, "team", Some(f.team), None, &[1; 32], f.person, true)
        .await
        .unwrap();
    let error = insert(&pool, "team", Some(f.team), None, &[1; 32], f.person, true)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(UNIQUE_VIOLATION));
    let error = insert(&pool, "team", Some(f.team), None, &[9; 16], f.person, true)
        .await
        .unwrap_err();
    assert_eq!(
        constraint(&error).as_deref(),
        Some("invite_link_token_hash_length")
    );
}

#[sqlx::test]
async fn rejects_unknown_references(pool: PgPool) {
    let f = fixture(&pool).await;
    let error = insert(
        &pool,
        "team",
        Some(Uuid::new_v4()),
        None,
        &[1; 32],
        f.person,
        true,
    )
    .await
    .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
    let error = insert(
        &pool,
        "appointment",
        None,
        Some(Uuid::new_v4()),
        &[1; 32],
        f.person,
        false,
    )
    .await
    .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
    let error = insert(
        &pool,
        "team",
        Some(f.team),
        None,
        &[1; 32],
        Uuid::new_v4(),
        true,
    )
    .await
    .unwrap_err();
    assert_eq!(sqlstate(&error).as_deref(), Some(FOREIGN_KEY_VIOLATION));
}

#[sqlx::test]
async fn app_role_can_read_and_write(pool: PgPool) {
    let (privileged,): (bool,) = sqlx::query_as(
        "SELECT has_table_privilege('chronos_app', 'invite_link', 'SELECT, INSERT, UPDATE, DELETE')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(privileged);
}
