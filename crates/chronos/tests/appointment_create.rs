//! Operation `appointment.create` (#244) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit die Operation im Verzeichnis der Operationen steht.
use std::time::Duration;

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

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "appointment" => "SELECT count(*) FROM appointment",
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn assert_nothing_written(pool: &PgPool) {
    for table in ["appointment", "history", "outbox"] {
        assert_eq!(count(pool, table).await, 0, "table {table}");
    }
}

fn meeting(team: Uuid) -> Value {
    json!({
        "team_id": team,
        "kind": "meeting",
        "title": "Probe",
        "starts_local": "2027-01-15T18:30",
        "ends_local": "2027-01-15T20:00",
    })
}

fn with(mut params: Value, changes: Value) -> Value {
    for (key, value) in changes.as_object().unwrap() {
        if value.is_null() {
            params.as_object_mut().unwrap().remove(key);
        } else {
            params[key] = value.clone();
        }
    }
    params
}

async fn create(
    frame: &Frame,
    caller: &Principal,
    params: Value,
    run: Run,
) -> Result<Value, Value> {
    frame
        .execute(caller, "appointment.create", params, Uuid::new_v4(), run)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

#[sqlx::test]
async fn creates_a_meeting_with_history_and_event_in_one_transaction(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let correlation_id = Uuid::new_v4();
    let params = with(
        meeting(team),
        json!({ "title": "  Probe ", "description": "Noten mitbringen", "location": "Gemeindehaus" }),
    );

    let outcome = frame
        .execute(
            &caller,
            "appointment.create",
            params,
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    let id: Uuid = serde_json::from_value(outcome.result["id"].clone()).unwrap();
    assert_eq!(
        outcome.result,
        json!({
            "id": id,
            "team_id": team,
            "team_name": "Jugendchor",
            "kind": "meeting",
            "status": "planned",
            "title": "Probe",
            "description": "Noten mitbringen",
            "location": "Gemeindehaus",
            "starts_at": "2027-01-15T17:30:00Z",
            "ends_at": "2027-01-15T19:00:00Z",
            "time_zone": "Europe/Berlin",
            "starts_local": "2027-01-15T18:30:00",
            "ends_local": "2027-01-15T20:00:00",
            "my_response": null,
        })
    );

    let stored: (Uuid, String, String) =
        sqlx::query_as("SELECT team_id, kind, status FROM appointment WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored, (team, "meeting".to_owned(), "planned".to_owned()));

    let history: (Uuid, String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id, correlation_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            caller.id().uuid(),
            "appointment.create".to_owned(),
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
            "appointment.created".to_owned(),
            json!({ "id": id, "team_id": team, "kind": "meeting" }),
            caller.id().uuid(),
        )
    );
}

#[sqlx::test]
async fn creates_a_deadline_without_end_and_in_another_time_zone(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let params = json!({
        "team_id": team,
        "kind": "deadline",
        "title": "Anmeldeschluss",
        "starts_local": "2027-07-01T12:00:30",
        "time_zone": "america/new_york",
    });

    let result = create(&frame, &caller, params, Run::Apply).await.unwrap();

    assert_eq!(result["kind"], "deadline");
    assert_eq!(result["description"], "");
    assert_eq!(result["location"], "");
    assert_eq!(result["ends_at"], Value::Null);
    assert_eq!(result["ends_local"], Value::Null);
    assert_eq!(result["time_zone"], "America/New_York");
    assert_eq!(result["starts_at"], "2027-07-01T16:00:30Z");
    assert_eq!(result["starts_local"], "2027-07-01T12:00:30");
}

#[sqlx::test]
async fn a_start_in_the_past_is_allowed(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let params = with(
        meeting(team),
        json!({ "starts_local": "2001-01-01T10:00", "ends_local": "2001-01-01T11:00" }),
    );

    let result = create(&frame, &caller, params, Run::Apply).await.unwrap();

    assert_eq!(result["starts_at"], "2001-01-01T09:00:00Z");
}

#[sqlx::test]
async fn daylight_saving_changes_follow_the_compatible_rule(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let cases = [
        // Lücke: 02:30 gibt es nicht, es gilt der Zeitpunkt nach dem Sprung.
        (
            "2027-03-28T02:30",
            "2027-03-28T01:30:00Z",
            "2027-03-28T03:30:00",
        ),
        // Überlappung: der erste der beiden Zeitpunkte.
        (
            "2027-10-31T02:30",
            "2027-10-31T00:30:00Z",
            "2027-10-31T02:30:00",
        ),
    ];

    for (local, starts_at, starts_local) in cases {
        let params = json!({
            "team_id": team,
            "kind": "deadline",
            "title": "Umstellung",
            "starts_local": local,
        });
        let result = create(&frame, &caller, params, Run::Apply).await.unwrap();
        assert_eq!(result["starts_at"], starts_at, "{local}");
        assert_eq!(result["starts_local"], starts_local, "{local}");
    }
}

#[sqlx::test]
async fn member_of_only_a_sub_team_cannot_create_in_the_parent_team(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Chor", Some(parent)).await;
    insert_membership(&pool, &caller, child).await;

    let error = create(&frame, &caller, meeting(parent), Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(count(&pool, "appointment").await, 0);
}

#[sqlx::test]
async fn everyone_else_gets_the_same_not_found_before_any_field_check(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let member_of = insert_team(&pool, "Chor", Some(parent)).await;
    let sibling = insert_team(&pool, "Orchester", Some(parent)).await;
    insert_membership(&pool, &caller, member_of).await;
    let deleted = team_with_member(&pool, &caller).await;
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

    let invalid = json!({ "kind": "unknown", "title": "" });
    let attempts = [
        ("sibling team", &caller, sibling),
        ("deleted team", &caller, deleted),
        ("unknown team", &caller, Uuid::new_v4()),
        ("non-member", &other, member_of),
        ("guest", &guest, member_of),
    ];
    for (label, principal, team) in attempts {
        for params in [meeting(team), with(meeting(team), invalid.clone())] {
            let error = create(&frame, principal, params, Run::Apply)
                .await
                .unwrap_err();
            assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{label}");
            assert_eq!(error["params"], json!({}), "{label}");
        }
    }
    assert_nothing_written(&pool).await;
}

#[sqlx::test]
async fn failure_after_the_insert_leaves_nothing_behind(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    // Der Rahmen schreibt die Ereigniszeile nach der Operation; scheitert sie, muss der schon
    // eingefügte Termin mit dem Verlaufseintrag zurückgenommen werden.
    sqlx::raw_sql(
        "CREATE FUNCTION refuse_outbox() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN RAISE EXCEPTION 'refused' USING ERRCODE = '23514'; END $$; \
         CREATE TRIGGER refuse_outbox BEFORE INSERT ON outbox \
         FOR EACH ROW EXECUTE FUNCTION refuse_outbox();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let error = create(&frame, &caller, meeting(team), Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], ErrorCode::Database.as_str());
    assert_nothing_written(&pool).await;
}

#[sqlx::test]
async fn invalid_fields_fail_with_a_stable_validation_code(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    let cases = [
        (json!({ "title": "" }), "title", "empty"),
        (json!({ "title": " \t " }), "title", "empty"),
        (json!({ "title": "a".repeat(101) }), "title", "too_long"),
        (json!({ "title": "😀".repeat(101) }), "title", "too_long"),
        (
            json!({ "location": "ä".repeat(101) }),
            "location",
            "too_long",
        ),
        (
            json!({ "description": "a".repeat(2001) }),
            "description",
            "too_long",
        ),
        (json!({ "kind": "party" }), "kind", "unknown"),
        (json!({ "kind": "Meeting" }), "kind", "unknown"),
        (
            json!({ "time_zone": "Mars/Olympus" }),
            "time_zone",
            "unknown",
        ),
        (
            json!({ "starts_local": "morgen" }),
            "starts_local",
            "invalid",
        ),
        (
            json!({ "starts_local": "2027-01-15T18:30+01:00" }),
            "starts_local",
            "invalid",
        ),
        (
            json!({ "starts_local": "2027-13-15T18:30" }),
            "starts_local",
            "invalid",
        ),
        (json!({ "ends_local": "gestern" }), "ends_local", "invalid"),
        (json!({ "ends_local": null }), "ends_local", "required"),
        (
            json!({ "ends_local": "2027-01-15T18:30" }),
            "ends_local",
            "not_after_start",
        ),
        (
            json!({ "ends_local": "2027-01-15T18:00" }),
            "ends_local",
            "not_after_start",
        ),
        (
            json!({ "starts_local": "2027-03-28T02:30", "ends_local": "2027-03-28T03:15" }),
            "ends_local",
            "not_after_start",
        ),
    ];
    for (changes, field, reason) in cases {
        let error = create(
            &frame,
            &caller,
            with(meeting(team), changes.clone()),
            Run::Apply,
        )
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

    let params = with(meeting(team), json!({ "kind": "deadline" }));
    let error = create(&frame, &caller, params, Run::Apply)
        .await
        .unwrap_err();
    assert_eq!(error["params"]["field"], "ends_local");
    assert_eq!(error["params"]["reason"], "not_allowed");
    assert_nothing_written(&pool).await;
}

#[sqlx::test]
async fn texts_at_the_limit_count_characters_not_bytes(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;

    for unit in ["a", "ä", "😀"] {
        let params = with(
            meeting(team),
            json!({
                "title": unit.repeat(100),
                "location": unit.repeat(100),
                "description": unit.repeat(2000),
            }),
        );
        let result = create(&frame, &caller, params, Run::Apply).await.unwrap();
        assert_eq!(result["title"], unit.repeat(100), "{unit}");
    }

    let lengths: Vec<i32> =
        sqlx::query_scalar("SELECT char_length(title) FROM appointment ORDER BY created_at")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(lengths, [100, 100, 100]);
    let error = create(
        &frame,
        &caller,
        with(meeting(team), json!({ "title": "😀".repeat(101) })),
        Run::Apply,
    )
    .await
    .unwrap_err();
    assert_eq!(error["params"]["reason"], "too_long");
}

#[sqlx::test]
async fn dry_run_returns_the_result_without_writing(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;

    let outcome = frame
        .execute(
            &caller,
            "appointment.create",
            meeting(team),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result["title"], "Probe");
    assert!(outcome.result["id"].is_string());
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_nothing_written(&pool).await;
}

#[sqlx::test]
async fn creating_in_a_team_that_is_being_deleted_never_leaves_an_appointment(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = team_with_member(&pool, &caller).await;
    // Wie `delete_team_tree`: die Zeile des Teams wird aktualisiert und bleibt gesperrt.
    let mut deleting = pool.begin().await.unwrap();
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(team)
    .execute(&mut *deleting)
    .await
    .unwrap();

    let creating = tokio::spawn({
        let (frame, caller) = (frame.clone(), caller);
        async move { create(&frame, &caller, meeting(team), Run::Apply).await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;
    deleting.commit().await.unwrap();
    let error = creating.await.unwrap().unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_nothing_written(&pool).await;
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
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("no statement waited for the lock within five seconds");
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let create = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "appointment.create")
        .unwrap();
    insta::assert_json_snapshot!(create);
}
