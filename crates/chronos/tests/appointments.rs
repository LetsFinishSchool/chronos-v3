//! `insert_appointment` und `find_appointment` (#241) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::time::Timestamp;
use chronos_domain::appointments::{
    Appointment, AppointmentId, AppointmentKind, AppointmentStatus, DEFAULT_TIME_ZONE,
    NewAppointment, find_appointment, insert_appointment,
};
use chronos_domain::teams::create_team;
use sqlx::PgPool;
use uuid::Uuid;

async fn new_appointment(pool: &PgPool, kind: AppointmentKind) -> NewAppointment {
    let team = create_team(&mut pool.acquire().await.unwrap(), "Jugendchor", None)
        .await
        .unwrap();
    let starts_at = Timestamp::new(1_800_000_000, 123_456_000).unwrap();
    NewAppointment {
        team_id: team.id,
        kind,
        title: "Probe 😀".to_owned(),
        description: "Bitte Noten mitbringen".to_owned(),
        location: "Gemeindehaus".to_owned(),
        starts_at,
        ends_at: match kind {
            AppointmentKind::Meeting => Some(Timestamp::new(1_800_003_600, 654_321_000).unwrap()),
            AppointmentKind::Deadline => None,
        },
        time_zone: DEFAULT_TIME_ZONE.to_owned(),
    }
}

fn expected(id: AppointmentId, new: &NewAppointment) -> Appointment {
    Appointment {
        id,
        team_id: new.team_id,
        kind: new.kind,
        title: new.title.clone(),
        description: new.description.clone(),
        location: new.location.clone(),
        starts_at: new.starts_at,
        ends_at: new.ends_at,
        time_zone: new.time_zone.clone(),
        status: AppointmentStatus::Planned,
    }
}

#[sqlx::test]
async fn meeting_round_trips_with_microseconds(pool: PgPool) {
    let new = new_appointment(&pool, AppointmentKind::Meeting).await;
    let mut connection = pool.acquire().await.unwrap();

    let inserted = insert_appointment(&mut connection, &new).await.unwrap();
    assert_eq!(inserted, expected(inserted.id, &new));

    let found = find_appointment(&mut connection, inserted.id)
        .await
        .unwrap();
    assert_eq!(found, Some(inserted));
}

#[sqlx::test]
async fn deadline_round_trips_without_end(pool: PgPool) {
    let new = new_appointment(&pool, AppointmentKind::Deadline).await;
    let mut connection = pool.acquire().await.unwrap();

    let inserted = insert_appointment(&mut connection, &new).await.unwrap();
    let found = find_appointment(&mut connection, inserted.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(found, expected(inserted.id, &new));
    assert_eq!(found.ends_at, None);
}

#[sqlx::test]
async fn unknown_id_yields_none(pool: PgPool) {
    let mut connection = pool.acquire().await.unwrap();
    let found = find_appointment(&mut connection, AppointmentId::new(Uuid::new_v4()))
        .await
        .unwrap();
    assert_eq!(found, None);
}
