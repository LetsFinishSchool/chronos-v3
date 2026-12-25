//! Termin-Zugang einer Person (#531) gegen echtes PostgreSQL: Tabelle, Abfrage und die
//! Operationen, die ihn berücksichtigen.
//! Voraussetzung: `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, Frame, Principal};
use chronos_domain::appointments::{
    AppointmentId, grant_appointment_access, has_appointment_access,
};
use sqlx::PgPool;
use uuid::Uuid;

struct Setup {
    pool: PgPool,
    frame: Frame,
    /// Konto mit Termin-Zugang, kein Mitglied.
    holder: Principal,
    team: Uuid,
    appointment: Uuid,
}

async fn setup(pool: PgPool) -> Setup {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let holder = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = insert_team(&pool, "Jugendchor").await;
    let appointment = insert_appointment(&pool, team, "1 day", "2 days").await;
    grant(&pool, &holder, appointment).await;
    Setup {
        pool,
        frame,
        holder,
        team,
        appointment,
    }
}

async fn insert_team(pool: &PgPool, name: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Ein Treffen mit Beginn und Ende relativ zu jetzt (PostgreSQL-Intervalle, auch negativ).
async fn insert_appointment(pool: &PgPool, team: Uuid, starts: &str, ends: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, 'meeting', 'Probe', now() + $2::interval, now() + $3::interval, \
                 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .bind(starts)
    .bind(ends)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn grant(pool: &PgPool, person: &Principal, appointment: Uuid) {
    let mut connection = pool.acquire().await.unwrap();
    grant_appointment_access(
        &mut connection,
        person.id(),
        AppointmentId::new(appointment),
    )
    .await
    .unwrap();
}

async fn has_access(pool: &PgPool, person: &Principal, appointment: Uuid) -> bool {
    let mut connection = pool.acquire().await.unwrap();
    has_appointment_access(
        &mut connection,
        person.id(),
        AppointmentId::new(appointment),
    )
    .await
    .unwrap()
}

#[sqlx::test]
async fn access_is_valid_for_the_one_appointment_only(pool: PgPool) {
    let s = setup(pool).await;
    let other = insert_appointment(&s.pool, s.team, "3 days", "4 days").await;
    let stranger = s.frame.test_actor(ActorKind::Person).await.unwrap();

    assert!(has_access(&s.pool, &s.holder, s.appointment).await);
    assert!(!has_access(&s.pool, &s.holder, other).await);
    assert!(!has_access(&s.pool, &stranger, s.appointment).await);
}

#[sqlx::test]
async fn granting_twice_keeps_one_row(pool: PgPool) {
    let s = setup(pool).await;
    grant(&s.pool, &s.holder, s.appointment).await;
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM appointment_access")
        .fetch_one(&s.pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
}
