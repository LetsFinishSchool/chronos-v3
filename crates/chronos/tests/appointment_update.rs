//! Operation `appointment.update` (#248) über den Rahmen gegen echtes PostgreSQL.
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

async fn team_with_member(pool: &PgPool, caller: &Principal) -> Uuid {
    let team = insert_team(pool, "Jugendchor", None).await;
    insert_membership(pool, caller, team).await;
    team
}

/// Legt einen Termin direkt in der Datenbank an, damit die Tests nur `appointment.update`
/// ausüben.
async fn insert_appointment(
    pool: &PgPool,
    team: Uuid,
    kind: &str,
    starts_at: &str,
    ends_at: Option<&str>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, description, location, starts_at, \
             ends_at, time_zone) \
         VALUES ($1, $2, 'Probe', 'Noten mitbringen', 'Gemeindehaus', $3::timestamptz, \
             $4::timestamptz, 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .bind(kind)
    .bind(starts_at)
    .bind(ends_at)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn meeting_of(pool: &PgPool, team: Uuid) -> Uuid {
    insert_appointment(
        pool,
        team,
        "meeting",
        "2027-01-15T17:30:00Z",
        Some("2027-01-15T19:00:00Z"),
    )
    .await
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn assert_no_history_or_events(pool: &PgPool) {
    for table in ["history", "outbox"] {
        assert_eq!(count(pool, table).await, 0, "table {table}");
    }
}

async fn stored(pool: &PgPool, id: Uuid) -> (String, String, String, String, Option<String>) {
    sqlx::query_as(
        "SELECT title, description, location, starts_at::text, ends_at::text \
         FROM appointment WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn update(
    frame: &Frame,
    caller: &Principal,
    id: Uuid,
    changes: Value,
    run: Run,
) -> Result<Value, Value> {
    let mut params = changes;
    params["id"] = json!(id);
    frame
        .execute(caller, "appointment.update", params, Uuid::new_v4(), run)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

#[sqlx::test]
async fn changes_text_and_times_with_history_and_event_in_one_transaction(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = meeting_of(&pool, team).await;
    let correlation_id = Uuid::new_v4();
    let params = json!({
        "id": id,
        "title": "  Generalprobe ",
        "description": "Alle Lieder",
        "location": "Aula",
        "starts_local": "2027-01-16T18:00",
        "ends_local": "2027-01-16T20:30:00",
    });

    let outcome = frame
        .execute(
            &caller,
            "appointment.update",
            params,
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    assert_eq!(
        outcome.result,
        json!({
            "id": id,
            "team_id": team,
            "team_name": "Jugendchor",
            "kind": "meeting",
            "status": "planned",
            "title": "Generalprobe",
            "description": "Alle Lieder",
            "location": "Aula",
            "starts_at": "2027-01-16T17:00:00Z",
            "ends_at": "2027-01-16T19:30:00Z",
            "time_zone": "Europe/Berlin",
            "starts_local": "2027-01-16T18:00:00",
            "ends_local": "2027-01-16T20:30:00",
            "my_response": null,
        })
    );
    assert_eq!(
        stored(&pool, id).await,
        (
            "Generalprobe".to_owned(),
            "Alle Lieder".to_owned(),
            "Aula".to_owned(),
            "2027-01-16 17:00:00+00".to_owned(),
            Some("2027-01-16 19:30:00+00".to_owned()),
        )
    );

    let history: (Uuid, String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id, correlation_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            caller.id().uuid(),
            "appointment.update".to_owned(),
            "appointment".to_owned(),
            id,
            correlation_id,
        )
    );
    // Die Vorschau des Probelaufs nennt die geänderten Felder; der Verlauf speichert sie nicht.
    assert_eq!(
        outcome.changes[0].new_state,
        Some(json!({
            "changed": ["title", "description", "location", "starts_at", "ends_at"],
            "starts_at": "2027-01-16T17:00:00Z",
            "ends_at": "2027-01-16T19:30:00Z",
        }))
    );

    let event: (String, Value, Uuid) = sqlx::query_as("SELECT event, payload, actor FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        event,
        (
            "appointment.updated".to_owned(),
            json!({
                "id": id,
                "team_id": team,
                "changed": ["title", "description", "location", "starts_at", "ends_at"],
                "previous_starts_at": "2027-01-15T17:30:00Z",
                "previous_ends_at": "2027-01-15T19:00:00Z",
                "previous_location": "Gemeindehaus",
            }),
            caller.id().uuid(),
        )
    );
}

#[sqlx::test]
async fn omitted_fields_stay_and_empty_text_clears_description_and_location(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = meeting_of(&pool, team).await;

    let result = update(
        &frame,
        &caller,
        id,
        json!({ "description": "", "location": "  " }),
        Run::Apply,
    )
    .await
    .unwrap();

    assert_eq!(result["title"], "Probe");
    assert_eq!(result["description"], "");
    assert_eq!(result["location"], "");
    assert_eq!(result["starts_at"], "2027-01-15T17:30:00Z");
    assert_eq!(result["ends_at"], "2027-01-15T19:00:00Z");
    let payload: Value = sqlx::query_scalar("SELECT payload FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    // Ohne Zeitänderung stehen keine Vorher-Zeiten im Ereignis.
    assert_eq!(payload["changed"], json!(["description", "location"]));
    assert!(payload.get("previous_starts_at").is_none());
    assert_eq!(payload["previous_location"], "Gemeindehaus");
    assert_eq!(count(&pool, "history").await, 1);
}

#[sqlx::test]
async fn moving_only_the_start_keeps_the_end_and_reports_both_previous_times(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = meeting_of(&pool, team).await;

    let result = update(
        &frame,
        &caller,
        id,
        json!({ "starts_local": "2027-01-15T19:00" }),
        Run::Apply,
    )
    .await
    .unwrap();

    assert_eq!(result["starts_at"], "2027-01-15T18:00:00Z");
    assert_eq!(result["ends_at"], "2027-01-15T19:00:00Z");
    let payload: Value = sqlx::query_scalar("SELECT payload FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(payload["changed"], json!(["starts_at"]));
    assert_eq!(payload["previous_starts_at"], "2027-01-15T17:30:00Z");
    assert_eq!(payload["previous_ends_at"], "2027-01-15T19:00:00Z");
}

#[sqlx::test]
async fn moving_a_meeting_across_the_daylight_saving_boundary_keeps_local_times(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    // Samstag, 27. März 2027, 18:00 bis 20:00 Ortszeit (UTC+1).
    let id = insert_appointment(
        &pool,
        team,
        "meeting",
        "2027-03-27T17:00:00Z",
        Some("2027-03-27T19:00:00Z"),
    )
    .await;

    let result = update(
        &frame,
        &caller,
        id,
        json!({ "starts_local": "2027-03-28T18:00", "ends_local": "2027-03-28T20:00" }),
        Run::Apply,
    )
    .await
    .unwrap();

    // Sommerzeit ab 02:00 am 28. März: UTC+2.
    assert_eq!(result["starts_at"], "2027-03-28T16:00:00Z");
    assert_eq!(result["ends_at"], "2027-03-28T18:00:00Z");
    assert_eq!(result["starts_local"], "2027-03-28T18:00:00");
    assert_eq!(result["ends_local"], "2027-03-28T20:00:00");
    let payload: Value = sqlx::query_scalar("SELECT payload FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(payload["previous_starts_at"], "2027-03-27T17:00:00Z");
}

#[sqlx::test]
async fn a_deadline_moves_without_an_end(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = insert_appointment(&pool, team, "deadline", "2027-07-01T10:00:00Z", None).await;

    let result = update(
        &frame,
        &caller,
        id,
        json!({ "starts_local": "2027-07-02T12:00" }),
        Run::Apply,
    )
    .await
    .unwrap();

    assert_eq!(result["starts_at"], "2027-07-02T10:00:00Z");
    assert_eq!(result["ends_at"], Value::Null);
    let payload: Value = sqlx::query_scalar("SELECT payload FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(payload["changed"], json!(["starts_at"]));
    assert_eq!(payload["previous_ends_at"], Value::Null);
}

#[sqlx::test]
async fn member_of_only_a_sub_team_cannot_change_an_appointment_of_the_parent_team(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Chor", Some(parent)).await;
    insert_membership(&pool, &caller, child).await;
    let id = meeting_of(&pool, parent).await;

    let error = update(&frame, &caller, id, json!({ "title": "Neu" }), Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(count(&pool, "history").await, 0);
}

#[sqlx::test]
async fn everyone_else_gets_the_same_not_found_before_any_other_check(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let member_of = insert_team(&pool, "Chor", Some(parent)).await;
    let sibling = insert_team(&pool, "Orchester", Some(parent)).await;
    insert_membership(&pool, &caller, member_of).await;
    let deleted = team_with_member(&pool, &caller).await;
    let in_member_team = meeting_of(&pool, member_of).await;
    let in_sibling = meeting_of(&pool, sibling).await;
    let in_deleted = meeting_of(&pool, deleted).await;
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(deleted)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(in_sibling)
        .execute(&pool)
        .await
        .unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    insert_membership(&pool, &guest, member_of).await;
    let other = frame.test_actor(ActorKind::Person).await.unwrap();

    let invalid = json!({ "title": "", "starts_local": "morgen" });
    let attempts = [
        ("sibling team", &caller, in_sibling),
        ("deleted team", &caller, in_deleted),
        ("unknown appointment", &caller, Uuid::new_v4()),
        ("non-member", &other, in_member_team),
        ("guest", &guest, in_member_team),
    ];
    for (label, principal, id) in attempts {
        for changes in [json!({ "title": "Neu" }), invalid.clone()] {
            let error = update(&frame, principal, id, changes, Run::Apply)
                .await
                .unwrap_err();
            assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{label}");
            assert_eq!(error["params"], json!({}), "{label}");
        }
    }
    assert_eq!(stored(&pool, in_member_team).await.0, "Probe");
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn a_cancelled_appointment_cannot_be_changed(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = meeting_of(&pool, team).await;
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    // Auch eine ungültige oder unveränderte Eingabe ändert nichts an dieser Antwort.
    for changes in [
        json!({ "title": "Neu" }),
        json!({ "title": "Probe" }),
        json!({ "title": "" }),
    ] {
        let error = update(&frame, &caller, id, changes, Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
        assert_eq!(error["params"]["field"], "status");
        assert_eq!(error["params"]["reason"], "cancelled");
    }
    assert_eq!(stored(&pool, id).await.0, "Probe");
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn invalid_fields_fail_on_the_merged_result_and_change_nothing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let meeting = meeting_of(&pool, team).await;
    let deadline = insert_appointment(&pool, team, "deadline", "2027-07-01T10:00:00Z", None).await;
    let cases = [
        (meeting, json!({ "title": "" }), "title", "empty"),
        (
            meeting,
            json!({ "title": "😀".repeat(101) }),
            "title",
            "too_long",
        ),
        (
            meeting,
            json!({ "location": "a".repeat(101) }),
            "location",
            "too_long",
        ),
        (
            meeting,
            json!({ "description": "a".repeat(2001) }),
            "description",
            "too_long",
        ),
        (
            meeting,
            json!({ "starts_local": "morgen" }),
            "starts_local",
            "invalid",
        ),
        (
            meeting,
            json!({ "starts_local": "2027-01-15T18:30+01:00" }),
            "starts_local",
            "invalid",
        ),
        (
            meeting,
            json!({ "ends_local": "gestern" }),
            "ends_local",
            "invalid",
        ),
        (
            meeting,
            json!({ "ends_local": " " }),
            "ends_local",
            "required",
        ),
        // Das Ende bleibt, der neue Beginn liegt dahinter.
        (
            meeting,
            json!({ "starts_local": "2027-01-15T20:00" }),
            "ends_local",
            "not_after_start",
        ),
        // Der Beginn bleibt, das neue Ende liegt davor oder gleich.
        (
            meeting,
            json!({ "ends_local": "2027-01-15T18:30" }),
            "ends_local",
            "not_after_start",
        ),
        (
            meeting,
            json!({ "ends_local": "2027-01-15T17:00" }),
            "ends_local",
            "not_after_start",
        ),
        (
            deadline,
            json!({ "ends_local": "2027-07-01T13:00" }),
            "ends_local",
            "not_allowed",
        ),
        (
            deadline,
            json!({ "ends_local": "" }),
            "ends_local",
            "not_allowed",
        ),
    ];
    for (id, changes, field, reason) in cases {
        let error = update(&frame, &caller, id, changes.clone(), Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(
            error["code"],
            ErrorCode::ValidationError.as_str(),
            "{changes}"
        );
        assert_eq!(error["params"]["field"], field, "{changes}");
        assert_eq!(error["params"]["reason"], reason, "{changes}");
    }
    assert_eq!(stored(&pool, meeting).await.0, "Probe");
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn texts_at_the_limit_count_characters_not_bytes(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = meeting_of(&pool, team).await;

    for unit in ["a", "ä", "😀"] {
        let changes = json!({
            "title": unit.repeat(100),
            "location": unit.repeat(100),
            "description": unit.repeat(2000),
        });
        let result = update(&frame, &caller, id, changes, Run::Apply)
            .await
            .unwrap();
        assert_eq!(result["title"], unit.repeat(100), "{unit}");
    }
}

#[sqlx::test]
async fn the_same_values_return_the_unchanged_result_without_history_or_event(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = meeting_of(&pool, team).await;
    let before = stored(&pool, id).await;

    let nothing = update(&frame, &caller, id, json!({}), Run::Apply)
        .await
        .unwrap();
    let same = update(
        &frame,
        &caller,
        id,
        json!({
            "title": " Probe ",
            "description": "Noten mitbringen",
            "location": "Gemeindehaus",
            "starts_local": "2027-01-15T18:30",
            "ends_local": "2027-01-15T20:00:00",
        }),
        Run::Apply,
    )
    .await
    .unwrap();

    assert_eq!(nothing, same);
    assert_eq!(same["title"], "Probe");
    assert_eq!(same["starts_local"], "2027-01-15T18:30:00");
    assert_eq!(stored(&pool, id).await, before);
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn a_title_differing_only_in_case_is_a_change(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = meeting_of(&pool, team).await;

    update(&frame, &caller, id, json!({ "title": "PROBE" }), Run::Apply)
        .await
        .unwrap();

    assert_eq!(count(&pool, "history").await, 1);
    assert_eq!(count(&pool, "outbox").await, 1);
}

#[sqlx::test]
async fn dry_run_previews_the_change_without_writing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = meeting_of(&pool, team).await;
    let before = stored(&pool, id).await;

    let outcome = frame
        .execute(
            &caller,
            "appointment.update",
            json!({ "id": id, "title": "Neu" }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result["title"], "Neu");
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_eq!(stored(&pool, id).await, before);
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn failure_after_the_update_leaves_nothing_behind(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = meeting_of(&pool, team).await;
    let before = stored(&pool, id).await;
    // Der Rahmen schreibt die Ereigniszeile nach der Operation; scheitert sie, muss die
    // Änderung mit dem Verlaufseintrag zurückgenommen werden.
    sqlx::raw_sql(
        "CREATE FUNCTION refuse_outbox() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN RAISE EXCEPTION 'refused' USING ERRCODE = '23514'; END $$; \
         CREATE TRIGGER refuse_outbox BEFORE INSERT ON outbox \
         FOR EACH ROW EXECUTE FUNCTION refuse_outbox();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let error = update(&frame, &caller, id, json!({ "title": "Neu" }), Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], ErrorCode::Database.as_str());
    assert_eq!(stored(&pool, id).await, before);
    assert_eq!(count(&pool, "history").await, 0);
}

#[sqlx::test]
async fn concurrent_moves_report_a_consistent_chain_of_previous_start_times(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let id = meeting_of(&pool, team).await;
    // Verzögert jede Änderung, damit die zweite Verschiebung den Bestand sicher liest, bevor
    // die erste fertig ist, sofern nichts sie aufhält.
    sqlx::raw_sql(
        "CREATE FUNCTION slow_update() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN PERFORM pg_sleep(0.5); RETURN NEW; END $$; \
         CREATE TRIGGER slow_update BEFORE UPDATE ON appointment \
         FOR EACH ROW EXECUTE FUNCTION slow_update();",
    )
    .execute(&pool)
    .await
    .unwrap();
    let move_to = |local: &'static str, end: &'static str| {
        let (frame, caller) = (frame.clone(), caller);
        async move {
            update(
                &frame,
                &caller,
                id,
                json!({ "starts_local": local, "ends_local": end }),
                Run::Apply,
            )
            .await
        }
    };

    let (first, second) = tokio::join!(
        move_to("2027-01-16T18:30", "2027-01-16T20:00"),
        move_to("2027-01-17T18:30", "2027-01-17T20:00"),
    );
    first.unwrap();
    second.unwrap();

    let previous: Vec<String> =
        sqlx::query_scalar("SELECT payload->>'previous_starts_at' FROM outbox ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    // Ohne Sperre lesen beide den Ausgangsbeginn; mit Sperre baut die zweite Verschiebung auf
    // dem Ergebnis der ersten auf.
    let final_start = stored(&pool, id).await.3;
    let loser = if final_start.starts_with("2027-01-16") {
        "2027-01-17T17:30:00Z"
    } else {
        "2027-01-16T17:30:00Z"
    };
    assert_eq!(previous, ["2027-01-15T17:30:00Z", loser]);
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let update = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "appointment.update")
        .unwrap();
    insta::assert_json_snapshot!(update);
}
