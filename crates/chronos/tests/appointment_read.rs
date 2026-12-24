//! Operationen `appointment.list` und `appointment.get` (#243) über den Rahmen gegen echtes
//! PostgreSQL. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

use chronos_core::time::Timestamp;
use chronos_core::{ActorKind, Environment, Error, ErrorCode, Frame, Principal, Run};
use chronos_domain::appointments::{
    AppointmentId, AppointmentKind, NewAppointment, insert_appointment,
};
use chronos_domain::responses::{ResponseStatus, upsert_response};
use chronos_domain::teams::{self, TeamId};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const HOUR: i64 = 3600;

fn at(offset_seconds: i64) -> Timestamp {
    Timestamp::from_second(Timestamp::now().as_second() + offset_seconds).unwrap()
}

async fn new_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Ein Gast zählt nur als Mitglied, solange sein Link gilt (#447): Er bekommt den Team-Link,
/// über den er beigetreten wäre, und eine Gast-Sitzung dazu.
async fn bind_guest_to_valid_link(pool: &PgPool, team: Uuid, guest: &Principal) {
    let creator: Uuid =
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap();
    let link: Uuid = sqlx::query_scalar(
        "INSERT INTO invite_link (kind, team_id, token_hash, created_by, expires_at) \
         VALUES ('team', $1, sha256(gen_random_uuid()::text::bytea), $2, \
                 now() + interval '30 days') RETURNING id",
    )
    .bind(team)
    .bind(creator)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO guest (person_id, link_id, session_hash, return_hash) \
         VALUES ($1, $2, sha256(gen_random_uuid()::text::bytea), \
                 sha256(gen_random_uuid()::text::bytea))",
    )
    .bind(guest.id().uuid())
    .bind(link)
    .execute(pool)
    .await
    .unwrap();
}

async fn join(pool: &PgPool, team: Uuid, member: &Principal) {
    if member.kind() == chronos_core::ActorKind::Guest {
        bind_guest_to_valid_link(pool, team, member).await;
    }
    teams::add_member(
        &mut pool.acquire().await.unwrap(),
        TeamId::new(team),
        member.id(),
    )
    .await
    .unwrap();
}

fn appointment(team: Uuid, title: &str, starts_at: Timestamp) -> NewAppointment {
    NewAppointment {
        team_id: TeamId::new(team),
        kind: AppointmentKind::Meeting,
        title: title.to_owned(),
        description: "Bitte Noten mitbringen".to_owned(),
        location: "Gemeindehaus".to_owned(),
        starts_at,
        ends_at: Some(Timestamp::from_second(starts_at.as_second() + HOUR).unwrap()),
        time_zone: "Europe/Berlin".to_owned(),
    }
}

async fn add(pool: &PgPool, new: &NewAppointment) -> Uuid {
    let mut conn = pool.acquire().await.unwrap();
    insert_appointment(&mut conn, new).await.unwrap().id.uuid()
}

async fn meeting(pool: &PgPool, team: Uuid, title: &str, starts_in: i64) -> Uuid {
    add(pool, &appointment(team, title, at(starts_in))).await
}

async fn call(
    frame: &Frame,
    caller: &Principal,
    name: &str,
    params: Value,
) -> Result<Value, Error> {
    frame
        .execute(caller, name, params, Uuid::new_v4(), Run::Apply)
        .await
        .map(|outcome| outcome.result)
}

async fn list(frame: &Frame, caller: &Principal, past: bool) -> Value {
    call(frame, caller, "appointment.list", json!({ "past": past }))
        .await
        .unwrap()
}

fn ids(listed: &Value) -> Vec<String> {
    listed["appointments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap().to_owned())
        .collect()
}

fn titles(listed: &Value) -> Vec<&str> {
    listed["appointments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["title"].as_str().unwrap())
        .collect()
}

#[sqlx::test]
async fn member_of_a_sub_team_sees_appointments_of_the_parent_team(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = new_team(&pool, "Verein", None).await;
    let choir = new_team(&pool, "Chor", Some(club)).await;
    join(&pool, choir, &person).await;
    let own = meeting(&pool, choir, "Chorprobe", HOUR).await;
    let parent = meeting(&pool, club, "Mitgliederversammlung", 2 * HOUR).await;

    let listed = list(&frame, &person, false).await;
    assert_eq!(ids(&listed), [own.to_string(), parent.to_string()]);
    assert_eq!(listed["truncated"], false);
    assert_eq!(listed["appointments"][1]["team_name"], "Verein");
    assert!(
        call(&frame, &person, "appointment.get", json!({ "id": parent }))
            .await
            .is_ok()
    );
}

#[sqlx::test]
async fn member_of_the_parent_team_does_not_see_foreign_sub_team_appointments(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = new_team(&pool, "Verein", None).await;
    let choir = new_team(&pool, "Chor", Some(club)).await;
    join(&pool, club, &person).await;
    let own = meeting(&pool, club, "Versammlung", HOUR).await;
    let foreign = meeting(&pool, choir, "Chorprobe", HOUR).await;

    assert_eq!(ids(&list(&frame, &person, false).await), [own.to_string()]);
    let error = call(&frame, &person, "appointment.get", json!({ "id": foreign }))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
}

#[sqlx::test]
async fn guest_sees_only_the_appointments_of_its_own_team(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let club = new_team(&pool, "Verein", None).await;
    let choir = new_team(&pool, "Chor", Some(club)).await;
    join(&pool, choir, &guest).await;
    let own = meeting(&pool, choir, "Chorprobe", HOUR).await;
    let parent = meeting(&pool, club, "Versammlung", HOUR).await;

    assert_eq!(ids(&list(&frame, &guest, false).await), [own.to_string()]);
    assert!(
        call(&frame, &guest, "appointment.get", json!({ "id": own }))
            .await
            .is_ok()
    );
    assert_eq!(
        call(&frame, &guest, "appointment.get", json!({ "id": parent }))
            .await
            .unwrap_err()
            .code,
        ErrorCode::NotFound
    );
}

#[sqlx::test]
async fn non_member_sees_nothing(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &other).await;
    meeting(&pool, team, "Probe", HOUR).await;
    meeting(&pool, team, "Alte Probe", -3 * HOUR).await;

    for past in [false, true] {
        assert_eq!(
            list(&frame, &person, past).await,
            json!({ "appointments": [], "truncated": false })
        );
    }
}

#[sqlx::test]
async fn running_meeting_is_upcoming_and_over_ones_need_past(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &person).await;
    // Beginn vor einer halben Stunde, Ende in einer halben Stunde.
    meeting(&pool, team, "Läuft", -HOUR / 2).await;
    meeting(&pool, team, "Später", 3 * HOUR).await;
    meeting(&pool, team, "Gestern", -24 * HOUR).await;
    meeting(&pool, team, "Vorhin", -3 * HOUR).await;
    for (title, starts_in) in [("Frist vorbei", -2 * HOUR), ("Frist offen", 5 * HOUR)] {
        let mut deadline = appointment(team, title, at(starts_in));
        deadline.kind = AppointmentKind::Deadline;
        deadline.ends_at = None;
        add(&pool, &deadline).await;
    }

    let upcoming = list(&frame, &person, false).await;
    assert_eq!(titles(&upcoming), ["Läuft", "Später", "Frist offen"]);
    let past = list(&frame, &person, true).await;
    assert_eq!(
        titles(&past),
        ["Frist vorbei", "Vorhin", "Gestern"],
        "newest first"
    );
    // Voreinstellung ohne Parameter ist „kommend“.
    let default = call(&frame, &person, "appointment.list", json!({}))
        .await
        .unwrap();
    assert_eq!(default, upcoming);
}

#[sqlx::test]
async fn cancelled_appointment_is_listed_with_its_status(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &person).await;
    let planned = meeting(&pool, team, "Geplant", HOUR).await;
    let cancelled = meeting(&pool, team, "Abgesagt", 2 * HOUR).await;
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(cancelled)
        .execute(&pool)
        .await
        .unwrap();

    let listed = list(&frame, &person, false).await;
    assert_eq!(ids(&listed), [planned.to_string(), cancelled.to_string()]);
    assert_eq!(listed["appointments"][0]["status"], "planned");
    assert_eq!(listed["appointments"][1]["status"], "cancelled");
    let detail = call(
        &frame,
        &person,
        "appointment.get",
        json!({ "id": cancelled }),
    )
    .await
    .unwrap();
    assert_eq!(detail["status"], "cancelled");
}

#[sqlx::test]
async fn entries_carry_utc_and_local_time_but_no_description(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &person).await;
    // 2099-07-01 18:00 Ortszeit in Berlin (Sommerzeit, UTC+2) bis 20:30.
    let mut summer = appointment(team, "Sommerprobe", "2099-07-01T16:00:00Z".parse().unwrap());
    summer.ends_at = Some("2099-07-01T18:30:00Z".parse().unwrap());
    let id = add(&pool, &summer).await;
    let mut deadline = appointment(team, "Frist", "2099-12-31T23:30:00.5Z".parse().unwrap());
    deadline.kind = AppointmentKind::Deadline;
    deadline.ends_at = None;
    deadline.time_zone = "America/New_York".to_owned();
    let deadline_id = add(&pool, &deadline).await;

    let listed = list(&frame, &person, false).await;
    assert_eq!(
        listed["appointments"],
        json!([
            {
                "id": id, "team_id": team, "team_name": "Chor", "kind": "meeting",
                "status": "planned", "title": "Sommerprobe", "location": "Gemeindehaus",
                "starts_at": "2099-07-01T16:00:00Z", "ends_at": "2099-07-01T18:30:00Z",
                "time_zone": "Europe/Berlin",
                "starts_local": "2099-07-01T18:00:00", "ends_local": "2099-07-01T20:30:00", "my_response": null
            },
            {
                "id": deadline_id, "team_id": team, "team_name": "Chor", "kind": "deadline",
                "status": "planned", "title": "Frist", "location": "Gemeindehaus",
                "starts_at": "2099-12-31T23:30:00.5Z", "ends_at": null,
                "time_zone": "America/New_York",
                "starts_local": "2099-12-31T18:30:00", "ends_local": null, "my_response": null
            }
        ])
    );
    let detail = call(&frame, &person, "appointment.get", json!({ "id": id }))
        .await
        .unwrap();
    let mut expected = listed["appointments"][0].clone();
    expected["description"] = json!("Bitte Noten mitbringen");
    assert_eq!(detail, expected);
}

#[sqlx::test]
async fn list_is_truncated_after_200_appointments(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &person).await;
    sqlx::query(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         SELECT $1, 'meeting', 'Probe ' || n, now() + n * interval '1 hour', \
                now() + n * interval '1 hour' + interval '30 minutes', 'Europe/Berlin' \
         FROM generate_series(1, 200) AS n",
    )
    .bind(team)
    .execute(&pool)
    .await
    .unwrap();

    let exact = list(&frame, &person, false).await;
    assert_eq!(exact["appointments"].as_array().unwrap().len(), 200);
    assert_eq!(exact["truncated"], false);

    meeting(&pool, team, "Probe 201", 500 * HOUR).await;
    let more = list(&frame, &person, false).await;
    assert_eq!(more["appointments"].as_array().unwrap().len(), 200);
    assert_eq!(more["truncated"], true);
    assert_eq!(titles(&more)[0], "Probe 1");
    assert_eq!(titles(&more)[199], "Probe 200");
}

#[sqlx::test]
async fn get_answers_the_same_for_foreign_unknown_and_deleted_team(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let foreign_team = new_team(&pool, "Fremd", None).await;
    join(&pool, foreign_team, &other).await;
    let foreign = meeting(&pool, foreign_team, "Fremd", HOUR).await;
    let own_team = new_team(&pool, "Chor", None).await;
    join(&pool, own_team, &person).await;
    let own = meeting(&pool, own_team, "Probe", HOUR).await;
    let deleted = meeting(&pool, own_team, "Gelöscht", 2 * HOUR).await;
    teams::delete_team_tree(&mut pool.acquire().await.unwrap(), TeamId::new(own_team))
        .await
        .unwrap();
    let kept_team = new_team(&pool, "Band", None).await;
    join(&pool, kept_team, &person).await;
    let kept = meeting(&pool, kept_team, "Band", HOUR).await;

    let mut answers = Vec::new();
    for id in [foreign, Uuid::new_v4(), deleted, own] {
        answers.push(
            call(&frame, &person, "appointment.get", json!({ "id": id }))
                .await
                .unwrap_err(),
        );
    }
    assert!(answers.iter().all(|error| *error == Error::not_found()));
    assert!(
        call(&frame, &person, "appointment.get", json!({ "id": kept }))
            .await
            .is_ok()
    );
    assert_eq!(
        ids(&list(&frame, &person, false).await),
        [kept.to_string()],
        "the list omits appointments of the deleted team as well"
    );
}

#[sqlx::test]
async fn reading_writes_neither_history_nor_outbox(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &person).await;
    let id = meeting(&pool, team, "Probe", HOUR).await;

    for (name, params) in [
        ("appointment.list", json!({})),
        ("appointment.get", json!({ "id": id })),
    ] {
        let outcome = frame
            .execute(&person, name, params, Uuid::new_v4(), Run::Apply)
            .await
            .unwrap();
        assert!(outcome.changes.is_empty());
        assert!(outcome.events.is_empty());
    }
    let counts: (i64, i64) =
        sqlx::query_as("SELECT (SELECT count(*) FROM history), (SELECT count(*) FROM outbox)")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(counts, (0, 0));
}

#[sqlx::test]
async fn my_response_is_the_answer_of_the_caller_and_never_of_someone_else(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let third = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    for person in [&me, &other, &third] {
        join(&pool, team, person).await;
    }
    let accepted = meeting(&pool, team, "Probe", HOUR).await;
    let declined = meeting(&pool, team, "Konzert", 2 * HOUR).await;
    let unanswered = meeting(&pool, team, "Fest", 3 * HOUR).await;
    let answer = |appointment: Uuid, person: &Principal, status: ResponseStatus| {
        let pool = pool.clone();
        let person = person.id();
        async move {
            upsert_response(
                &mut pool.acquire().await.unwrap(),
                AppointmentId::new(appointment),
                person,
                status,
            )
            .await
            .unwrap();
        }
    };
    answer(accepted, &me, ResponseStatus::Accepted).await;
    answer(declined, &me, ResponseStatus::Declined).await;
    answer(accepted, &other, ResponseStatus::Declined).await;
    answer(unanswered, &other, ResponseStatus::Accepted).await;
    answer(declined, &third, ResponseStatus::Accepted).await;

    let listed = list(&frame, &me, false).await;
    assert_eq!(
        ids(&listed),
        [accepted, declined, unanswered].map(|id| id.to_string())
    );
    let mine: Vec<&Value> = listed["appointments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| &entry["my_response"])
        .collect();
    assert_eq!(mine, [&json!("accepted"), &json!("declined"), &Value::Null]);

    for (id, expected) in [
        (accepted, json!("accepted")),
        (declined, json!("declined")),
        (unanswered, Value::Null),
    ] {
        let detail = call(&frame, &me, "appointment.get", json!({ "id": id }))
            .await
            .unwrap();
        assert_eq!(detail["my_response"], expected);
    }
    let theirs = call(&frame, &other, "appointment.get", json!({ "id": accepted }))
        .await
        .unwrap();
    assert_eq!(theirs["my_response"], "declined");
}

#[sqlx::test]
async fn guest_has_no_response(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &guest).await;
    let id = meeting(&pool, team, "Probe", HOUR).await;

    let detail = call(&frame, &guest, "appointment.get", json!({ "id": id }))
        .await
        .unwrap();
    assert_eq!(detail["my_response"], Value::Null);
    assert_eq!(
        list(&frame, &guest, false).await["appointments"][0]["my_response"],
        Value::Null
    );
}

#[test]
fn operation_schema_snapshots() {
    let operations = Frame::describe();
    for name in ["appointment.list", "appointment.get"] {
        let operation = operations
            .as_array()
            .unwrap()
            .iter()
            .find(|operation| operation["name"] == name)
            .unwrap();
        insta::assert_json_snapshot!(name.replace('.', "_"), operation);
    }
}
