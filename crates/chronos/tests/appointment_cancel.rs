//! Operation `appointment.cancel` (#249) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit die Operation im Verzeichnis der Operationen steht.
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn frame_and_caller(pool: &PgPool) -> (Frame, Principal) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let caller = frame.test_actor(ActorKind::Person).await.unwrap();
    (frame, caller)
}

async fn insert_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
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

async fn insert_appointment(pool: &PgPool, team: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, 'meeting', 'Probe', now() + interval '1 day', now() + interval '2 days', \
                 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn status_of(pool: &PgPool, appointment: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM appointment WHERE id = $1")
        .bind(appointment)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn call(
    frame: &Frame,
    caller: &Principal,
    name: &str,
    params: Value,
    run: Run,
) -> Result<Value, Value> {
    frame
        .execute(caller, name, params, Uuid::new_v4(), run)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn cancel(frame: &Frame, caller: &Principal, id: Uuid, run: Run) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "appointment.cancel",
        json!({ "id": id }),
        run,
    )
    .await
}

#[sqlx::test]
async fn cancels_a_planned_appointment_with_history_and_event(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &caller,
            "appointment.cancel",
            json!({ "id": id }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    assert_eq!(outcome.result["id"], json!(id));
    assert_eq!(outcome.result["status"], "cancelled");
    assert_eq!(outcome.result["team_name"], "Jugendchor");
    assert_eq!(status_of(&pool, id).await, "cancelled");

    let history: (Uuid, String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id, correlation_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            caller.id().uuid(),
            "appointment.cancel".to_owned(),
            "appointment".to_owned(),
            id,
            correlation_id,
        )
    );
    let event: (String, Value, Uuid) = sqlx::query_as("SELECT event, payload, actor FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        event,
        (
            "appointment.cancelled".to_owned(),
            json!({ "id": id, "team_id": team }),
            caller.id().uuid(),
        )
    );

    let detail = call(
        &frame,
        &caller,
        "appointment.get",
        json!({ "id": id }),
        Run::Apply,
    )
    .await
    .unwrap();
    assert_eq!(detail["status"], "cancelled");
    let listed = call(&frame, &caller, "appointment.list", json!({}), Run::Apply)
        .await
        .unwrap();
    assert_eq!(listed["appointments"][0]["id"], json!(id));
    assert_eq!(listed["appointments"][0]["status"], "cancelled");
}

#[sqlx::test]
async fn cancelling_twice_changes_nothing_the_second_time(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    let first = cancel(&frame, &caller, id, Run::Apply).await.unwrap();
    let second = cancel(&frame, &caller, id, Run::Apply).await.unwrap();

    assert_eq!(first, second);
    assert_eq!(count(&pool, "history").await, 1);
    assert_eq!(count(&pool, "outbox").await, 1);
}

#[sqlx::test]
async fn a_cancelled_appointment_cannot_be_changed_with_update(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    cancel(&frame, &caller, id, Run::Apply).await.unwrap();

    let error = call(
        &frame,
        &caller,
        "appointment.update",
        json!({ "id": id, "title": "Neu" }),
        Run::Apply,
    )
    .await
    .unwrap_err();

    assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
    assert_eq!(error["params"]["field"], "status");
    assert_eq!(error["params"]["reason"], "cancelled");
    assert_eq!(count(&pool, "history").await, 1);
}

#[sqlx::test]
async fn member_of_only_a_sub_team_gets_not_found_for_the_parent_team(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Chor", Some(parent)).await;
    insert_membership(&pool, &caller, child).await;
    let id = insert_appointment(&pool, parent).await;

    let error = cancel(&frame, &caller, id, Run::Apply).await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(status_of(&pool, id).await, "planned");
}

#[sqlx::test]
async fn everyone_else_gets_the_same_not_found(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let member_of = insert_team(&pool, "Chor", Some(parent)).await;
    let sibling = insert_team(&pool, "Orchester", Some(parent)).await;
    insert_membership(&pool, &caller, member_of).await;
    let deleted = insert_team(&pool, "Alt", None).await;
    insert_membership(&pool, &caller, deleted).await;
    let deleted_appointment = insert_appointment(&pool, deleted).await;
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(deleted)
    .execute(&pool)
    .await
    .unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    insert_membership(&pool, &guest, member_of).await;
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let own = insert_appointment(&pool, member_of).await;
    let of_sibling = insert_appointment(&pool, sibling).await;

    let attempts = [
        ("sibling team", &caller, of_sibling),
        ("deleted team", &caller, deleted_appointment),
        ("unknown appointment", &caller, Uuid::new_v4()),
        ("non-member", &other, own),
        ("guest", &guest, own),
    ];
    for (label, principal, id) in attempts {
        let error = cancel(&frame, principal, id, Run::Apply).await.unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{label}");
        assert_eq!(error["params"], json!({}), "{label}");
    }
    for appointment in [own, of_sibling, deleted_appointment] {
        assert_eq!(status_of(&pool, appointment).await, "planned");
    }
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

#[sqlx::test]
async fn dry_run_returns_the_result_without_writing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    let outcome = frame
        .execute(
            &caller,
            "appointment.cancel",
            json!({ "id": id }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result["status"], "cancelled");
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_eq!(status_of(&pool, id).await, "planned");
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let cancel = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "appointment.cancel")
        .unwrap();
    insta::assert_json_snapshot!(cancel);
}
