//! Operation `appointment.delete` (#289) über den Rahmen gegen echtes PostgreSQL.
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

async fn deletion_of(pool: &PgPool, appointment: Uuid) -> (bool, Option<Uuid>) {
    sqlx::query_as(
        "SELECT deleted_at IS NOT NULL, deletion_group_id FROM appointment WHERE id = $1",
    )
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

async fn delete(frame: &Frame, caller: &Principal, id: Uuid) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "appointment.delete",
        json!({ "id": id }),
        Run::Apply,
    )
    .await
}

#[sqlx::test]
async fn deletes_a_planned_appointment_with_history_and_event(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &caller,
            "appointment.delete",
            json!({ "id": id }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    assert_eq!(outcome.result, json!({ "id": id, "title": "Probe" }));
    let (deleted, group) = deletion_of(&pool, id).await;
    assert!(deleted);
    let group = group.expect("deletion_group_id is set");

    let history: (Uuid, String, String, Uuid, Uuid, Option<Uuid>) = sqlx::query_as(
        "SELECT actor, action, object_kind, object_id, correlation_id, bundle_id FROM history",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        history,
        (
            caller.id().uuid(),
            "appointment.delete".to_owned(),
            "appointment".to_owned(),
            id,
            correlation_id,
            Some(group),
        )
    );
    let event: (String, Value, Uuid) = sqlx::query_as("SELECT event, payload, actor FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        event,
        (
            "appointment.deleted".to_owned(),
            json!({ "id": id, "team_id": team, "deletion_group_id": group }),
            caller.id().uuid(),
        )
    );

    let get = call(
        &frame,
        &caller,
        "appointment.get",
        json!({ "id": id }),
        Run::Apply,
    )
    .await
    .unwrap_err();
    assert_eq!(get["code"], ErrorCode::NotFound.as_str());
    let listed = call(&frame, &caller, "appointment.list", json!({}), Run::Apply)
        .await
        .unwrap();
    assert_eq!(listed["appointments"], json!([]));
}

#[sqlx::test]
async fn a_cancelled_appointment_can_be_deleted_but_not_twice(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    call(
        &frame,
        &caller,
        "appointment.cancel",
        json!({ "id": id }),
        Run::Apply,
    )
    .await
    .unwrap();

    delete(&frame, &caller, id).await.unwrap();
    let history = count(&pool, "history").await;
    let outbox = count(&pool, "outbox").await;
    let error = delete(&frame, &caller, id).await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(error["params"], json!({}));
    assert_eq!(count(&pool, "history").await, history);
    assert_eq!(count(&pool, "outbox").await, outbox);
}

#[sqlx::test]
async fn a_past_appointment_can_be_deleted(pool: PgPool) {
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

    delete(&frame, &caller, id).await.unwrap();

    assert!(deletion_of(&pool, id).await.0);
}

#[sqlx::test]
async fn member_of_only_a_sub_team_cannot_delete_an_appointment_of_the_parent_team(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Chor", Some(parent)).await;
    insert_membership(&pool, &caller, child).await;
    let id = insert_appointment(&pool, parent).await;

    let error = delete(&frame, &caller, id).await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert!(!deletion_of(&pool, id).await.0);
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
        let error = delete(&frame, principal, id).await.unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{label}");
        assert_eq!(error["params"], json!({}), "{label}");
    }
    for appointment in [own, of_sibling, deleted_appointment] {
        assert_eq!(deletion_of(&pool, appointment).await, (false, None));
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
            "appointment.delete",
            json!({ "id": id }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result, json!({ "id": id, "title": "Probe" }));
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_eq!(deletion_of(&pool, id).await, (false, None));
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

/// Löschen und eine zweite Änderung desselben Termins laufen gleichzeitig. Jede Änderung
/// dauert wegen des Triggers 0,5 s, die zweite Operation liest den Bestand also sicher vor
/// dem Ende der ersten, sofern nichts sie aufhält. Mit Sperre endet sie entweder vor dem
/// Löschen (Ergebnis, dann gelöscht) oder danach mit `not_found`, nie mit einem Fehler
/// zwischen den Zuständen.
#[sqlx::test]
async fn concurrent_delete_and_cancel_or_update_end_with_exactly_one_outcome(pool: PgPool) {
    for other in ["appointment.cancel", "appointment.update"] {
        let (frame, caller) = frame_and_caller(&pool).await;
        let team = insert_team(&pool, "Jugendchor", None).await;
        insert_membership(&pool, &caller, team).await;
        let id = insert_appointment(&pool, team).await;
        sqlx::raw_sql(
            "CREATE OR REPLACE FUNCTION slow_update() RETURNS trigger LANGUAGE plpgsql AS \
             $$ BEGIN PERFORM pg_sleep(0.5); RETURN NEW; END $$; \
             DROP TRIGGER IF EXISTS slow_update ON appointment; \
             CREATE TRIGGER slow_update BEFORE UPDATE ON appointment \
             FOR EACH ROW EXECUTE FUNCTION slow_update();",
        )
        .execute(&pool)
        .await
        .unwrap();
        let params = if other == "appointment.update" {
            json!({ "id": id, "title": "Neu" })
        } else {
            json!({ "id": id })
        };

        let (deleted, changed) = tokio::join!(
            delete(&frame, &caller, id),
            call(&frame, &caller, other, params, Run::Apply),
        );

        deleted.unwrap();
        assert!(deletion_of(&pool, id).await.0, "{other}");
        let actions: Vec<String> =
            sqlx::query_scalar("SELECT action FROM history WHERE object_id = $1 ORDER BY id")
                .bind(id)
                .fetch_all(&pool)
                .await
                .unwrap();
        match changed {
            Ok(_) => assert_eq!(actions, [other, "appointment.delete"], "{other}"),
            Err(error) => {
                assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{other}");
                assert_eq!(actions, ["appointment.delete"], "{other}");
            }
        }
        sqlx::query("DELETE FROM history")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM outbox")
            .execute(&pool)
            .await
            .unwrap();
    }
}

/// Eine festgehaltene Transaktion ändert den Titel und hält die Terminzeile. Das Löschen muss
/// auf sie warten und den neuen Titel melden; ohne `FOR UPDATE` läse es den alten Titel und
/// löschte erst danach.
#[sqlx::test]
async fn delete_waits_for_a_pending_change_and_reports_its_result(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    let mut blocker = pool.begin().await.unwrap();
    sqlx::query("UPDATE appointment SET title = 'Neu' WHERE id = $1")
        .bind(id)
        .execute(&mut *blocker)
        .await
        .unwrap();
    let deleting = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { delete(&frame, &caller, id).await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;
    blocker.commit().await.unwrap();

    let result = deleting.await.unwrap().unwrap();
    assert_eq!(result, json!({ "id": id, "title": "Neu" }));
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
    panic!("no statement waited for the lock within five seconds");
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let delete = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "appointment.delete")
        .unwrap();
    insta::assert_json_snapshot!(delete);
}
