//! Operation `appointment.reinstate` (#357) über den Rahmen gegen echtes PostgreSQL.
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
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone, status) \
         VALUES ($1, 'meeting', 'Probe', now() + interval '1 day', now() + interval '2 days', \
                 'Europe/Berlin', 'cancelled') RETURNING id",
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

async fn reinstate(frame: &Frame, caller: &Principal, id: Uuid, run: Run) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "appointment.reinstate",
        json!({ "id": id }),
        run,
    )
    .await
}

#[sqlx::test]
async fn reinstates_a_cancelled_appointment_with_history_and_event(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &caller,
            "appointment.reinstate",
            json!({ "id": id }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    assert_eq!(outcome.result["id"], json!(id));
    assert_eq!(outcome.result["status"], "planned");
    assert_eq!(outcome.result["team_name"], "Jugendchor");
    assert_eq!(status_of(&pool, id).await, "planned");

    let history: (Uuid, String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id, correlation_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            caller.id().uuid(),
            "appointment.reinstate".to_owned(),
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
            "appointment.reinstated".to_owned(),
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
    assert_eq!(detail["status"], "planned");
    let listed = call(&frame, &caller, "appointment.list", json!({}), Run::Apply)
        .await
        .unwrap();
    assert_eq!(listed["appointments"][0]["id"], json!(id));
    assert_eq!(listed["appointments"][0]["status"], "planned");
}

#[sqlx::test]
async fn reinstating_twice_changes_nothing_the_second_time(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    let first = reinstate(&frame, &caller, id, Run::Apply).await.unwrap();
    let second = reinstate(&frame, &caller, id, Run::Apply).await.unwrap();

    assert_eq!(first, second);
    assert_eq!(count(&pool, "history").await, 1);
    assert_eq!(count(&pool, "outbox").await, 1);
}

#[sqlx::test]
async fn a_past_cancelled_appointment_can_be_reinstated(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    sqlx::query(
        "UPDATE appointment SET starts_at = now() - interval '3 days', \
         ends_at = now() - interval '2 days' WHERE id = $1",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();

    let result = reinstate(&frame, &caller, id, Run::Apply).await.unwrap();

    assert_eq!(result["status"], "planned");
}

#[sqlx::test]
async fn a_deadline_can_be_reinstated(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, time_zone, status) \
         VALUES ($1, 'deadline', 'Frist', now() + interval '1 day', 'Europe/Berlin', \
                 'cancelled') RETURNING id",
    )
    .bind(team)
    .fetch_one(&pool)
    .await
    .unwrap();

    let result = reinstate(&frame, &caller, id, Run::Apply).await.unwrap();

    assert_eq!(result["status"], "planned");
    assert_eq!(result["kind"], "deadline");
}

#[sqlx::test]
async fn a_reinstated_appointment_can_be_updated_cancelled_again_and_deleted(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    reinstate(&frame, &caller, id, Run::Apply).await.unwrap();

    let updated = call(
        &frame,
        &caller,
        "appointment.update",
        json!({ "id": id, "title": "Neu" }),
        Run::Apply,
    )
    .await
    .unwrap();
    assert_eq!(updated["title"], "Neu");
    assert_eq!(updated["status"], "planned");

    let cancelled = call(
        &frame,
        &caller,
        "appointment.cancel",
        json!({ "id": id }),
        Run::Apply,
    )
    .await
    .unwrap();
    assert_eq!(cancelled["status"], "cancelled");
    reinstate(&frame, &caller, id, Run::Apply).await.unwrap();

    call(
        &frame,
        &caller,
        "appointment.delete",
        json!({ "id": id }),
        Run::Apply,
    )
    .await
    .unwrap();
    let error = reinstate(&frame, &caller, id, Run::Apply)
        .await
        .unwrap_err();
    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
}

#[sqlx::test]
async fn member_of_only_a_sub_team_cannot_reinstate_an_appointment_of_the_parent_team(
    pool: PgPool,
) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Chor", Some(parent)).await;
    insert_membership(&pool, &caller, child).await;
    let id = insert_appointment(&pool, parent).await;

    let error = reinstate(&frame, &caller, id, Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(status_of(&pool, id).await, "cancelled");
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
    let deleted_team_appointment = insert_appointment(&pool, deleted).await;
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
    let deleted_appointment = insert_appointment(&pool, member_of).await;
    sqlx::query(
        "UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() \
         WHERE id = $1",
    )
    .bind(deleted_appointment)
    .execute(&pool)
    .await
    .unwrap();

    let attempts = [
        ("sibling team", &caller, of_sibling),
        ("deleted team", &caller, deleted_team_appointment),
        ("deleted appointment", &caller, deleted_appointment),
        ("unknown appointment", &caller, Uuid::new_v4()),
        ("non-member", &other, own),
        ("guest", &guest, own),
    ];
    for (label, principal, id) in attempts {
        let error = reinstate(&frame, principal, id, Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{label}");
        assert_eq!(error["params"], json!({}), "{label}");
    }
    for appointment in [
        own,
        of_sibling,
        deleted_team_appointment,
        deleted_appointment,
    ] {
        assert_eq!(status_of(&pool, appointment).await, "cancelled");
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
            "appointment.reinstate",
            json!({ "id": id }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result["status"], "planned");
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_eq!(status_of(&pool, id).await, "cancelled");
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

/// Eine festgehaltene Transaktion hält die Terminzeile (wie ein gleichzeitiges Absagen oder
/// Löschen, das noch nicht abgeschlossen ist). Das Zurücknehmen muss warten und danach den
/// neuen Stand sehen; ohne `FOR UPDATE` läse es den alten Status.
#[sqlx::test]
async fn reinstate_waits_for_a_concurrent_delete_and_then_reports_not_found(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    let mut blocker = pool.begin().await.unwrap();
    sqlx::query(
        "UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() \
         WHERE id = $1",
    )
    .bind(id)
    .execute(&mut *blocker)
    .await
    .unwrap();
    let reinstating = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { reinstate(&frame, &caller, id, Run::Apply).await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;
    blocker.commit().await.unwrap();

    let error = reinstating.await.unwrap().unwrap_err();
    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(status_of(&pool, id).await, "cancelled");
    assert_eq!(count(&pool, "history").await, 0);
}

/// Eine festgehaltene Transaktion sagt den Termin ab und hält die Zeile. Das Zurücknehmen muss
/// warten, danach den abgesagten Stand lesen und auf `planned` zurücksetzen (ein Verlaufseintrag);
/// ohne `FOR UPDATE` läse es den alten Status `planned` und täte nichts.
#[sqlx::test]
async fn reinstate_waits_for_a_concurrent_cancel_and_applies_afterwards(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    sqlx::query("UPDATE appointment SET status = 'planned' WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    let mut blocker = pool.begin().await.unwrap();
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(id)
        .execute(&mut *blocker)
        .await
        .unwrap();
    let reinstating = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { reinstate(&frame, &caller, id, Run::Apply).await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;
    blocker.commit().await.unwrap();

    let result = reinstating.await.unwrap().unwrap();
    assert_eq!(result["status"], "planned");
    assert_eq!(status_of(&pool, id).await, "planned");
    assert_eq!(count(&pool, "history").await, 1);
}

/// Umgekehrt: Das Zurücknehmen hält die Sperren (Trigger verzögert den Schreibzugriff), das
/// gleichzeitige Löschen muss warten. Am Ende steht der Termin gelöscht da, beide Verläufe
/// stehen in dieser Reihenfolge.
#[sqlx::test]
async fn concurrent_reinstate_and_delete_end_with_exactly_one_outcome(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    sqlx::raw_sql(
        "CREATE OR REPLACE FUNCTION slow_update() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN PERFORM pg_sleep(0.5); RETURN NEW; END $$; \
         CREATE TRIGGER slow_update BEFORE UPDATE ON appointment \
         FOR EACH ROW EXECUTE FUNCTION slow_update();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let (reinstated, deleted) = tokio::join!(
        reinstate(&frame, &caller, id, Run::Apply),
        call(
            &frame,
            &caller,
            "appointment.delete",
            json!({ "id": id }),
            Run::Apply,
        ),
    );

    let actions: Vec<String> =
        sqlx::query_scalar("SELECT action FROM history WHERE object_id = $1 ORDER BY id")
            .bind(id)
            .fetch_all(&pool)
            .await
            .unwrap();
    let is_deleted: bool =
        sqlx::query_scalar("SELECT deleted_at IS NOT NULL FROM appointment WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(is_deleted);
    match (reinstated, deleted) {
        (Ok(_), Ok(_)) => assert_eq!(actions, ["appointment.reinstate", "appointment.delete"]),
        (Err(error), Ok(_)) => {
            assert_eq!(error["code"], ErrorCode::NotFound.as_str());
            assert_eq!(actions, ["appointment.delete"]);
        }
        other => panic!("unexpected outcome: {other:?}"),
    }
}

async fn wait_until_a_statement_waits_for_a_lock(pool: &PgPool) {
    for _ in 0..100 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity \
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        if waiting > 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("no statement is waiting for a lock");
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let reinstate = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "appointment.reinstate")
        .unwrap();
    insta::assert_json_snapshot!(reinstate);
}
