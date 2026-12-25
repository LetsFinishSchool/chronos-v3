//! Operation `response.summary` (#303) über den Rahmen gegen echtes PostgreSQL. Voraussetzung:
//! `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::time::Timestamp;
use chronos_core::{ActorKind, Environment, Error, ErrorCode, Frame, Principal, Run};
use chronos_domain::appointments::{AppointmentKind, NewAppointment, insert_appointment};
use chronos_domain::responses::{ResponseStatus, upsert_response};
use chronos_domain::teams::{self, TeamId};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const HOUR: i64 = 3600;

async fn new_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn join(pool: &PgPool, team: Uuid, member: &Principal) {
    teams::add_member(
        &mut pool.acquire().await.unwrap(),
        TeamId::new(team),
        member.id(),
    )
    .await
    .unwrap();
}

/// Person mit Anzeigename (oder ohne), Mitglied des Teams.
async fn member(frame: &Frame, pool: &PgPool, team: Uuid, name: Option<&str>) -> Principal {
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    sqlx::query("UPDATE person SET display_name = $2 WHERE id = $1")
        .bind(person.id().uuid())
        .bind(name)
        .execute(pool)
        .await
        .unwrap();
    join(pool, team, &person).await;
    person
}

async fn meeting(pool: &PgPool, team: Uuid) -> Uuid {
    let starts_at = Timestamp::from_second(Timestamp::now().as_second() + HOUR).unwrap();
    let new = NewAppointment {
        team_id: TeamId::new(team),
        kind: AppointmentKind::Meeting,
        title: "Probe".to_owned(),
        description: String::new(),
        location: String::new(),
        starts_at,
        ends_at: Some(Timestamp::from_second(starts_at.as_second() + HOUR).unwrap()),
        time_zone: "Europe/Berlin".to_owned(),
    };
    let mut conn = pool.acquire().await.unwrap();
    insert_appointment(&mut conn, &new).await.unwrap().id.uuid()
}

async fn answer(pool: &PgPool, appointment: Uuid, person: &Principal, status: ResponseStatus) {
    let mut conn = pool.acquire().await.unwrap();
    upsert_response(
        &mut conn,
        chronos_domain::appointments::AppointmentId::new(appointment),
        person.id(),
        status,
    )
    .await
    .unwrap();
}

async fn summary(frame: &Frame, caller: &Principal, appointment: Uuid) -> Result<Value, Error> {
    frame
        .execute(
            caller,
            "response.summary",
            json!({ "appointment_id": appointment }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .map(|outcome| outcome.result)
}

fn names(group: &Value) -> Vec<Option<&str>> {
    group["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|person| person["display_name"].as_str())
        .collect()
}

#[sqlx::test]
async fn mixed_answers_are_counted_and_sorted_by_name(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let appointment = meeting(&pool, team).await;
    let caller = member(&frame, &pool, team, Some("Zora")).await;
    let berta = member(&frame, &pool, team, Some("berta")).await;
    let anna = member(&frame, &pool, team, Some("Anna")).await;
    let carl = member(&frame, &pool, team, Some("Carl")).await;
    let nameless = member(&frame, &pool, team, None).await;
    member(&frame, &pool, team, Some("Dora")).await;
    answer(&pool, appointment, &berta, ResponseStatus::Accepted).await;
    answer(&pool, appointment, &anna, ResponseStatus::Accepted).await;
    answer(&pool, appointment, &carl, ResponseStatus::Declined).await;
    answer(&pool, appointment, &nameless, ResponseStatus::Accepted).await;

    let result = summary(&frame, &caller, appointment).await.unwrap();
    assert_eq!(result["responds"], true);
    assert_eq!(result["truncated"], false);
    assert_eq!(result["accepted"]["count"], 3);
    assert_eq!(
        names(&result["accepted"]),
        [Some("Anna"), Some("berta"), None]
    );
    assert_eq!(result["declined"]["count"], 1);
    assert_eq!(names(&result["declined"]), [Some("Carl")]);
    assert_eq!(result["open"]["count"], 2);
    assert_eq!(names(&result["open"]), [Some("Dora"), Some("Zora")]);
    assert_eq!(
        result["accepted"]["people"][0]["id"],
        anna.id().uuid().to_string()
    );
}

#[sqlx::test]
async fn sub_team_members_do_not_count_for_the_parent_team(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let club = new_team(&pool, "Verein", None).await;
    let choir = new_team(&pool, "Chor", Some(club)).await;
    let band = new_team(&pool, "Band", Some(club)).await;
    let appointment = meeting(&pool, club).await;
    let caller = member(&frame, &pool, club, Some("Anna")).await;
    let both = member(&frame, &pool, choir, Some("Berta")).await;
    join(&pool, band, &both).await;
    join(&pool, club, &both).await;
    let singer = member(&frame, &pool, choir, Some("Carl")).await;
    answer(&pool, appointment, &singer, ResponseStatus::Declined).await;

    let result = summary(&frame, &caller, appointment).await.unwrap();
    assert_eq!(result["open"]["count"], 2);
    assert_eq!(names(&result["open"]), [Some("Anna"), Some("Berta")]);
    assert_eq!(result["declined"]["count"], 0);
    // Ein Mitglied nur des Unter-Teams ist nicht eingeladen und sieht die Übersicht nicht.
    let error = summary(&frame, &singer, appointment).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
}

#[sqlx::test]
async fn former_member_and_deleted_sub_team_member_do_not_appear(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let club = new_team(&pool, "Verein", None).await;
    let choir = new_team(&pool, "Chor", Some(club)).await;
    let appointment = meeting(&pool, club).await;
    let caller = member(&frame, &pool, club, Some("Anna")).await;
    let former = member(&frame, &pool, club, Some("Berta")).await;
    let gone = member(&frame, &pool, choir, Some("Carl")).await;
    answer(&pool, appointment, &former, ResponseStatus::Accepted).await;
    answer(&pool, appointment, &gone, ResponseStatus::Accepted).await;
    sqlx::query("DELETE FROM membership WHERE person_id = $1")
        .bind(former.id().uuid())
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(choir)
    .execute(&pool)
    .await
    .unwrap();

    let result = summary(&frame, &caller, appointment).await.unwrap();
    assert_eq!(result["accepted"]["count"], 0);
    assert_eq!(result["declined"]["count"], 0);
    assert_eq!(names(&result["open"]), [Some("Anna")]);
}

#[sqlx::test]
async fn appointment_without_end_does_not_respond(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let caller = member(&frame, &pool, team, Some("Anna")).await;
    let starts_at = Timestamp::from_second(Timestamp::now().as_second() + HOUR).unwrap();
    let deadline = NewAppointment {
        team_id: TeamId::new(team),
        kind: AppointmentKind::Deadline,
        title: "Frist".to_owned(),
        description: String::new(),
        location: String::new(),
        starts_at,
        ends_at: None,
        time_zone: "Europe/Berlin".to_owned(),
    };
    let id = insert_appointment(&mut pool.acquire().await.unwrap(), &deadline)
        .await
        .unwrap()
        .id
        .uuid();

    let result = summary(&frame, &caller, id).await.unwrap();
    assert_eq!(
        result,
        json!({
            "responds": false,
            "truncated": false,
            "accepted": { "count": 0, "people": [] },
            "declined": { "count": 0, "people": [] },
            "open": { "count": 0, "people": [] },
        })
    );
}

#[sqlx::test]
async fn everything_unreadable_is_the_same_not_found(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let other = new_team(&pool, "Band", None).await;
    let appointment = meeting(&pool, team).await;
    let outsider = member(&frame, &pool, other, Some("Fremd")).await;
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    join(&pool, team, &guest).await;
    let deleted_appointment = meeting(&pool, team).await;
    sqlx::query("UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1")
        .bind(deleted_appointment)
        .execute(&pool)
        .await
        .unwrap();
    let member_of_deleted = member(&frame, &pool, team, Some("Anna")).await;
    let expected = Error::not_found();

    for (caller, id) in [
        (&outsider, appointment),
        (&guest, appointment),
        (&member_of_deleted, deleted_appointment),
        (&member_of_deleted, Uuid::new_v4()),
    ] {
        let error = summary(&frame, caller, id).await.unwrap_err();
        assert_eq!(error.code, ErrorCode::NotFound);
        assert_eq!(error, expected);
    }

    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(team)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(
        summary(&frame, &member_of_deleted, appointment)
            .await
            .unwrap_err(),
        expected
    );
}

#[sqlx::test]
async fn long_lists_are_cut_at_500_but_counted_in_full(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let appointment = meeting(&pool, team).await;
    let caller = member(&frame, &pool, team, Some("Anna")).await;
    sqlx::query(
        "WITH new_person AS (
             INSERT INTO person (kind, display_name)
             SELECT 'person', 'P' || lpad(n::text, 4, '0') FROM generate_series(1, 600) n
             RETURNING id
         )
         INSERT INTO membership (person_id, team_id) SELECT id, $1 FROM new_person",
    )
    .bind(team)
    .execute(&pool)
    .await
    .unwrap();

    let result = summary(&frame, &caller, appointment).await.unwrap();
    assert_eq!(result["truncated"], true);
    assert_eq!(result["open"]["count"], 601);
    let people = result["open"]["people"].as_array().unwrap();
    assert_eq!(people.len(), 500);
    assert_eq!(people[0]["display_name"], "Anna");
    assert_eq!(people[499]["display_name"], "P0499");
    assert_eq!(result["accepted"]["count"], 0);
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let operation = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "response.summary")
        .unwrap();
    insta::assert_json_snapshot!("response_summary", operation);
}
