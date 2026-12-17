//! Löschzustand von Terminen (#198) gegen echtes PostgreSQL: Markieren und Abfragen, die
//! gelöschte Termine ignorieren. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit die Operationen im Verzeichnis der Operationen stehen.
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain::appointments::{
    AppointmentId, delete_appointment, delete_appointments_of_teams,
};
use chronos_domain::teams::TeamId;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn frame_and_caller(pool: &PgPool) -> (Frame, Principal) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let caller = frame.test_actor(ActorKind::Person).await.unwrap();
    (frame, caller)
}

async fn insert_team(pool: &PgPool, name: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn insert_membership(pool: &PgPool, person: &Principal, team: Uuid) {
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(person.id().uuid())
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
}

async fn insert_appointment(pool: &PgPool, team: Uuid, title: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, 'meeting', $2, now() + interval '1 day', now() + interval '2 days', \
                 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .bind(title)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn call(
    frame: &Frame,
    caller: &Principal,
    name: &str,
    params: Value,
) -> Result<Value, Value> {
    frame
        .execute(caller, name, params, Uuid::new_v4(), Run::Apply)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn mark_deleted(pool: &PgPool, appointment: Uuid) {
    sqlx::query(
        "UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() \
         WHERE id = $1",
    )
    .bind(appointment)
    .execute(pool)
    .await
    .unwrap();
}

/// Alle vier Operationen auf einem Termin; ein gelöschter Termin ergibt überall `not_found`.
async fn assert_gone(frame: &Frame, caller: &Principal, id: Uuid, listed: &[Uuid]) {
    for (name, params) in [
        ("appointment.get", json!({ "id": id })),
        ("appointment.update", json!({ "id": id, "title": "Neu" })),
        ("appointment.cancel", json!({ "id": id })),
    ] {
        let error = call(frame, caller, name, params).await.unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{name}");
    }
    let list = call(frame, caller, "appointment.list", json!({}))
        .await
        .unwrap();
    let ids: Vec<Value> = list["appointments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].clone())
        .collect();
    let expected: Vec<Value> = listed.iter().map(|id| json!(id)).collect();
    assert_eq!(ids, expected);
}

#[sqlx::test]
async fn deleted_appointment_is_not_found_everywhere(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor").await;
    insert_membership(&pool, &caller, team).await;
    let alive = insert_appointment(&pool, team, "Probe").await;
    let gone = insert_appointment(&pool, team, "Weg").await;
    mark_deleted(&pool, gone).await;

    assert_gone(&frame, &caller, gone, &[alive]).await;
    let kept = call(&frame, &caller, "appointment.get", json!({ "id": alive }))
        .await
        .unwrap();
    assert_eq!(kept["title"], "Probe");
    let status: String = sqlx::query_scalar("SELECT status FROM appointment WHERE id = $1")
        .bind(gone)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        status, "planned",
        "cancel must not touch a deleted appointment"
    );
}

async fn deletion_of(pool: &PgPool, appointment: Uuid) -> (bool, Option<Uuid>) {
    sqlx::query_as(
        "SELECT deleted_at IS NOT NULL, deletion_group_id FROM appointment WHERE id = $1",
    )
    .bind(appointment)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test]
async fn delete_appointment_marks_exactly_one_and_a_second_call_changes_nothing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor").await;
    insert_membership(&pool, &caller, team).await;
    let alive = insert_appointment(&pool, team, "Probe").await;
    let gone = insert_appointment(&pool, team, "Weg").await;

    let mut connection = pool.acquire().await.unwrap();
    let deleted = delete_appointment(&mut connection, AppointmentId::new(gone))
        .await
        .unwrap()
        .expect("a living appointment is deleted");
    drop(connection);

    assert_eq!(
        deletion_of(&pool, gone).await,
        (true, Some(deleted.group_id))
    );
    assert_eq!(deletion_of(&pool, alive).await, (false, None));
    assert_gone(&frame, &caller, gone, &[alive]).await;

    let before: (Option<String>,) =
        sqlx::query_as("SELECT deleted_at::text FROM appointment WHERE id = $1")
            .bind(gone)
            .fetch_one(&pool)
            .await
            .unwrap();
    let mut connection = pool.acquire().await.unwrap();
    for id in [gone, Uuid::new_v4()] {
        let again = delete_appointment(&mut connection, AppointmentId::new(id))
            .await
            .unwrap();
        assert_eq!(again, None);
    }
    drop(connection);
    let after: (Option<String>,) =
        sqlx::query_as("SELECT deleted_at::text FROM appointment WHERE id = $1")
            .bind(gone)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(before, after);
    assert_eq!(deletion_of(&pool, gone).await.1, Some(deleted.group_id));
}

#[sqlx::test]
async fn delete_appointments_of_teams_uses_the_given_group_and_spares_the_rest(pool: PgPool) {
    let first = insert_team(&pool, "Erstes").await;
    let second = insert_team(&pool, "Zweites").await;
    let other = insert_team(&pool, "Anderes").await;
    let in_first = insert_appointment(&pool, first, "A").await;
    let in_second = insert_appointment(&pool, second, "B").await;
    let in_other = insert_appointment(&pool, other, "C").await;
    let earlier = insert_appointment(&pool, first, "Früher").await;
    let earlier_group: Uuid = sqlx::query_scalar(
        "UPDATE appointment SET deleted_at = now() - interval '2 days', \
         deletion_group_id = gen_random_uuid() WHERE id = $1 RETURNING deletion_group_id",
    )
    .bind(earlier)
    .fetch_one(&pool)
    .await
    .unwrap();
    let group = Uuid::new_v4();

    let mut connection = pool.acquire().await.unwrap();
    let mut marked = delete_appointments_of_teams(
        &mut connection,
        &[TeamId::new(first), TeamId::new(second)],
        group,
    )
    .await
    .unwrap();
    drop(connection);

    marked.sort_by_key(|id| id.uuid());
    let mut expected = vec![AppointmentId::new(in_first), AppointmentId::new(in_second)];
    expected.sort_by_key(|id| id.uuid());
    assert_eq!(marked, expected);
    assert_eq!(deletion_of(&pool, in_first).await, (true, Some(group)));
    assert_eq!(deletion_of(&pool, in_second).await, (true, Some(group)));
    assert_eq!(deletion_of(&pool, in_other).await, (false, None));
    assert_eq!(
        deletion_of(&pool, earlier).await,
        (true, Some(earlier_group))
    );

    let mut connection = pool.acquire().await.unwrap();
    let again =
        delete_appointments_of_teams(&mut connection, &[TeamId::new(first)], Uuid::new_v4())
            .await
            .unwrap();
    assert!(again.is_empty());
}
