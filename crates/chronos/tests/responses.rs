//! `upsert_response`, `find_response` und `list_responses_of_appointment` (#300) gegen echtes
//! PostgreSQL. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

use chronos_core::PersonId;
use chronos_core::time::Timestamp;
use chronos_domain::appointments::{
    AppointmentId, AppointmentKind, DEFAULT_TIME_ZONE, NewAppointment, insert_appointment,
};
use chronos_domain::responses::{
    ResponseStatus, find_response, list_responses_of_appointment, upsert_response,
};
use chronos_domain::teams::create_team;
use sqlx::PgPool;
use uuid::Uuid;

async fn new_appointment(pool: &PgPool) -> AppointmentId {
    let mut connection = pool.acquire().await.unwrap();
    let team = create_team(&mut connection, "Jugendchor", None)
        .await
        .unwrap();
    insert_appointment(
        &mut connection,
        &NewAppointment {
            team_id: team.id,
            kind: AppointmentKind::Deadline,
            title: "Anmeldung".to_owned(),
            description: String::new(),
            location: String::new(),
            starts_at: Timestamp::new(1_800_000_000, 0).unwrap(),
            ends_at: None,
            time_zone: DEFAULT_TIME_ZONE.to_owned(),
        },
    )
    .await
    .unwrap()
    .id
}

async fn new_person(pool: &PgPool) -> PersonId {
    PersonId::new(
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap(),
    )
}

#[sqlx::test]
async fn upsert_creates_then_changes_and_keeps_created_at(pool: PgPool) {
    let appointment = new_appointment(&pool).await;
    let person = new_person(&pool).await;
    let mut connection = pool.acquire().await.unwrap();

    let created = upsert_response(
        &mut connection,
        appointment,
        person,
        ResponseStatus::Accepted,
    )
    .await
    .unwrap();
    assert_eq!(created.appointment_id, appointment);
    assert_eq!(created.person_id, person);
    assert_eq!(created.status, ResponseStatus::Accepted);
    assert_eq!(created.created_at, created.updated_at);

    let changed = upsert_response(
        &mut connection,
        appointment,
        person,
        ResponseStatus::Declined,
    )
    .await
    .unwrap();
    assert_eq!(changed.id, created.id);
    assert_eq!(changed.status, ResponseStatus::Declined);
    assert_eq!(changed.created_at, created.created_at);
    assert!(changed.updated_at > created.updated_at);

    let same = upsert_response(
        &mut connection,
        appointment,
        person,
        ResponseStatus::Declined,
    )
    .await
    .unwrap();
    assert_eq!(same.id, created.id);
    assert_eq!(same.status, ResponseStatus::Declined);
    assert!(same.updated_at >= changed.updated_at);
    assert_eq!(
        list_responses_of_appointment(&mut connection, appointment)
            .await
            .unwrap()
            .len(),
        1
    );
}

#[sqlx::test]
async fn find_returns_only_the_given_pair(pool: PgPool) {
    let appointment = new_appointment(&pool).await;
    let other_appointment = new_appointment(&pool).await;
    let person = new_person(&pool).await;
    let other_person = new_person(&pool).await;
    let mut connection = pool.acquire().await.unwrap();

    let stored = upsert_response(
        &mut connection,
        appointment,
        person,
        ResponseStatus::Accepted,
    )
    .await
    .unwrap();

    assert_eq!(
        find_response(&mut connection, appointment, person)
            .await
            .unwrap(),
        Some(stored)
    );
    assert_eq!(
        find_response(&mut connection, appointment, other_person)
            .await
            .unwrap(),
        None
    );
    assert_eq!(
        find_response(&mut connection, other_appointment, person)
            .await
            .unwrap(),
        None
    );
    assert_eq!(
        find_response(&mut connection, AppointmentId::new(Uuid::new_v4()), person)
            .await
            .unwrap(),
        None
    );
}

#[sqlx::test]
async fn list_returns_the_responses_of_one_appointment(pool: PgPool) {
    let appointment = new_appointment(&pool).await;
    let other_appointment = new_appointment(&pool).await;
    let first = new_person(&pool).await;
    let second = new_person(&pool).await;
    let mut connection = pool.acquire().await.unwrap();

    assert!(
        list_responses_of_appointment(&mut connection, appointment)
            .await
            .unwrap()
            .is_empty()
    );

    let a = upsert_response(
        &mut connection,
        appointment,
        first,
        ResponseStatus::Accepted,
    )
    .await
    .unwrap();
    let b = upsert_response(
        &mut connection,
        appointment,
        second,
        ResponseStatus::Declined,
    )
    .await
    .unwrap();
    upsert_response(
        &mut connection,
        other_appointment,
        first,
        ResponseStatus::Declined,
    )
    .await
    .unwrap();

    let mut listed = list_responses_of_appointment(&mut connection, appointment)
        .await
        .unwrap();
    listed.sort_by_key(|r| r.id.uuid());
    let mut expected = vec![a, b];
    expected.sort_by_key(|r| r.id.uuid());
    assert_eq!(listed, expected);
}

#[sqlx::test]
async fn upsert_for_unknown_appointment_or_person_fails(pool: PgPool) {
    let appointment = new_appointment(&pool).await;
    let person = new_person(&pool).await;
    let mut connection = pool.acquire().await.unwrap();

    let unknown_appointment = upsert_response(
        &mut connection,
        AppointmentId::new(Uuid::new_v4()),
        person,
        ResponseStatus::Accepted,
    )
    .await;
    let unknown_person = upsert_response(
        &mut connection,
        appointment,
        PersonId::new(Uuid::new_v4()),
        ResponseStatus::Accepted,
    )
    .await;
    for result in [unknown_appointment, unknown_person] {
        let error = result.unwrap_err();
        assert_eq!(
            error.as_database_error().and_then(|e| e.code()).as_deref(),
            Some("23503")
        );
    }
}
