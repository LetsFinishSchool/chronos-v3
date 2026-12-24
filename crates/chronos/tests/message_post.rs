//! Operation `message.post` (#423) über den Rahmen gegen echtes PostgreSQL.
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
    insert_with_times(pool, team, "meeting", 24, Some(48)).await
}

/// Beginn und Ende in Stunden ab jetzt (negativ: Vergangenheit).
async fn insert_with_times(
    pool: &PgPool,
    team: Uuid,
    kind: &str,
    starts_in_hours: i32,
    ends_in_hours: Option<i32>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, $2, 'Probe', now() + make_interval(hours => $3), \
                 now() + make_interval(hours => $4), 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .bind(kind)
    .bind(starts_in_hours)
    .bind(ends_in_hours)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        "message" => "SELECT count(*) FROM message",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn assert_nothing_written(pool: &PgPool) {
    for table in ["message", "history", "outbox"] {
        assert_eq!(count(pool, table).await, 0, "{table}");
    }
}

async fn call(frame: &Frame, caller: &Principal, params: Value, run: Run) -> Result<Value, Value> {
    frame
        .execute(caller, "message.post", params, Uuid::new_v4(), run)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn post(
    frame: &Frame,
    caller: &Principal,
    appointment: Uuid,
    body: &str,
) -> Result<Value, Value> {
    call(
        frame,
        caller,
        json!({ "appointment_id": appointment, "body": body }),
        Run::Apply,
    )
    .await
}

#[sqlx::test]
async fn posts_a_message_with_history_and_event_without_the_text(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    sqlx::query("UPDATE person SET display_name = 'Anna' WHERE id = $1")
        .bind(caller.id().uuid())
        .execute(&pool)
        .await
        .unwrap();
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    let result = post(&frame, &caller, id, "  Bringe Noten mit.\nBis morgen!  ")
        .await
        .unwrap();

    let message: (Uuid, String, Option<String>, Uuid) =
        sqlx::query_as("SELECT id, kind, body, author_id FROM message WHERE appointment_id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(message.1, "user");
    assert_eq!(message.2.as_deref(), Some("Bringe Noten mit.\nBis morgen!"));
    assert_eq!(message.3, caller.id().uuid());
    assert_eq!(result["id"], json!(message.0));
    assert_eq!(result["kind"], "user");
    assert_eq!(result["body"], "Bringe Noten mit.\nBis morgen!");
    assert_eq!(result["params"], Value::Null);
    assert_eq!(result["deleted"], false);
    assert_eq!(result["mine"], true);
    assert_eq!(
        result["author"],
        json!({ "id": caller.id().uuid(), "display_name": "Anna" })
    );
    assert!(result["created_at"].as_str().unwrap().ends_with('Z'));

    let history: (Uuid, String, String, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            caller.id().uuid(),
            "message.post".to_owned(),
            "message".to_owned(),
            message.0,
        )
    );
    let event: (String, Value, Uuid) = sqlx::query_as("SELECT event, payload, actor FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        event,
        (
            "message.posted".to_owned(),
            json!({ "id": message.0, "appointment_id": id, "team_id": team }),
            caller.id().uuid(),
        )
    );
    let leaked: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM history WHERE to_jsonb(history)::text LIKE '%Noten%') \
              + (SELECT count(*) FROM outbox WHERE to_jsonb(outbox)::text LIKE '%Noten%')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(leaked, 0, "history and outbox must not contain the text");
}

#[sqlx::test]
async fn author_without_display_name_is_null_and_two_posts_are_two_messages(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    let first = post(&frame, &caller, id, "Hallo").await.unwrap();
    let second = post(&frame, &caller, id, "Hallo").await.unwrap();

    assert_eq!(first["author"]["display_name"], Value::Null);
    assert_ne!(first["id"], second["id"]);
    assert_eq!(count(&pool, "message").await, 2);
    assert_eq!(count(&pool, "history").await, 2);
    assert_eq!(count(&pool, "outbox").await, 2);
}

#[sqlx::test]
async fn member_of_only_a_sub_team_cannot_post_to_an_appointment_of_the_parent_team(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Chor", Some(parent)).await;
    insert_membership(&pool, &caller, child).await;
    let id = insert_appointment(&pool, parent).await;

    let error = post(&frame, &caller, id, "Hallo").await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(count(&pool, "message").await, 0);
}

#[sqlx::test]
async fn everyone_else_gets_the_same_not_found_even_with_an_invalid_body(pool: PgPool) {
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
    for body in ["Hallo", "", &"a".repeat(2001)] {
        for (label, principal, id) in attempts {
            let error = post(&frame, principal, id, body).await.unwrap_err();
            assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{label}");
            assert_eq!(error["params"], json!({}), "{label}");
        }
    }
    assert_nothing_written(&pool).await;
}

#[sqlx::test]
async fn refuses_a_cancelled_appointment(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    let error = post(&frame, &caller, id, "Hallo").await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
    assert_eq!(
        error["params"],
        json!({ "field": "appointment", "reason": "cancelled" })
    );
    assert_nothing_written(&pool).await;
}

/// Frist und Marke ohne Ende: maßgeblich ist `COALESCE(ends_at, starts_at)`. Ein Treffen, das
/// begonnen hat, aber noch läuft, nimmt Nachrichten an.
#[sqlx::test]
async fn ended_appointments_refuse_and_running_or_future_ones_accept(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let cases = [
        ("ended meeting", "meeting", -2, Some(-1), false),
        ("running meeting", "meeting", -2, Some(2), true),
        ("future meeting", "meeting", 2, Some(3), true),
        ("past deadline", "deadline", -2, None, false),
        ("future deadline", "deadline", 2, None, true),
    ];
    for (label, kind, starts, ends, accepted) in cases {
        let id = insert_with_times(&pool, team, kind, starts, ends).await;
        let result = post(&frame, &caller, id, "Hallo").await;
        if accepted {
            result.unwrap_or_else(|error| panic!("{label}: {error}"));
        } else {
            let error = result.unwrap_err();
            assert_eq!(
                error["code"],
                ErrorCode::ValidationError.as_str(),
                "{label}"
            );
            assert_eq!(
                error["params"],
                json!({ "field": "appointment", "reason": "ended" }),
                "{label}"
            );
        }
    }
    assert_eq!(count(&pool, "message").await, 3);
}

#[sqlx::test]
async fn appointment_state_is_checked_before_the_text(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let cancelled = insert_appointment(&pool, team).await;
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(cancelled)
        .execute(&pool)
        .await
        .unwrap();
    let ended = insert_with_times(&pool, team, "meeting", -2, Some(-1)).await;

    for (id, reason) in [(cancelled, "cancelled"), (ended, "ended")] {
        let error = post(&frame, &caller, id, "").await.unwrap_err();
        assert_eq!(
            error["params"],
            json!({ "field": "appointment", "reason": reason })
        );
    }
}

#[sqlx::test]
async fn body_is_trimmed_and_limited_to_2000_characters(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    for unit in ["a", "ä", "😀"] {
        let exact = unit.repeat(2000);
        let result = post(&frame, &caller, id, &format!(" \n{exact}\t "))
            .await
            .unwrap();
        assert_eq!(result["body"], json!(exact), "{unit}");
        let stored: String = sqlx::query_scalar("SELECT body FROM message WHERE id = $1")
            .bind(Uuid::parse_str(result["id"].as_str().unwrap()).unwrap())
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(stored.chars().count(), 2000, "{unit}");

        let error = post(&frame, &caller, id, &unit.repeat(2001))
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
        assert_eq!(
            error["params"],
            json!({ "field": "body", "reason": "too_long", "max": "2000" }),
            "{unit}"
        );
    }
    for body in ["", " \t\n "] {
        let error = post(&frame, &caller, id, body).await.unwrap_err();
        assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
        assert_eq!(
            error["params"],
            json!({ "field": "body", "reason": "empty" })
        );
    }
    assert_eq!(count(&pool, "message").await, 3);
}

#[sqlx::test]
async fn failure_after_the_insert_leaves_nothing_behind(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;
    // Der Rahmen schreibt die Ereigniszeile nach der Operation; scheitert sie, muss die schon
    // eingefügte Nachricht mit dem Verlaufseintrag zurückgenommen werden.
    sqlx::raw_sql(
        "CREATE FUNCTION refuse_outbox() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN RAISE EXCEPTION 'refused' USING ERRCODE = '23514'; END $$; \
         CREATE TRIGGER refuse_outbox BEFORE INSERT ON outbox \
         FOR EACH ROW EXECUTE FUNCTION refuse_outbox();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let error = post(&frame, &caller, id, "Hallo").await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::Database.as_str());
    assert_nothing_written(&pool).await;
}

#[sqlx::test]
async fn dry_run_returns_the_message_without_writing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;
    let id = insert_appointment(&pool, team).await;

    let outcome = frame
        .execute(
            &caller,
            "message.post",
            json!({ "appointment_id": id, "body": "Hallo" }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result["body"], "Hallo");
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_nothing_written(&pool).await;
}

/// Eine festgehaltene Transaktion ändert den Termin (`UPDATE`, wie `cancel` und `delete` es
/// tun). `message.post` muss warten und danach das Ergebnis sehen; ohne `FOR SHARE` auf dem
/// Termin schriebe es eine Nachricht an einen abgesagten oder gelöschten Termin.
#[sqlx::test]
async fn post_waits_for_a_pending_cancel_and_then_refuses(pool: PgPool) {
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
    let posting = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { post(&frame, &caller, id, "Hallo").await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;
    blocker.commit().await.unwrap();

    let error = posting.await.unwrap().unwrap_err();
    assert_eq!(
        error["params"],
        json!({ "field": "appointment", "reason": "cancelled" })
    );
    assert_eq!(count(&pool, "message").await, 0);
}

#[sqlx::test]
async fn post_waits_for_a_pending_delete_and_then_reports_not_found(pool: PgPool) {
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
    let posting = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { post(&frame, &caller, id, "Hallo").await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;
    blocker.commit().await.unwrap();

    let error = posting.await.unwrap().unwrap_err();
    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(count(&pool, "message").await, 0);
}

/// Umgekehrt: `message.post` hält die Sperren, `appointment.cancel`, `appointment.delete` und
/// `team.delete` warten. Es gibt nie eine Nachricht, die nach dem Absagen oder Löschen entstand.
#[sqlx::test]
async fn concurrent_post_and_cancel_or_delete_end_with_exactly_one_outcome(pool: PgPool) {
    for (other, params_of) in [
        ("appointment.cancel", "id"),
        ("appointment.delete", "id"),
        ("team.delete", "team_id"),
    ] {
        let (frame, caller) = frame_and_caller(&pool).await;
        let team = insert_team(&pool, "Jugendchor", None).await;
        insert_membership(&pool, &caller, team).await;
        let id = insert_appointment(&pool, team).await;
        let target = if params_of == "id" { id } else { team };

        let (posted, changed) = tokio::join!(
            post(&frame, &caller, id, "Hallo"),
            frame.execute(
                &caller,
                other,
                json!({ params_of: target }),
                Uuid::new_v4(),
                Run::Apply
            ),
        );

        changed.unwrap_or_else(|error| panic!("{other}: {error:?}"));
        let stored: i64 =
            sqlx::query_scalar("SELECT count(*) FROM message WHERE appointment_id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        let posts: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM history WHERE action = 'message.post' AND object_id IN \
             (SELECT id FROM message WHERE appointment_id = $1)",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        match posted {
            Ok(_) => assert_eq!((stored, posts), (1, 1), "{other}"),
            Err(error) => {
                let expected = if other == "appointment.cancel" {
                    json!({ "field": "appointment", "reason": "cancelled" })
                } else {
                    json!({})
                };
                assert_eq!(error["params"], expected, "{other}");
                assert_eq!((stored, posts), (0, 0), "{other}");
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
    let post = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "message.post")
        .unwrap();
    insta::assert_json_snapshot!(post);
}
