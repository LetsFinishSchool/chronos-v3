//! Operation `message.delete` (#428) über den Rahmen gegen echtes PostgreSQL. Voraussetzung:
//! `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const SECRET: &str = "geheimer-text-4711";

async fn setup(pool: &PgPool) -> (Frame, Principal, Uuid, Uuid) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = new_team(pool, "Chor", None).await;
    join(pool, team, &me).await;
    let appointment = new_appointment(pool, team).await;
    (frame, me, team, appointment)
}

async fn new_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn join(pool: &PgPool, team: Uuid, person: &Principal) {
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(person.id().uuid())
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
}

async fn new_appointment(pool: &PgPool, team: Uuid) -> Uuid {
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

async fn say(pool: &PgPool, appointment: Uuid, author: &Principal, body: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO message (appointment_id, author_id, kind, body) \
         VALUES ($1, $2, 'user', $3) RETURNING id",
    )
    .bind(appointment)
    .bind(author.id().uuid())
    .bind(body)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn system_message(pool: &PgPool, appointment: Uuid, rule: &Principal) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO message (appointment_id, author_id, kind, params) \
         VALUES ($1, $2, 'system', '{}'::jsonb) RETURNING id",
    )
    .bind(appointment)
    .bind(rule.id().uuid())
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
        "message.delete",
        json!({ "message_id": id }),
        Run::Apply,
    )
    .await
}

async fn counts(pool: &PgPool) -> (i64, i64) {
    sqlx::query_as("SELECT (SELECT count(*) FROM history), (SELECT count(*) FROM outbox)")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn state(pool: &PgPool, id: Uuid) -> (Option<String>, Option<String>) {
    sqlx::query_as("SELECT body, deleted_at::text FROM message WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn author_deletes_own_message_and_the_placeholder_stays(pool: PgPool) {
    let (frame, me, _, appointment) = setup(&pool).await;
    let first = say(&pool, appointment, &me, "davor").await;
    let id = say(&pool, appointment, &me, SECRET).await;
    let last = say(&pool, appointment, &me, "danach").await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &me,
            "message.delete",
            json!({ "message_id": id }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    assert_eq!(outcome.result, json!({ "id": id }));
    let (body, deleted_at) = state(&pool, id).await;
    assert_eq!(body, None);
    assert!(deleted_at.is_some());
    let history: (Uuid, String, String, Uuid, Uuid) = sqlx::query_as(
        "SELECT actor, action, object_kind, object_id, correlation_id \
         FROM history",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (&history.0, &history.1, &history.2, &history.3, &history.4),
        (
            &me.id().uuid(),
            &"message.delete".to_owned(),
            &"message".to_owned(),
            &id,
            &correlation_id,
        )
    );
    let event: (String, Value, Uuid) = sqlx::query_as("SELECT event, payload, actor FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        event,
        (
            "message.deleted".to_owned(),
            json!({ "id": id, "appointment_id": appointment }),
            me.id().uuid(),
        )
    );

    let notifications: i64 = sqlx::query_scalar("SELECT count(*) FROM notification")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(notifications, 0);

    let page = call(
        &frame,
        &me,
        "message.list",
        json!({ "appointment_id": appointment }),
        Run::Apply,
    )
    .await
    .unwrap();
    let messages = page["messages"].as_array().unwrap();
    assert_eq!(
        messages.iter().map(|m| m["id"].clone()).collect::<Vec<_>>(),
        [json!(first), json!(id), json!(last)]
    );
    assert_eq!(messages[1]["deleted"], true);
    assert_eq!(messages[1]["body"], Value::Null);
    assert_eq!(messages[1]["mine"], true);
    assert_eq!(messages[0]["deleted"], false);
}

#[sqlx::test]
async fn the_text_is_nowhere_to_be_found_in_the_database_afterwards(pool: PgPool) {
    let (frame, me, _, appointment) = setup(&pool).await;
    let id = say(&pool, appointment, &me, SECRET).await;

    delete(&frame, &me, id).await.unwrap();

    let found: Vec<String> = sqlx::query_scalar(
        "SELECT tbl FROM (\
           SELECT 'message' AS tbl, to_jsonb(t)::text AS row FROM message t \
           UNION ALL SELECT 'history', to_jsonb(t)::text FROM history t \
           UNION ALL SELECT 'outbox', to_jsonb(t)::text FROM outbox t \
         ) rows WHERE row LIKE '%' || $1 || '%'",
    )
    .bind(SECRET)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(found.is_empty(), "text still in {found:?}");
}

#[sqlx::test]
async fn deleting_again_is_idempotent_and_writes_nothing_new(pool: PgPool) {
    let (frame, me, _, appointment) = setup(&pool).await;
    let id = say(&pool, appointment, &me, "hallo").await;
    let first = delete(&frame, &me, id).await.unwrap();
    let before = (state(&pool, id).await, counts(&pool).await);

    let second = delete(&frame, &me, id).await.unwrap();

    assert_eq!(first, second);
    assert_eq!(second, json!({ "id": id }));
    assert_eq!((state(&pool, id).await, counts(&pool).await), before);
}

#[sqlx::test]
async fn someone_elses_message_is_not_found_and_stays(pool: PgPool) {
    let (frame, me, team, appointment) = setup(&pool).await;
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, team, &other).await;
    let id = say(&pool, appointment, &other, "von anderen").await;

    let error = delete(&frame, &me, id).await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(error["params"], json!({}));
    assert_eq!(state(&pool, id).await.0.as_deref(), Some("von anderen"));
    assert_eq!(counts(&pool).await, (0, 0));
}

#[sqlx::test]
async fn a_system_message_cannot_be_deleted(pool: PgPool) {
    let (frame, me, _, appointment) = setup(&pool).await;
    let rule = frame.test_actor(ActorKind::Rule).await.unwrap();
    let id = system_message(&pool, appointment, &rule).await;

    let error = delete(&frame, &me, id).await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
    assert_eq!(
        error["params"],
        json!({ "field": "message", "reason": "system" })
    );
    assert_eq!(state(&pool, id).await.1, None);
    assert_eq!(counts(&pool).await, (0, 0));
}

#[sqlx::test]
async fn deleting_works_after_cancellation_and_after_the_end(pool: PgPool) {
    let (frame, me, _, appointment) = setup(&pool).await;
    let cancelled = say(&pool, appointment, &me, "vor Absage").await;
    call(
        &frame,
        &me,
        "appointment.cancel",
        json!({ "id": appointment }),
        Run::Apply,
    )
    .await
    .unwrap();
    delete(&frame, &me, cancelled).await.unwrap();
    assert!(state(&pool, cancelled).await.1.is_some());

    let ended = say(&pool, appointment, &me, "nach Ende").await;
    sqlx::query(
        "UPDATE appointment SET starts_at = now() - interval '3 days', \
         ends_at = now() - interval '2 days' WHERE id = $1",
    )
    .bind(appointment)
    .execute(&pool)
    .await
    .unwrap();
    delete(&frame, &me, ended).await.unwrap();
    assert_eq!(state(&pool, ended).await.0, None);
    assert!(state(&pool, ended).await.1.is_some());
}

#[sqlx::test]
async fn a_member_of_only_a_sub_team_cannot_delete_a_message_of_the_parent_team(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let parent = new_team(&pool, "Verein", None).await;
    let child = new_team(&pool, "Chor", Some(parent)).await;
    join(&pool, child, &me).await;
    let appointment = new_appointment(&pool, parent).await;
    let id = say(&pool, appointment, &me, "hallo").await;

    let error = delete(&frame, &me, id).await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert!(state(&pool, id).await.1.is_none());
}

#[sqlx::test]
async fn everyone_else_gets_the_same_not_found(pool: PgPool) {
    let (frame, me, team, appointment) = setup(&pool).await;
    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let own = say(&pool, appointment, &me, "meine").await;
    let outsiders = say(&pool, appointment, &outsider, "fremd").await;

    let gone_appointment = new_appointment(&pool, team).await;
    let in_gone_appointment = say(&pool, gone_appointment, &me, "weg").await;
    sqlx::query(
        "UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() \
         WHERE id = $1",
    )
    .bind(gone_appointment)
    .execute(&pool)
    .await
    .unwrap();

    let gone_team = new_team(&pool, "Alt", None).await;
    join(&pool, gone_team, &me).await;
    let appointment_of_gone_team = new_appointment(&pool, gone_team).await;
    let in_gone_team = say(&pool, appointment_of_gone_team, &me, "weg").await;
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(gone_team)
    .execute(&pool)
    .await
    .unwrap();

    let attempts = [
        ("unknown", &me, Uuid::new_v4()),
        ("non-member, own message of someone else", &outsider, own),
        ("non-member, even as author", &outsider, outsiders),
        ("deleted appointment", &me, in_gone_appointment),
        ("deleted team", &me, in_gone_team),
    ];
    // Der Außenstehende ist kein Mitglied, auch wenn die Nachricht von ihm stammt.
    for (label, principal, id) in attempts {
        let error = delete(&frame, principal, id).await.unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{label}");
        assert_eq!(error["params"], json!({}), "{label}");
    }
    for id in [own, outsiders, in_gone_appointment, in_gone_team] {
        assert_eq!(state(&pool, id).await.1, None);
    }
    assert_eq!(counts(&pool).await, (0, 0));
}

#[sqlx::test]
async fn dry_run_changes_nothing(pool: PgPool) {
    let (frame, me, _, appointment) = setup(&pool).await;
    let id = say(&pool, appointment, &me, "hallo").await;

    let outcome = frame
        .execute(
            &me,
            "message.delete",
            json!({ "message_id": id }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result, json!({ "id": id }));
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_eq!(state(&pool, id).await, (Some("hallo".to_owned()), None));
    assert_eq!(counts(&pool).await, (0, 0));
}

#[sqlx::test]
async fn a_failing_write_rolls_the_deletion_back(pool: PgPool) {
    let (frame, me, _, appointment) = setup(&pool).await;
    let id = say(&pool, appointment, &me, "hallo").await;
    sqlx::raw_sql(
        "CREATE FUNCTION fail_outbox() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN RAISE EXCEPTION 'outbox down'; END $$; \
         CREATE TRIGGER fail_outbox BEFORE INSERT ON outbox \
         FOR EACH ROW EXECUTE FUNCTION fail_outbox();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let error = delete(&frame, &me, id).await.unwrap_err();

    assert_ne!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(state(&pool, id).await, (Some("hallo".to_owned()), None));
    assert_eq!(counts(&pool).await, (0, 0));
}

/// Zwei gleichzeitige Löschungen derselben Nachricht: genau ein Verlaufseintrag, beide
/// Ergebnisse gleich. Der Trigger macht jede Änderung langsam, damit beide überlappen.
#[sqlx::test]
async fn concurrent_deletes_write_history_once(pool: PgPool) {
    let (frame, me, _, appointment) = setup(&pool).await;
    let id = say(&pool, appointment, &me, "hallo").await;
    sqlx::raw_sql(
        "CREATE FUNCTION slow_update() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN PERFORM pg_sleep(0.5); RETURN NEW; END $$; \
         CREATE TRIGGER slow_update BEFORE UPDATE ON message \
         FOR EACH ROW EXECUTE FUNCTION slow_update();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let (a, b) = tokio::join!(delete(&frame, &me, id), delete(&frame, &me, id));

    assert_eq!(a.unwrap(), json!({ "id": id }));
    assert_eq!(b.unwrap(), json!({ "id": id }));
    assert_eq!(counts(&pool).await, (1, 1));
}

/// `team.delete` und `message.delete` laufen gleichzeitig: Entweder löscht die Nachricht
/// zuerst (dann steht sie als Platzhalter da), oder sie sieht das gelöschte Team und endet mit
/// `not_found`; nie ein Fehler dazwischen.
#[sqlx::test]
async fn concurrent_team_delete_ends_with_exactly_one_outcome(pool: PgPool) {
    let (frame, me, team, appointment) = setup(&pool).await;
    let id = say(&pool, appointment, &me, "hallo").await;
    sqlx::raw_sql(
        "CREATE FUNCTION slow_update() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN PERFORM pg_sleep(0.5); RETURN NEW; END $$; \
         CREATE TRIGGER slow_update BEFORE UPDATE ON team \
         FOR EACH ROW EXECUTE FUNCTION slow_update();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let (deleted_team, deleted_message) = tokio::join!(
        call(
            &frame,
            &me,
            "team.delete",
            json!({ "team_id": team }),
            Run::Apply
        ),
        delete(&frame, &me, id),
    );

    deleted_team.unwrap();
    match deleted_message {
        Ok(result) => {
            assert_eq!(result, json!({ "id": id }));
            assert!(state(&pool, id).await.1.is_some());
        }
        Err(error) => {
            assert_eq!(error["code"], ErrorCode::NotFound.as_str());
            assert_eq!(state(&pool, id).await.1, None);
        }
    }
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let operation = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "message.delete")
        .unwrap();
    insta::assert_json_snapshot!("message_delete", operation);
}
