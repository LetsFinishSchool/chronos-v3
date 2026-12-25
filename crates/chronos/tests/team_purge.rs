//! Operation `team.purge_expired` (#193) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit `team.purge_expired` im Verzeichnis der Operationen steht.
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

async fn add_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn add_member(pool: &PgPool, team: Uuid, person: &Principal) {
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(person.id().uuid())
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
}

async fn add_appointment(pool: &PgPool, team: Uuid, status: &str, actor: &Principal) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone, status) \
         VALUES ($1, 'meeting', 'Probe', now(), now() + interval '1 hour', 'Europe/Berlin', $2) \
         RETURNING id",
    )
    .bind(team)
    .bind(status)
    .fetch_one(pool)
    .await
    .unwrap();
    add_history(pool, "appointment", id, actor).await;
    id
}

async fn add_history(pool: &PgPool, kind: &str, object: Uuid, actor: &Principal) {
    sqlx::query(
        "INSERT INTO history (actor, action, object_kind, object_id, correlation_id) \
         VALUES ($1, 'test', $2, $3, $4)",
    )
    .bind(actor.id().uuid())
    .bind(kind)
    .bind(object)
    .bind(Uuid::new_v4())
    .execute(pool)
    .await
    .unwrap();
}

/// Löscht ein Team so, als läge das Löschen `days` Tage zurück.
async fn delete_days_ago(pool: &PgPool, teams: &[Uuid], days: i32) {
    sqlx::query(
        "UPDATE team SET deleted_at = now() - make_interval(days => $2), \
         deletion_group_id = gen_random_uuid() WHERE id = ANY($1)",
    )
    .bind(teams)
    .bind(days)
    .execute(pool)
    .await
    .unwrap();
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "team" => "SELECT count(*) FROM team",
        "membership" => "SELECT count(*) FROM membership",
        "appointment" => "SELECT count(*) FROM appointment",
        "response" => "SELECT count(*) FROM response",
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

async fn purge(frame: &Frame) -> Value {
    frame
        .execute(
            &frame.rule_principal(),
            "team.purge_expired",
            json!({}),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap()
        .result
}

async fn team_names(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT name FROM team ORDER BY name")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn keeps_29_days_and_removes_31_days_with_sub_teams_members_and_history(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let young = add_team(&pool, "Jung", None).await;
    let old = add_team(&pool, "Alt", None).await;
    let old_child = add_team(&pool, "Alt-Kind", Some(old)).await;
    let old_grandchild = add_team(&pool, "Alt-Enkel", Some(old_child)).await;
    let alive = add_team(&pool, "Lebend", None).await;
    for team in [young, old, old_child, alive] {
        add_member(&pool, team, &person).await;
        add_history(&pool, "team", team, &person).await;
    }
    add_history(&pool, "team", old_grandchild, &person).await;
    delete_days_ago(&pool, &[young], 29).await;
    delete_days_ago(&pool, &[old, old_child, old_grandchild], 31).await;
    let history_before = count(&pool, "history").await;

    let result = purge(&frame).await;

    assert_eq!(
        result,
        json!({ "purged_teams": 3, "purged_appointments": 0 })
    );
    assert_eq!(team_names(&pool).await, ["Jung", "Lebend"]);
    assert_eq!(count(&pool, "membership").await, 2);
    assert_eq!(count(&pool, "history").await, history_before - 3);
    let remaining: Vec<Uuid> =
        sqlx::query_scalar("SELECT object_id FROM history ORDER BY object_id")
            .fetch_all(&pool)
            .await
            .unwrap();
    let mut expected = vec![young, alive];
    expected.sort();
    assert_eq!(remaining, expected);
}

#[sqlx::test]
async fn removes_appointments_of_an_expired_team_with_their_history(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let expired = add_team(&pool, "Alt", None).await;
    let alive = add_team(&pool, "Lebend", None).await;
    add_appointment(&pool, expired, "planned", &person).await;
    add_appointment(&pool, expired, "cancelled", &person).await;
    let kept = add_appointment(&pool, alive, "planned", &person).await;
    delete_days_ago(&pool, &[expired], 31).await;

    let result = purge(&frame).await;

    assert_eq!(
        result,
        json!({ "purged_teams": 1, "purged_appointments": 2 })
    );
    assert_eq!(team_names(&pool).await, ["Lebend"]);
    let appointments: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM appointment")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(appointments, [kept]);
    let history: Vec<Uuid> = sqlx::query_scalar("SELECT object_id FROM history")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(history, [kept]);
}

/// Markiert einen Termin so, als läge das Löschen `days` Tage zurück.
async fn delete_appointment_days_ago(pool: &PgPool, appointment: Uuid, days: i32) {
    sqlx::query(
        "UPDATE appointment SET deleted_at = now() - make_interval(days => $2), \
         deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(appointment)
    .bind(days)
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test]
async fn removes_individually_deleted_appointments_after_30_days_with_their_history(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = add_team(&pool, "Lebend", None).await;
    let young = add_appointment(&pool, team, "planned", &person).await;
    let old = add_appointment(&pool, team, "planned", &person).await;
    let alive = add_appointment(&pool, team, "planned", &person).await;
    delete_appointment_days_ago(&pool, young, 29).await;
    delete_appointment_days_ago(&pool, old, 31).await;

    let result = purge(&frame).await;

    assert_eq!(
        result,
        json!({ "purged_teams": 0, "purged_appointments": 1 })
    );
    let mut expected = vec![young, alive];
    expected.sort();
    for table in [
        "SELECT id FROM appointment ORDER BY id",
        "SELECT object_id FROM history ORDER BY object_id",
    ] {
        let rows: Vec<Uuid> = sqlx::query_scalar(table).fetch_all(&pool).await.unwrap();
        assert_eq!(rows, expected, "{table}");
    }
    assert_eq!(team_names(&pool).await, ["Lebend"]);
}

#[sqlx::test]
async fn an_expired_team_leaves_no_appointment_and_other_teams_keep_theirs(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let expired = add_team(&pool, "Alt", None).await;
    let alive = add_team(&pool, "Lebend", None).await;
    let living_in_expired = add_appointment(&pool, expired, "planned", &person).await;
    let deleted_in_expired = add_appointment(&pool, expired, "planned", &person).await;
    let old_in_alive = add_appointment(&pool, alive, "planned", &person).await;
    let kept = add_appointment(&pool, alive, "planned", &person).await;
    delete_appointment_days_ago(&pool, deleted_in_expired, 10).await;
    delete_appointment_days_ago(&pool, old_in_alive, 45).await;
    delete_days_ago(&pool, &[expired], 31).await;
    assert_ne!(living_in_expired, deleted_in_expired);

    let result = purge(&frame).await;

    assert_eq!(
        result,
        json!({ "purged_teams": 1, "purged_appointments": 3 })
    );
    let appointments: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM appointment")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(appointments, [kept]);
    assert_eq!(team_names(&pool).await, ["Lebend"]);
    assert_eq!(count(&pool, "history").await, 1);
}

/// Rückmeldung einer Person samt Verlaufseintrag, wie ihn `response.set` schreibt: Objekt ist
/// der Termin.
async fn add_response(pool: &PgPool, appointment: Uuid, person: &Principal) {
    sqlx::query(
        "INSERT INTO response (appointment_id, person_id, status) VALUES ($1, $2, 'accepted')",
    )
    .bind(appointment)
    .bind(person.id().uuid())
    .execute(pool)
    .await
    .unwrap();
    add_history(pool, "response", appointment, person).await;
}

async fn responses_of(pool: &PgPool, appointment: Uuid) -> (i64, i64) {
    let responses = sqlx::query_scalar("SELECT count(*) FROM response WHERE appointment_id = $1")
        .bind(appointment)
        .fetch_one(pool)
        .await
        .unwrap();
    let history = sqlx::query_scalar(
        "SELECT count(*) FROM history WHERE object_kind = 'response' AND object_id = $1",
    )
    .bind(appointment)
    .fetch_one(pool)
    .await
    .unwrap();
    (responses, history)
}

/// Regressionsfall zu #199: Der Fremdschlüssel `response.appointment_id` ließ das Löschen des
/// Termins mit `23503` scheitern und rollte die ganze Bereinigung zurück.
#[sqlx::test]
async fn removes_responses_of_appointments_of_an_expired_team_with_their_history(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let expired = add_team(&pool, "Alt", None).await;
    let alive = add_team(&pool, "Lebend", None).await;
    let old_appointment = add_appointment(&pool, expired, "planned", &person).await;
    let kept = add_appointment(&pool, alive, "planned", &person).await;
    for appointment in [old_appointment, kept] {
        add_response(&pool, appointment, &person).await;
        add_response(&pool, appointment, &other).await;
    }
    delete_days_ago(&pool, &[expired], 31).await;

    let result = purge(&frame).await;

    assert_eq!(
        result,
        json!({ "purged_teams": 1, "purged_appointments": 1 })
    );
    assert_eq!(responses_of(&pool, old_appointment).await, (0, 0));
    assert_eq!(count(&pool, "response").await, 2);
    assert_eq!(responses_of(&pool, kept).await, (2, 2));
}

#[sqlx::test]
async fn removes_responses_of_an_individually_deleted_appointment_only_after_30_days(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = add_team(&pool, "Lebend", None).await;
    let appointment = add_appointment(&pool, team, "planned", &person).await;
    let living = add_appointment(&pool, team, "planned", &person).await;
    for target in [appointment, living] {
        add_response(&pool, target, &person).await;
        add_response(&pool, target, &other).await;
    }
    delete_appointment_days_ago(&pool, appointment, 29).await;

    let young = purge(&frame).await;

    assert_eq!(
        young,
        json!({ "purged_teams": 0, "purged_appointments": 0 })
    );
    assert_eq!(responses_of(&pool, appointment).await, (2, 2));
    assert_eq!(responses_of(&pool, living).await, (2, 2));

    delete_appointment_days_ago(&pool, appointment, 31).await;
    let old = purge(&frame).await;
    let again = purge(&frame).await;

    assert_eq!(old, json!({ "purged_teams": 0, "purged_appointments": 1 }));
    assert_eq!(
        again,
        json!({ "purged_teams": 0, "purged_appointments": 0 })
    );
    assert_eq!(responses_of(&pool, appointment).await, (0, 0));
    assert_eq!(responses_of(&pool, living).await, (2, 2));
    assert_eq!(count(&pool, "response").await, 2);
}

#[sqlx::test]
async fn a_living_appointment_of_an_expired_teams_neighbour_keeps_responses_and_history(
    pool: PgPool,
) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let expired = add_team(&pool, "Alt", None).await;
    let alive = add_team(&pool, "Lebend", None).await;
    let doomed = add_appointment(&pool, expired, "cancelled", &person).await;
    let kept = add_appointment(&pool, alive, "planned", &person).await;
    add_response(&pool, doomed, &person).await;
    add_response(&pool, kept, &person).await;
    delete_days_ago(&pool, &[expired], 40).await;
    let (responses_before, history_before) = (
        count(&pool, "response").await,
        count(&pool, "history").await,
    );

    purge(&frame).await;

    assert_eq!(count(&pool, "response").await, responses_before - 1);
    assert_eq!(count(&pool, "history").await, history_before - 2);
    assert_eq!(responses_of(&pool, kept).await, (1, 1));
}

#[sqlx::test]
async fn removes_a_team_deleted_through_team_delete_with_its_appointments_after_31_days(
    pool: PgPool,
) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None).await;
    let child = add_team(&pool, "Chor", Some(root)).await;
    let other = add_team(&pool, "Band", None).await;
    add_member(&pool, root, &person).await;
    add_appointment(&pool, root, "planned", &person).await;
    add_appointment(&pool, child, "cancelled", &person).await;
    let kept = add_appointment(&pool, other, "planned", &person).await;
    frame
        .execute(
            &person,
            "team.delete",
            json!({ "team_id": root }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap();
    sqlx::query(
        "UPDATE team SET deleted_at = now() - interval '31 days' WHERE deleted_at IS NOT NULL",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE appointment SET deleted_at = now() - interval '31 days' \
         WHERE deleted_at IS NOT NULL",
    )
    .execute(&pool)
    .await
    .unwrap();

    let result = purge(&frame).await;

    assert_eq!(
        result,
        json!({ "purged_teams": 2, "purged_appointments": 2 })
    );
    assert_eq!(team_names(&pool).await, ["Band"]);
    let appointments: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM appointment")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(appointments, [kept]);
}

#[sqlx::test]
async fn reports_neither_history_nor_event_and_a_second_run_finds_nothing(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let old = add_team(&pool, "Alt", None).await;
    delete_days_ago(&pool, &[old], 40).await;

    let first = purge(&frame).await;
    let second = purge(&frame).await;

    assert_eq!(
        first,
        json!({ "purged_teams": 1, "purged_appointments": 0 })
    );
    assert_eq!(
        second,
        json!({ "purged_teams": 0, "purged_appointments": 0 })
    );
    assert_eq!(count(&pool, "history").await, 0);
    assert_eq!(count(&pool, "outbox").await, 0);
}

#[sqlx::test]
async fn two_workers_at_the_same_time_remove_every_team_once_without_error(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let mut expired = Vec::new();
    for index in 0..20 {
        let root = add_team(&pool, &format!("Alt {index}"), None).await;
        let child = add_team(&pool, &format!("Kind {index}"), Some(root)).await;
        add_appointment(&pool, child, "planned", &person).await;
        add_member(&pool, root, &person).await;
        expired.extend([root, child]);
    }
    delete_days_ago(&pool, &expired, 31).await;

    let (first, second) = tokio::join!(purge(&frame), purge(&frame));

    let total = first["purged_teams"].as_u64().unwrap() + second["purged_teams"].as_u64().unwrap();
    assert_eq!(total, 40);
    let appointments = first["purged_appointments"].as_u64().unwrap()
        + second["purged_appointments"].as_u64().unwrap();
    assert_eq!(appointments, 20);
    for table in ["team", "membership", "appointment", "history"] {
        assert_eq!(count(&pool, table).await, 0, "{table}");
    }
}

#[sqlx::test]
async fn persons_and_guests_cannot_run_it_and_http_cannot_reach_it(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let old = add_team(&pool, "Alt", None).await;
    delete_days_ago(&pool, &[old], 40).await;
    for actor in [person, guest] {
        let error = frame
            .execute(
                &actor,
                "team.purge_expired",
                json!({}),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap_err();
        assert_eq!(error.code, chronos_core::ErrorCode::NotFound);
    }

    let app = chronos_web::router(
        std::path::Path::new("/nonexistent-frontend"),
        frame,
        None,
        chronos_core::guest::GuestStore::new(pool.clone()),
        chronos_web::Instance::default(),
    );
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/operations/team.purge_expired")
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let body: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "not_found");
    assert_eq!(count(&pool, "team").await, 1);
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let purge = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "team.purge_expired")
        .unwrap();
    insta::assert_json_snapshot!(purge);
}

/// Der Fremdschlüssel `message.appointment_id` darf das Entfernen eines Termins nicht blockieren;
/// der Verlauf der entfernten Nachrichten geht mit.
#[sqlx::test]
async fn removes_messages_of_purged_appointments_and_keeps_the_others(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let expired = add_team(&pool, "Alt", None).await;
    let alive = add_team(&pool, "Lebend", None).await;
    let old_appointment = add_appointment(&pool, expired, "planned", &person).await;
    let kept = add_appointment(&pool, alive, "planned", &person).await;
    for appointment in [old_appointment, kept] {
        for (kind, body, params) in [("user", Some("Hallo"), None), ("system", None, Some("{}"))] {
            let message: Uuid = sqlx::query_scalar(
                "INSERT INTO message (appointment_id, author_id, kind, body, params) \
                 VALUES ($1, $2, $3, $4, $5::jsonb) RETURNING id",
            )
            .bind(appointment)
            .bind(person.id().uuid())
            .bind(kind)
            .bind(body)
            .bind(params)
            .fetch_one(&pool)
            .await
            .unwrap();
            // Wie `message.post`: Verlauf mit der Kennung der Nachricht als Objekt.
            add_history(&pool, "message", message, &person).await;
        }
    }
    delete_days_ago(&pool, &[expired], 31).await;

    let result = purge(&frame).await;

    assert_eq!(
        result,
        json!({ "purged_teams": 1, "purged_appointments": 1 })
    );
    let remaining: Vec<Uuid> = sqlx::query_scalar("SELECT appointment_id FROM message")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(remaining, [kept, kept]);
    let history: Vec<Uuid> =
        sqlx::query_scalar("SELECT object_id FROM history WHERE object_kind = 'message'")
            .fetch_all(&pool)
            .await
            .unwrap();
    let remaining_ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM message")
        .fetch_all(&pool)
        .await
        .unwrap();
    let mut history = history;
    let mut remaining_ids = remaining_ids;
    history.sort();
    remaining_ids.sort();
    assert_eq!(history, remaining_ids);
}

/// Meldungen (Fremdschlüssel auf `message`) und der Verlauf der Nachrichten dürfen das Entfernen
/// nicht blockieren und verschwinden mit dem Termin; die der anderen Termine bleiben.
#[sqlx::test]
async fn removes_reports_and_message_history_of_purged_appointments(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let expired = add_team(&pool, "Alt", None).await;
    let alive = add_team(&pool, "Lebend", None).await;
    let old_appointment = add_appointment(&pool, expired, "planned", &person).await;
    let kept = add_appointment(&pool, alive, "planned", &person).await;
    let mut messages = Vec::new();
    for appointment in [old_appointment, kept] {
        let message: Uuid = sqlx::query_scalar(
            "INSERT INTO message (appointment_id, author_id, kind, body) \
             VALUES ($1, $2, 'user', 'Hallo') RETURNING id",
        )
        .bind(appointment)
        .bind(person.id().uuid())
        .fetch_one(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO message_report (message_id, reporter_id, reason, body_copy) \
             VALUES ($1, $2, 'Grund', 'Hallo')",
        )
        .bind(message)
        .bind(person.id().uuid())
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO history (action, object_kind, object_id, actor, correlation_id) \
             VALUES ('message.report', 'message', $1, $2, gen_random_uuid())",
        )
        .bind(message)
        .bind(person.id().uuid())
        .execute(&pool)
        .await
        .unwrap();
        messages.push(message);
    }
    delete_days_ago(&pool, &[expired], 31).await;

    purge(&frame).await;

    let reports: Vec<Uuid> = sqlx::query_scalar("SELECT message_id FROM message_report")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(reports, [messages[1]]);
    let history: Vec<Uuid> =
        sqlx::query_scalar("SELECT object_id FROM history WHERE object_kind = 'message'")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(history, [messages[1]]);
}

/// Eine Nachricht je Art mit Meldungen mehrerer Personen und Verlauf, wie ihn die Operationen
/// schreiben. Liefert die Kennungen der Nachrichten.
async fn add_message_set(
    pool: &PgPool,
    appointment: Uuid,
    author: &Principal,
    reporters: &[Uuid],
) -> Vec<Uuid> {
    let mut messages = Vec::new();
    for (kind, body, params, deleted) in [
        ("user", Some("Hallo"), None, false),
        ("system", None, Some("{}"), false),
        ("user", None, None, true),
    ] {
        let message: Uuid = sqlx::query_scalar(
            "INSERT INTO message (appointment_id, author_id, kind, body, params, deleted_at) \
             VALUES ($1, $2, $3, $4, $5::jsonb, CASE WHEN $6 THEN now() END) RETURNING id",
        )
        .bind(appointment)
        .bind(author.id().uuid())
        .bind(kind)
        .bind(body)
        .bind(params)
        .bind(deleted)
        .fetch_one(pool)
        .await
        .unwrap();
        add_history(pool, "message", message, author).await;
        messages.push(message);
    }
    for reporter in reporters {
        sqlx::query(
            "INSERT INTO message_report (message_id, reporter_id, reason, body_copy) \
             VALUES ($1, $2, 'Grund', 'Hallo')",
        )
        .bind(messages[0])
        .bind(reporter)
        .execute(pool)
        .await
        .unwrap();
    }
    messages
}

async fn add_person(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Zeilen von `message`, `message_report` und Nachrichtenverlauf der Termine, als Kennungen.
async fn message_rows(pool: &PgPool, appointment: Uuid) -> (i64, i64, i64) {
    sqlx::query_as(
        "SELECT \
           (SELECT count(*) FROM message WHERE appointment_id = $1), \
           (SELECT count(*) FROM message_report WHERE message_id IN \
              (SELECT id FROM message WHERE appointment_id = $1)), \
           (SELECT count(*) FROM history WHERE object_kind = 'message' AND object_id IN \
              (SELECT id FROM message WHERE appointment_id = $1))",
    )
    .bind(appointment)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Nachrichten, Meldungen mehrerer Personen und Verlauf gehen mit abgelaufenen Terminen und
/// Teams; nach 29 Tagen und bei lebenden Terminen bleibt alles; ohne das Löschen der Nachrichten
/// scheiterte der Lauf mit `23503` (Regressionsfall zu #201).
#[sqlx::test]
async fn removes_messages_with_reports_and_history_only_of_expired_appointments(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let second = add_person(&pool).await;
    let expired_team = add_team(&pool, "Alt", None).await;
    let team = add_team(&pool, "Lebend", None).await;
    let team_appointment = add_appointment(&pool, expired_team, "planned", &person).await;
    let old = add_appointment(&pool, team, "planned", &person).await;
    let young = add_appointment(&pool, team, "planned", &person).await;
    let alive = add_appointment(&pool, team, "planned", &person).await;
    let reporters = [person.id().uuid(), second];
    for appointment in [team_appointment, old, young, alive] {
        add_message_set(&pool, appointment, &person, &reporters).await;
    }
    delete_days_ago(&pool, &[expired_team], 31).await;
    delete_appointment_days_ago(&pool, old, 31).await;
    delete_appointment_days_ago(&pool, young, 29).await;

    let first = purge(&frame).await;
    let again = purge(&frame).await;

    assert_eq!(
        first,
        json!({ "purged_teams": 1, "purged_appointments": 2 })
    );
    assert_eq!(
        again,
        json!({ "purged_teams": 0, "purged_appointments": 0 })
    );
    assert_eq!(message_rows(&pool, team_appointment).await, (0, 0, 0));
    assert_eq!(message_rows(&pool, old).await, (0, 0, 0));
    assert_eq!(message_rows(&pool, young).await, (3, 2, 3));
    assert_eq!(message_rows(&pool, alive).await, (3, 2, 3));
    assert_eq!(team_names(&pool).await, ["Lebend"]);
}

/// Das Löschen eines Termins und eines Teams ändert keine Zeile von `message` und
/// `message_report` (keine eigenen Löschspalten, PO 2026-12-23); danach sind alle vier
/// Nachrichten-Operationen für Mitglieder `not_found`.
#[sqlx::test]
async fn deleting_appointment_and_team_leaves_messages_untouched_and_unreachable(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = add_team(&pool, "Chor", None).await;
    add_member(&pool, team, &person).await;
    let single = add_appointment(&pool, team, "planned", &person).await;
    let with_team = add_appointment(&pool, team, "planned", &person).await;
    let mut messages = add_message_set(&pool, single, &person, &[]).await;
    messages.extend(add_message_set(&pool, with_team, &person, &[]).await);
    let snapshot = || async {
        let rows: Vec<Value> = sqlx::query_scalar("SELECT to_jsonb(m) FROM message m ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
        let reports: Vec<Value> =
            sqlx::query_scalar("SELECT to_jsonb(r) FROM message_report r ORDER BY id")
                .fetch_all(&pool)
                .await
                .unwrap();
        (rows, reports)
    };
    let before = snapshot().await;

    let call = |name: &'static str, params: Value| {
        let frame = &frame;
        let person = &person;
        async move {
            frame
                .execute(person, name, params, Uuid::new_v4(), Run::Apply)
                .await
                .map(|outcome| outcome.result)
                .map_err(|error| serde_json::to_value(error).unwrap())
        }
    };
    let readable = call("message.list", json!({ "appointment_id": single })).await;
    assert!(readable.is_ok());
    call("appointment.delete", json!({ "id": single }))
        .await
        .unwrap();
    call("team.delete", json!({ "team_id": team }))
        .await
        .unwrap();

    assert_eq!(snapshot().await, before);
    for (appointment, message) in [(single, messages[0]), (with_team, messages[3])] {
        for (name, params) in [
            ("message.list", json!({ "appointment_id": appointment })),
            (
                "message.post",
                json!({ "appointment_id": appointment, "body": "Hi" }),
            ),
            (
                "message.report",
                json!({ "message_id": message, "reason": "Grund" }),
            ),
            ("message.delete", json!({ "message_id": message })),
        ] {
            let error = call(name, params).await.unwrap_err();
            assert_eq!(error["code"], "not_found", "{name}");
        }
    }
    assert_eq!(snapshot().await, before);
}
