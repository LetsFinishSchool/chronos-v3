//! Operation `response.set` (#301) über den Rahmen gegen echtes PostgreSQL.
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

/// Ein Treffen, das morgen beginnt.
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
        "response" => "SELECT count(*) FROM response",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn stored_status(pool: &PgPool, appointment: Uuid, person: &Principal) -> Option<String> {
    sqlx::query_scalar("SELECT status FROM response WHERE appointment_id = $1 AND person_id = $2")
        .bind(appointment)
        .bind(person.id().uuid())
        .fetch_optional(pool)
        .await
        .unwrap()
}

async fn call(frame: &Frame, caller: &Principal, params: Value, run: Run) -> Result<Value, Value> {
    frame
        .execute(caller, "response.set", params, Uuid::new_v4(), run)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn set(
    frame: &Frame,
    caller: &Principal,
    appointment: Uuid,
    status: &str,
) -> Result<Value, Value> {
    call(
        frame,
        caller,
        json!({ "appointment_id": appointment, "status": status }),
        Run::Apply,
    )
    .await
}

#[sqlx::test]
async fn accepts_declines_and_accepts_again_with_history_and_event_each_time(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    for (status, previous) in [
        ("accepted", Value::Null),
        ("declined", json!("accepted")),
        ("accepted", json!("declined")),
    ] {
        let result = set(&frame, &caller, id, status).await.unwrap();
        assert_eq!(result, json!({ "appointment_id": id, "status": status }));
        assert_eq!(
            stored_status(&pool, id, &caller).await.as_deref(),
            Some(status)
        );
        let event: (String, Value, Uuid) =
            sqlx::query_as("SELECT event, payload, actor FROM outbox ORDER BY id DESC LIMIT 1")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(
            event,
            (
                "response.set".to_owned(),
                json!({
                    "appointment_id": id,
                    "team_id": team,
                    "person_id": caller.id().uuid(),
                    "status": status,
                    "previous_status": previous,
                }),
                caller.id().uuid(),
            )
        );
    }

    assert_eq!(count(&pool, "history").await, 3);
    assert_eq!(count(&pool, "outbox").await, 3);
    let history: Vec<(Uuid, String, String, Uuid)> =
        sqlx::query_as("SELECT actor, action, object_kind, object_id FROM history ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    let entry = |action: &str| {
        (
            caller.id().uuid(),
            action.to_owned(),
            "response".to_owned(),
            id,
        )
    };
    assert_eq!(
        history,
        [
            entry("response.accepted"),
            entry("response.declined"),
            entry("response.accepted"),
        ]
    );
}

#[sqlx::test]
async fn the_same_status_again_writes_nothing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    set(&frame, &caller, id, "declined").await.unwrap();

    let result = set(&frame, &caller, id, "declined").await.unwrap();

    assert_eq!(
        result,
        json!({ "appointment_id": id, "status": "declined" })
    );
    assert_eq!(count(&pool, "history").await, 1);
    assert_eq!(count(&pool, "outbox").await, 1);
}

#[sqlx::test]
async fn member_of_only_a_sub_team_cannot_respond_to_an_appointment_of_the_parent_team(
    pool: PgPool,
) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Chor", Some(parent)).await;
    insert_membership(&pool, &caller, child).await;
    let id = insert_appointment(&pool, parent).await;

    let error = set(&frame, &caller, id, "accepted").await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(stored_status(&pool, id, &caller).await, None);
}

#[sqlx::test]
async fn two_people_respond_to_the_same_appointment_without_overwriting_each_other(pool: PgPool) {
    let (frame, first) = frame_and_caller(&pool).await;
    let second = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &first, team).await;
    insert_membership(&pool, &second, team).await;
    let id = insert_appointment(&pool, team).await;

    set(&frame, &first, id, "accepted").await.unwrap();
    set(&frame, &second, id, "declined").await.unwrap();

    assert_eq!(count(&pool, "response").await, 2);
    assert_eq!(
        stored_status(&pool, id, &first).await.as_deref(),
        Some("accepted")
    );
    assert_eq!(
        stored_status(&pool, id, &second).await.as_deref(),
        Some("declined")
    );
}

#[sqlx::test]
async fn everyone_else_gets_the_same_not_found_without_writing(pool: PgPool) {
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
        let error = set(&frame, principal, id, "accepted").await.unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{label}");
        assert_eq!(error["params"], json!({}), "{label}");
    }
    // Auch mit ungültigem Status erfährt ein Nichtmitglied nur `not_found`.
    let error = set(&frame, &other, own, "maybe").await.unwrap_err();
    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(count(&pool, "response").await, 0);
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

#[sqlx::test]
async fn refuses_deadlines_cancelled_and_started_appointments_and_unknown_status(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let deadline: Uuid = sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, time_zone) \
         VALUES ($1, 'deadline', 'Frist', now() + interval '1 day', 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .fetch_one(&pool)
    .await
    .unwrap();
    let cancelled = insert_appointment(&pool, team).await;
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(cancelled)
        .execute(&pool)
        .await
        .unwrap();
    let started = insert_appointment(&pool, team).await;
    sqlx::query(
        "UPDATE appointment SET starts_at = now() - interval '1 hour', \
         ends_at = now() + interval '1 hour' WHERE id = $1",
    )
    .bind(started)
    .execute(&pool)
    .await
    .unwrap();
    let open = insert_appointment(&pool, team).await;

    let cases = [
        (deadline, "accepted", "appointment", "no_response"),
        (cancelled, "accepted", "appointment", "cancelled"),
        (started, "accepted", "appointment", "started"),
        (open, "open", "status", "unknown"),
        (open, "", "status", "unknown"),
        (open, "Accepted", "status", "unknown"),
    ];
    for (id, status, field, reason) in cases {
        let error = set(&frame, &caller, id, status).await.unwrap_err();
        assert_eq!(
            error["code"],
            ErrorCode::ValidationError.as_str(),
            "{status} {reason}"
        );
        assert_eq!(error["params"], json!({ "field": field, "reason": reason }));
    }
    assert_eq!(count(&pool, "response").await, 0);
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

#[sqlx::test]
async fn a_started_appointment_keeps_the_existing_response(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    set(&frame, &caller, id, "accepted").await.unwrap();
    sqlx::query("UPDATE appointment SET starts_at = now() - interval '1 minute' WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    let error = set(&frame, &caller, id, "declined").await.unwrap_err();

    assert_eq!(error["params"]["reason"], "started");
    assert_eq!(
        stored_status(&pool, id, &caller).await.as_deref(),
        Some("accepted")
    );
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
            "response.set",
            json!({ "appointment_id": id, "status": "accepted" }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(
        outcome.result,
        json!({ "appointment_id": id, "status": "accepted" })
    );
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_eq!(count(&pool, "response").await, 0);
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

/// Eine festgehaltene Transaktion hält die Terminzeile (`FOR UPDATE`, wie `cancel` sie nimmt).
/// `response.set` muss warten und nach dem Commit das Absagen sehen; ohne `FOR SHARE` auf dem
/// Termin schriebe es eine Antwort auf einen abgesagten Termin.
#[sqlx::test]
async fn set_waits_for_a_pending_cancel_and_then_refuses(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    let mut blocker = pool.begin().await.unwrap();
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(id)
        .execute(&mut *blocker)
        .await
        .unwrap();
    let setting = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { set(&frame, &caller, id, "accepted").await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;
    blocker.commit().await.unwrap();

    let error = setting.await.unwrap().unwrap_err();
    assert_eq!(
        error["params"],
        json!({ "field": "appointment", "reason": "cancelled" })
    );
    assert_eq!(count(&pool, "response").await, 0);
}

/// Wie oben mit dem Löschen: eine festgehaltene Transaktion löscht den Termin, `response.set`
/// wartet und endet danach mit `not_found`.
#[sqlx::test]
async fn set_waits_for_a_pending_delete_and_then_reports_not_found(pool: PgPool) {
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
    let setting = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { set(&frame, &caller, id, "accepted").await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;
    blocker.commit().await.unwrap();

    let error = setting.await.unwrap().unwrap_err();
    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(count(&pool, "response").await, 0);
}

/// Umgekehrt: `response.set` hält die Sperren, `appointment.cancel` muss warten. Das Absagen
/// endet danach regulär, und es gibt nie eine Antwort auf einen schon abgesagten Termin.
#[sqlx::test]
async fn concurrent_set_and_cancel_or_delete_end_with_exactly_one_outcome(pool: PgPool) {
    for other in ["appointment.cancel", "appointment.delete"] {
        let (frame, caller) = frame_and_caller(&pool).await;
        let team = insert_team(&pool, "Jugendchor", None).await;
        insert_membership(&pool, &caller, team).await;
        let id = insert_appointment(&pool, team).await;

        let (response, changed) = tokio::join!(
            set(&frame, &caller, id, "accepted"),
            frame.execute(
                &caller,
                other,
                json!({ "id": id }),
                Uuid::new_v4(),
                Run::Apply
            ),
        );

        changed.unwrap_or_else(|error| panic!("{other}: {error:?}"));
        let actions: Vec<String> =
            sqlx::query_scalar("SELECT action FROM history WHERE object_id = $1 ORDER BY id")
                .bind(id)
                .fetch_all(&pool)
                .await
                .unwrap();
        match response {
            Ok(_) => {
                assert_eq!(actions, ["response.accepted", other], "{other}");
                assert_eq!(
                    stored_status(&pool, id, &caller).await.as_deref(),
                    Some("accepted")
                );
            }
            Err(error) => {
                let expected = if other == "appointment.cancel" {
                    json!({ "field": "appointment", "reason": "cancelled" })
                } else {
                    json!({})
                };
                assert_eq!(error["params"], expected, "{other}");
            }
        }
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
    panic!("no statement waited for the lock within five seconds");
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let set = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "response.set")
        .unwrap();
    insta::assert_json_snapshot!(set);
}

/// Rückmeldungen hängen am Termin und haben keinen eigenen Löschzustand (#199): Nach dem Löschen
/// des Termins oder seines Teams ist keine Operation mehr erreichbar, die sie liefert oder ändert.
#[sqlx::test]
async fn responses_of_deleted_appointments_and_teams_are_unreachable(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let alone = insert_team(&pool, "Chor", None).await;
    let whole = insert_team(&pool, "Band", None).await;
    for team in [alone, whole] {
        insert_membership(&pool, &caller, team).await;
    }
    let deleted_appointment = insert_appointment(&pool, alone).await;
    let deleted_with_team = insert_appointment(&pool, whole).await;
    for appointment in [deleted_appointment, deleted_with_team] {
        set(&frame, &caller, appointment, "accepted").await.unwrap();
    }
    for (name, params) in [
        ("appointment.delete", json!({ "id": deleted_appointment })),
        ("team.delete", json!({ "team_id": whole })),
    ] {
        frame
            .execute(&caller, name, params, Uuid::new_v4(), Run::Apply)
            .await
            .unwrap();
    }

    for appointment in [deleted_appointment, deleted_with_team] {
        let reads = [
            (
                "response.set",
                json!({ "appointment_id": appointment, "status": "declined" }),
            ),
            ("response.summary", json!({ "appointment_id": appointment })),
            ("appointment.get", json!({ "id": appointment })),
        ];
        for (name, params) in reads {
            let error = frame
                .execute(&caller, name, params, Uuid::new_v4(), Run::Apply)
                .await
                .unwrap_err();
            assert_eq!(error.code, ErrorCode::NotFound, "{name}");
        }
        assert_eq!(
            stored_status(&pool, appointment, &caller).await.as_deref(),
            Some("accepted")
        );
    }
}
