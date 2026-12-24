//! Operation `history.list` (#414) über den Rahmen gegen echtes PostgreSQL. Voraussetzung:
//! `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, Error, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn new_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn join(pool: &PgPool, team: Uuid, member: &Principal) {
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(member.id().uuid())
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
}

async fn set_name(pool: &PgPool, person: &Principal, name: &str) {
    sqlx::query("UPDATE person SET display_name = $2 WHERE id = $1")
        .bind(person.id().uuid())
        .bind(name)
        .execute(pool)
        .await
        .unwrap();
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

async fn create_appointment(frame: &Frame, caller: &Principal, team: Uuid, title: &str) -> Uuid {
    let created = call(
        frame,
        caller,
        "appointment.create",
        json!({
            "team_id": team,
            "kind": "meeting",
            "title": title,
            "starts_local": "2027-01-15T18:30",
            "ends_local": "2027-01-15T20:00",
        }),
    )
    .await
    .unwrap();
    created["id"].as_str().unwrap().parse().unwrap()
}

async fn history_of(
    frame: &Frame,
    caller: &Principal,
    subject: Value,
    extra: Value,
) -> Result<Value, Error> {
    let mut params = json!({ "subject": subject });
    params
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    call(frame, caller, "history.list", params).await
}

fn actions(page: &Value) -> Vec<String> {
    page["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["action"].as_str().unwrap().to_owned())
        .collect()
}

fn ids(page: &Value) -> Vec<i64> {
    page["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_i64().unwrap())
        .collect()
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn insert_history(pool: &PgPool, actor: &Principal, action: &str, kind: &str, object: Uuid) {
    sqlx::query(
        "INSERT INTO history (actor, action, object_kind, object_id, correlation_id) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(actor.id().uuid())
    .bind(action)
    .bind(kind)
    .bind(object)
    .bind(Uuid::new_v4())
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test]
async fn appointment_history_lists_every_step_newest_first_with_actor(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let anna = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &me).await;
    join(&pool, team, &anna).await;
    set_name(&pool, &anna, "Anna").await;
    let appointment = create_appointment(&frame, &anna, team, "Probe").await;
    call(
        &frame,
        &anna,
        "appointment.update",
        json!({ "id": appointment, "title": "Generalprobe" }),
    )
    .await
    .unwrap();
    call(
        &frame,
        &anna,
        "appointment.cancel",
        json!({ "id": appointment }),
    )
    .await
    .unwrap();
    call(
        &frame,
        &anna,
        "appointment.reinstate",
        json!({ "id": appointment }),
    )
    .await
    .unwrap();
    call(
        &frame,
        &me,
        "response.set",
        json!({ "appointment_id": appointment, "status": "accepted" }),
    )
    .await
    .unwrap();

    let page = history_of(
        &frame,
        &me,
        json!({ "appointment": appointment }),
        json!({}),
    )
    .await
    .unwrap();

    assert_eq!(
        actions(&page),
        [
            "response.set",
            "appointment.reinstate",
            "appointment.cancel",
            "appointment.update",
            "appointment.create"
        ]
    );
    let mut sorted = ids(&page);
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(ids(&page), sorted);
    assert_eq!(page["truncated"], false);
    assert_eq!(page["next_before"], Value::Null);

    let answered = &page["entries"][0];
    assert_eq!(answered["object_kind"], "response");
    assert_eq!(answered["object_id"], appointment.to_string());
    assert_eq!(answered["object_name"], "Generalprobe");
    assert_eq!(answered["actor"]["id"], me.id().uuid().to_string());
    assert_eq!(answered["actor"]["kind"], "person");
    assert_eq!(answered["actor"]["display_name"], Value::Null);
    assert_eq!(answered["bundle_id"], Value::Null);
    assert!(answered["occurred_at"].as_str().unwrap().ends_with('Z'));

    let created = &page["entries"][4];
    assert_eq!(created["object_kind"], "appointment");
    assert_eq!(created["actor"]["id"], anna.id().uuid().to_string());
    assert_eq!(created["actor"]["display_name"], "Anna");
}

#[sqlx::test]
async fn a_deleted_and_restored_appointment_keeps_its_steps(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &me).await;
    let appointment = create_appointment(&frame, &me, team, "Probe").await;
    call(
        &frame,
        &me,
        "appointment.delete",
        json!({ "id": appointment }),
    )
    .await
    .unwrap();

    let error = history_of(
        &frame,
        &me,
        json!({ "appointment": appointment }),
        json!({}),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);

    // Die Wiederherstellung gibt es noch nicht als Operation (Story #35); der Eintrag steht
    // für das, was sie später schreibt.
    sqlx::query("UPDATE appointment SET deleted_at = NULL, deletion_group_id = NULL WHERE id = $1")
        .bind(appointment)
        .execute(&pool)
        .await
        .unwrap();
    insert_history(
        &pool,
        &me,
        "appointment.restore",
        "appointment",
        appointment,
    )
    .await;
    let page = history_of(
        &frame,
        &me,
        json!({ "appointment": appointment }),
        json!({}),
    )
    .await
    .unwrap();
    assert_eq!(
        actions(&page),
        [
            "appointment.restore",
            "appointment.delete",
            "appointment.create"
        ]
    );
    assert!(page["entries"][1]["bundle_id"].is_string());
}

#[sqlx::test]
async fn team_history_holds_team_and_appointments_but_not_sub_teams_or_others(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    let sub = new_team(&pool, "Alt", Some(team)).await;
    let other = new_team(&pool, "Orchester", None).await;
    for t in [team, sub, other] {
        join(&pool, t, &me).await;
    }
    call(
        &frame,
        &me,
        "team.rename",
        json!({ "team_id": team, "name": "Kammerchor" }),
    )
    .await
    .unwrap();
    let kept = create_appointment(&frame, &me, team, "Probe").await;
    call(
        &frame,
        &me,
        "response.set",
        json!({ "appointment_id": kept, "status": "declined" }),
    )
    .await
    .unwrap();
    let removed = create_appointment(&frame, &me, team, "Alt-Termin").await;
    call(&frame, &me, "appointment.delete", json!({ "id": removed }))
        .await
        .unwrap();
    let in_sub = create_appointment(&frame, &me, sub, "Unterteam").await;
    call(
        &frame,
        &me,
        "team.rename",
        json!({ "team_id": sub, "name": "Alte" }),
    )
    .await
    .unwrap();
    create_appointment(&frame, &me, other, "Fremd").await;

    let page = history_of(&frame, &me, json!({ "team": team }), json!({}))
        .await
        .unwrap();

    assert_eq!(
        actions(&page),
        [
            "appointment.delete",
            "appointment.create",
            "response.set",
            "appointment.create",
            "team.rename"
        ]
    );
    let entries = page["entries"].as_array().unwrap();
    assert!(
        entries
            .iter()
            .all(|entry| entry["object_id"] != in_sub.to_string())
    );
    assert_eq!(entries[0]["object_name"], "Alt-Termin");
    assert_eq!(entries[4]["object_kind"], "team");
    assert_eq!(entries[4]["object_name"], "Kammerchor");
    assert_eq!(entries[2]["object_kind"], "response");
    assert_eq!(entries[2]["object_name"], "Probe");

    let sub_page = history_of(&frame, &me, json!({ "team": sub }), json!({}))
        .await
        .unwrap();
    assert_eq!(actions(&sub_page), ["team.rename", "appointment.create"]);
}

#[sqlx::test]
async fn paginates_120_entries_without_gaps(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &me).await;
    for _ in 0..120 {
        insert_history(&pool, &me, "team.rename", "team", team).await;
    }

    let first = history_of(&frame, &me, json!({ "team": team }), json!({}))
        .await
        .unwrap();
    assert_eq!(first["entries"].as_array().unwrap().len(), 50);
    assert_eq!(first["truncated"], true);
    let mut all = ids(&first);
    assert_eq!(first["next_before"], *all.last().unwrap());

    let second = history_of(
        &frame,
        &me,
        json!({ "team": team }),
        json!({ "before": first["next_before"] }),
    )
    .await
    .unwrap();
    assert_eq!(second["entries"].as_array().unwrap().len(), 50);
    assert_eq!(second["truncated"], true);
    all.extend(ids(&second));

    let third = history_of(
        &frame,
        &me,
        json!({ "team": team }),
        json!({ "before": second["next_before"] }),
    )
    .await
    .unwrap();
    assert_eq!(third["entries"].as_array().unwrap().len(), 20);
    assert_eq!(third["truncated"], false);
    assert_eq!(third["next_before"], Value::Null);
    all.extend(ids(&third));

    let mut expected: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM history WHERE object_id = $1 ORDER BY id DESC")
            .bind(team)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(all, expected);
    expected.dedup();
    assert_eq!(expected.len(), 120);
}

#[sqlx::test]
async fn the_same_pages_come_for_an_appointment(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &me).await;
    let appointment = create_appointment(&frame, &me, team, "Probe").await;
    for _ in 0..6 {
        insert_history(&pool, &me, "appointment.update", "appointment", appointment).await;
    }
    let first = history_of(
        &frame,
        &me,
        json!({ "appointment": appointment }),
        json!({ "limit": 4 }),
    )
    .await
    .unwrap();
    assert_eq!(first["entries"].as_array().unwrap().len(), 4);
    assert_eq!(first["truncated"], true);
    let second = history_of(
        &frame,
        &me,
        json!({ "appointment": appointment }),
        json!({ "limit": 4, "before": first["next_before"] }),
    )
    .await
    .unwrap();
    assert_eq!(second["entries"].as_array().unwrap().len(), 3);
    assert_eq!(second["truncated"], false);
}

#[sqlx::test]
async fn limit_outside_one_to_one_hundred_is_a_validation_error(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &me).await;
    for limit in [0, 101, 1000] {
        let error = history_of(
            &frame,
            &me,
            json!({ "team": team }),
            json!({ "limit": limit }),
        )
        .await
        .unwrap_err();
        assert_eq!(error.code, ErrorCode::ValidationError, "limit {limit}");
    }
    for limit in [1, 100] {
        history_of(
            &frame,
            &me,
            json!({ "team": team }),
            json!({ "limit": limit }),
        )
        .await
        .unwrap();
    }
}

#[sqlx::test]
async fn everyone_else_gets_not_found(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let stranger = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let parent_member = frame.test_actor(ActorKind::Person).await.unwrap();
    let parent = new_team(&pool, "Verein", None).await;
    let team = new_team(&pool, "Chor", Some(parent)).await;
    let gone = new_team(&pool, "Weg", None).await;
    join(&pool, team, &me).await;
    join(&pool, parent, &parent_member).await;
    join(&pool, gone, &me).await;
    let appointment = create_appointment(&frame, &me, team, "Probe").await;
    let doomed = create_appointment(&frame, &me, team, "Weg").await;
    call(&frame, &me, "appointment.delete", json!({ "id": doomed }))
        .await
        .unwrap();
    call(&frame, &me, "team.delete", json!({ "team_id": gone }))
        .await
        .unwrap();

    for (caller, subject) in [
        (&stranger, json!({ "team": team })),
        (&stranger, json!({ "appointment": appointment })),
        (&guest, json!({ "team": team })),
        (&parent_member, json!({ "team": team })),
        (&parent_member, json!({ "appointment": appointment })),
        (&me, json!({ "team": gone })),
        (&me, json!({ "appointment": doomed })),
        (&me, json!({ "team": Uuid::new_v4() })),
        (&me, json!({ "appointment": Uuid::new_v4() })),
    ] {
        let error = history_of(&frame, caller, subject.clone(), json!({}))
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::NotFound, "{subject}");
        assert!(error.params.is_empty(), "{subject}");
    }
    // Die Mitgliedschaft wird vor dem Limit geprüft: kein Hinweis auf Parameter.
    let error = history_of(
        &frame,
        &stranger,
        json!({ "team": team }),
        json!({ "limit": 0 }),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
}

#[sqlx::test]
async fn a_member_of_a_sub_team_reads_the_history_of_the_parent_team(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let sub_member = frame.test_actor(ActorKind::Person).await.unwrap();
    let parent = new_team(&pool, "Verein", None).await;
    let sub = new_team(&pool, "Chor", Some(parent)).await;
    join(&pool, parent, &me).await;
    join(&pool, sub, &sub_member).await;
    create_appointment(&frame, &me, parent, "Hauptversammlung").await;

    let page = history_of(&frame, &sub_member, json!({ "team": parent }), json!({}))
        .await
        .unwrap();
    assert_eq!(actions(&page), ["appointment.create"]);
}

#[sqlx::test]
async fn reading_writes_no_history_and_no_event(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(&pool, "Chor", None).await;
    join(&pool, team, &me).await;
    create_appointment(&frame, &me, team, "Probe").await;
    let history = count(&pool, "history").await;
    let outbox = count(&pool, "outbox").await;

    history_of(&frame, &me, json!({ "team": team }), json!({}))
        .await
        .unwrap();

    assert_eq!(count(&pool, "history").await, history);
    assert_eq!(count(&pool, "outbox").await, outbox);
}

#[sqlx::test]
async fn subject_must_name_exactly_one_object(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let id = Uuid::new_v4();
    for subject in [
        json!({}),
        json!({ "team": id, "appointment": id }),
        json!("team"),
    ] {
        let error = history_of(&frame, &me, subject.clone(), json!({}))
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::InvalidParams, "{subject}");
    }
}
