//! Operation `appointment.restore` (#412) über den Rahmen gegen echtes PostgreSQL.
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

async fn insert_appointment(pool: &PgPool, team: Uuid, status: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone, status) \
         VALUES ($1, 'meeting', 'Probe', now() + interval '1 day', now() + interval '2 days', \
                 'Europe/Berlin', $2) RETURNING id",
    )
    .bind(team)
    .bind(status)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Markiert den Termin als vor `days_ago` Tagen einzeln gelöscht und gibt die Gruppenkennung zurück.
async fn mark_deleted(pool: &PgPool, appointment: Uuid, days_ago: i32) -> Uuid {
    sqlx::query_scalar(
        "UPDATE appointment SET deleted_at = now() - make_interval(days => $2), \
         deletion_group_id = gen_random_uuid() WHERE id = $1 RETURNING deletion_group_id",
    )
    .bind(appointment)
    .bind(days_ago)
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

async fn state_of(pool: &PgPool, appointment: Uuid) -> (bool, Option<Uuid>, String) {
    sqlx::query_as(
        "SELECT deleted_at IS NOT NULL, deletion_group_id, status FROM appointment WHERE id = $1",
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

async fn restore(frame: &Frame, caller: &Principal, id: Uuid) -> Result<Value, Value> {
    call(
        frame,
        caller,
        "appointment.restore",
        json!({ "id": id }),
        Run::Apply,
    )
    .await
}

fn assert_not_found(error: &Value, label: &str) {
    assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{label}");
    assert_eq!(error["params"], json!({}), "{label}");
}

#[sqlx::test]
async fn restores_a_planned_and_a_cancelled_appointment_with_history_event_and_answers(
    pool: PgPool,
) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    insert_membership(&pool, &other, team).await;

    for status in ["planned", "cancelled"] {
        sqlx::query("DELETE FROM history")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM outbox")
            .execute(&pool)
            .await
            .unwrap();
        let id = insert_appointment(&pool, team, status).await;
        sqlx::query(
            "INSERT INTO response (appointment_id, person_id, status) VALUES ($1, $2, 'accepted')",
        )
        .bind(id)
        .bind(other.id().uuid())
        .execute(&pool)
        .await
        .unwrap();
        let group = mark_deleted(&pool, id, 1).await;
        let correlation_id = Uuid::new_v4();

        let outcome = frame
            .execute(
                &caller,
                "appointment.restore",
                json!({ "id": id }),
                correlation_id,
                Run::Apply,
            )
            .await
            .unwrap();

        assert!(outcome.applied, "{status}");
        assert_eq!(outcome.result, json!({ "id": id, "title": "Probe" }));
        assert_eq!(
            state_of(&pool, id).await,
            (false, None, status.to_owned()),
            "{status}"
        );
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
                "appointment.restore".to_owned(),
                "appointment".to_owned(),
                id,
                correlation_id,
                Some(group),
            ),
            "{status}"
        );
        let event: (String, Value, Uuid) =
            sqlx::query_as("SELECT event, payload, actor FROM outbox")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(
            event,
            (
                "appointment.restored".to_owned(),
                json!({ "id": id, "team_id": team, "deletion_group_id": group }),
                caller.id().uuid(),
            ),
            "{status}"
        );

        let got = call(
            &frame,
            &caller,
            "appointment.get",
            json!({ "id": id }),
            Run::Apply,
        )
        .await
        .unwrap();
        assert_eq!(got["status"], status);
        let summary = call(
            &frame,
            &caller,
            "response.summary",
            json!({ "appointment_id": id }),
            Run::Apply,
        )
        .await
        .unwrap();
        assert_eq!(summary["accepted"]["count"], 1, "{status}");
        assert_eq!(
            summary["accepted"]["people"][0]["id"],
            json!(other.id().uuid()),
            "{status}"
        );
    }
}

#[sqlx::test]
async fn an_appointment_deleted_with_its_team_cannot_be_fetched_alone(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team, "planned").await;
    call(
        &frame,
        &caller,
        "team.delete",
        json!({ "team_id": team }),
        Run::Apply,
    )
    .await
    .unwrap();
    let before = state_of(&pool, id).await;
    assert!(before.0);
    let history = count(&pool, "history").await;

    let error = restore(&frame, &caller, id).await.unwrap_err();

    assert_not_found(&error, "deleted team");
    assert_eq!(state_of(&pool, id).await, before);
    assert_eq!(count(&pool, "history").await, history);

    // `team.restore` (#411) setzt Team und Termine über dieselbe Gruppenkennung zurück;
    // danach ist der Termin lebend und `restore` hat nichts mehr zu tun.
    sqlx::query("UPDATE appointment SET deleted_at = NULL, deletion_group_id = NULL WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE team SET deleted_at = NULL, deletion_group_id = NULL WHERE id = $1")
        .bind(team)
        .execute(&pool)
        .await
        .unwrap();
    let error = restore(&frame, &caller, id).await.unwrap_err();
    assert_not_found(&error, "alive after the team came back");
}

#[sqlx::test]
async fn the_retention_period_ends_after_thirty_days(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let recent = insert_appointment(&pool, team, "planned").await;
    mark_deleted(&pool, recent, 29).await;
    let expired = insert_appointment(&pool, team, "planned").await;
    let group = mark_deleted(&pool, expired, 31).await;

    restore(&frame, &caller, recent).await.unwrap();
    let history = count(&pool, "history").await;
    let outbox = count(&pool, "outbox").await;
    let error = restore(&frame, &caller, expired).await.unwrap_err();

    assert_not_found(&error, "expired");
    assert_eq!(
        state_of(&pool, expired).await,
        (true, Some(group), "planned".to_owned())
    );
    assert_eq!(count(&pool, "history").await, history);
    assert_eq!(count(&pool, "outbox").await, outbox);
}

#[sqlx::test]
async fn member_of_only_a_sub_team_cannot_restore_an_appointment_of_the_parent_team(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Chor", Some(parent)).await;
    insert_membership(&pool, &caller, child).await;
    let id = insert_appointment(&pool, parent, "planned").await;
    mark_deleted(&pool, id, 1).await;

    let error = restore(&frame, &caller, id).await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert!(state_of(&pool, id).await.0);
}

#[sqlx::test]
async fn everyone_else_gets_the_same_not_found_without_writing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Chor", None).await;
    let sibling = insert_team(&pool, "Orchester", None).await;
    insert_membership(&pool, &caller, team).await;
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    insert_membership(&pool, &guest, team).await;
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let deleted = insert_appointment(&pool, team, "planned").await;
    mark_deleted(&pool, deleted, 1).await;
    let alive = insert_appointment(&pool, team, "planned").await;
    let of_sibling = insert_appointment(&pool, sibling, "planned").await;
    mark_deleted(&pool, of_sibling, 1).await;

    let attempts = [
        ("non-member", &other, deleted),
        ("guest", &guest, deleted),
        ("sibling team", &caller, of_sibling),
        ("alive appointment", &caller, alive),
        ("unknown appointment", &caller, Uuid::new_v4()),
    ];
    for (label, principal, id) in attempts {
        let error = restore(&frame, principal, id).await.unwrap_err();
        assert_not_found(&error, label);
    }
    assert!(state_of(&pool, deleted).await.0);
    assert!(state_of(&pool, of_sibling).await.0);
    assert!(!state_of(&pool, alive).await.0);
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

#[sqlx::test]
async fn dry_run_returns_the_result_without_writing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team, "planned").await;
    let group = mark_deleted(&pool, id, 1).await;

    let outcome = frame
        .execute(
            &caller,
            "appointment.restore",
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
    assert_eq!(
        state_of(&pool, id).await,
        (true, Some(group), "planned".to_owned())
    );
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

/// Eine festgehaltene Transaktion löscht das Team (hält dessen Zeile). Das Wiederherstellen
/// muss auf die Teamsperre warten und danach `not_found` melden; ohne die Sperre sähe es das
/// Team lebend und holte den Termin in ein gelöschtes Team zurück.
#[sqlx::test]
async fn restore_waits_for_a_concurrent_team_delete_and_then_reports_not_found(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team, "planned").await;
    let group = mark_deleted(&pool, id, 1).await;

    let mut blocker = pool.begin().await.unwrap();
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(team)
    .execute(&mut *blocker)
    .await
    .unwrap();
    let restoring = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { restore(&frame, &caller, id).await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;
    blocker.commit().await.unwrap();

    let error = restoring.await.unwrap().unwrap_err();
    assert_not_found(&error, "team deleted meanwhile");
    assert_eq!(
        state_of(&pool, id).await,
        (true, Some(group), "planned".to_owned())
    );
    assert_eq!(count(&pool, "history").await, 0);
}

/// Zweimal gleichzeitig wiederherstellen: Eine Transaktion hält das Team, beide Aufrufe warten
/// auf es. Genau einer schreibt Verlauf und Ereignis, der andere sieht den lebenden Termin.
#[sqlx::test]
async fn concurrent_restores_end_with_exactly_one_outcome(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team, "planned").await;
    mark_deleted(&pool, id, 1).await;

    let mut blocker = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM team WHERE id = $1 FOR UPDATE")
        .bind(team)
        .execute(&mut *blocker)
        .await
        .unwrap();
    let first = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { restore(&frame, &caller, id).await }
    });
    let second = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { restore(&frame, &caller, id).await }
    });
    wait_until_two_statements_wait_for_a_lock(&pool).await;
    blocker.commit().await.unwrap();

    let results = [first.await.unwrap(), second.await.unwrap()];
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    let error = results
        .iter()
        .find_map(|result| result.as_ref().err())
        .unwrap();
    assert_not_found(error, "second restore");
    assert_eq!(count(&pool, "history").await, 1);
    assert_eq!(count(&pool, "outbox").await, 1);
    assert!(!state_of(&pool, id).await.0);
}

async fn waiting_statements(pool: &PgPool) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM pg_stat_activity \
         WHERE datname = current_database() AND wait_event_type = 'Lock'",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn wait_until_a_statement_waits_for_a_lock(pool: &PgPool) {
    wait_for_waiting_statements(pool, 1).await;
}

async fn wait_until_two_statements_wait_for_a_lock(pool: &PgPool) {
    wait_for_waiting_statements(pool, 2).await;
}

async fn wait_for_waiting_statements(pool: &PgPool, expected: i64) {
    for _ in 0..100 {
        if waiting_statements(pool).await >= expected {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("fewer than {expected} statements waited for a lock within five seconds");
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let restore = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "appointment.restore")
        .unwrap();
    insta::assert_json_snapshot!(restore);
}
