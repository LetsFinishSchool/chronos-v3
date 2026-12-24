//! Operation `response.remind_due` (#507) über den Rahmen gegen echtes PostgreSQL, mit festem
//! „jetzt“. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::time;
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Festes „jetzt“ der Tests, ein Mittwoch.
const NOW: &str = "2027-03-03T07:00:00Z";

async fn add_team(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name) VALUES ('Chor') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Termin, dessen Beginn `hours` Stunden nach `NOW` liegt.
async fn add_appointment(pool: &PgPool, team: Uuid, kind: &str, hours: i64) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, $2, 'Probe', $3::timestamptz + make_interval(hours => $4::int), \
                 CASE WHEN $2 = 'meeting' \
                      THEN $3::timestamptz + make_interval(hours => $4::int + 1) END, \
                 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .bind(kind)
    .bind(NOW)
    .bind(i32::try_from(hours).unwrap())
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn remind_at(frame: &Frame, now: &str) -> Value {
    frame
        .execute(
            &frame.rule_principal(),
            "response.remind_due",
            json!({ "now": now }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap()
        .result
}

/// Zeitpunkt `hours` Stunden nach `NOW`.
fn later(hours: i64) -> String {
    let now: chronos_core::time::Timestamp = NOW.parse().unwrap();
    time::from_micros(time::micros(now) + hours * 3_600_000_000)
        .unwrap()
        .to_string()
}

async fn events(pool: &PgPool) -> Vec<Value> {
    sqlx::query_scalar("SELECT payload FROM outbox WHERE event = 'response.reminder' ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn rows(pool: &PgPool) -> Vec<(String, bool)> {
    sqlx::query_as("SELECT stage, skipped FROM response_reminder ORDER BY stage, skipped")
        .fetch_all(pool)
        .await
        .unwrap()
}

fn reminded(result: &Value) -> u64 {
    result["reminded_appointments"].as_u64().unwrap()
}

#[sqlx::test]
async fn an_appointment_in_a_week_gets_one_reminder_then_one_at_three_days_then_none(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = add_team(&pool).await;
    let appointment = add_appointment(&pool, team, "meeting", 7 * 24).await;

    // Genau sieben Tage vorher ist die Stufe fällig; kurz davor noch nicht.
    assert_eq!(reminded(&remind_at(&frame, &later(-1)).await), 0);
    assert_eq!(reminded(&remind_at(&frame, NOW).await), 1);
    assert_eq!(
        events(&pool).await,
        vec![json!({ "appointments": [{ "id": appointment, "stage": "week" }] })]
    );
    assert_eq!(reminded(&remind_at(&frame, &later(24)).await), 0);

    assert_eq!(reminded(&remind_at(&frame, &later(4 * 24)).await), 1);
    assert_eq!(
        events(&pool).await[1],
        json!({ "appointments": [{ "id": appointment, "stage": "days3" }] })
    );
    assert_eq!(reminded(&remind_at(&frame, &later(5 * 24)).await), 0);
    assert_eq!(reminded(&remind_at(&frame, &later(7 * 24 - 1)).await), 0);
    assert_eq!(events(&pool).await.len(), 2);
    // Nach dem Beginn kommt nichts mehr.
    assert_eq!(reminded(&remind_at(&frame, &later(7 * 24 + 1)).await), 0);
}

#[sqlx::test]
async fn a_second_run_creates_nothing(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = add_team(&pool).await;
    add_appointment(&pool, team, "meeting", 48).await;

    assert_eq!(reminded(&remind_at(&frame, NOW).await), 1);
    assert_eq!(reminded(&remind_at(&frame, NOW).await), 0);
    assert_eq!(events(&pool).await.len(), 1);
}

#[sqlx::test]
async fn two_workers_at_the_same_time_create_one_event(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = add_team(&pool).await;
    for hours in [48, 100, 160] {
        add_appointment(&pool, team, "meeting", hours).await;
    }

    let (first, second) = tokio::join!(remind_at(&frame, NOW), remind_at(&frame, NOW));

    assert_eq!(reminded(&first) + reminded(&second), 3);
    let events = events(&pool).await;
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0]["appointments"].as_array().unwrap().len(), 3);
}

#[sqlx::test]
async fn an_appointment_within_three_days_skips_the_week_stage_for_good(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = add_team(&pool).await;
    let appointment = add_appointment(&pool, team, "meeting", 2 * 24).await;

    assert_eq!(reminded(&remind_at(&frame, NOW).await), 1);
    assert_eq!(
        events(&pool).await,
        vec![json!({ "appointments": [{ "id": appointment, "stage": "days3" }] })]
    );
    assert_eq!(
        rows(&pool).await,
        vec![("days3".to_owned(), false), ("week".to_owned(), true)]
    );
    assert_eq!(reminded(&remind_at(&frame, &later(24)).await), 0);
    assert_eq!(events(&pool).await.len(), 1);
}

#[sqlx::test]
async fn cancelled_deleted_started_and_deadline_appointments_trigger_nothing(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = add_team(&pool).await;
    let cancelled = add_appointment(&pool, team, "meeting", 48).await;
    let deleted = add_appointment(&pool, team, "meeting", 48).await;
    add_appointment(&pool, team, "meeting", -1).await;
    add_appointment(&pool, team, "meeting", 8 * 24).await;
    add_appointment(&pool, team, "deadline", 48).await;
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(cancelled)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() \
         WHERE id = $1",
    )
    .bind(deleted)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(reminded(&remind_at(&frame, NOW).await), 0);
    assert!(events(&pool).await.is_empty());
    assert!(rows(&pool).await.is_empty());
}

#[sqlx::test]
async fn a_moved_appointment_is_reminded_again_for_the_new_start(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = add_team(&pool).await;
    let appointment = add_appointment(&pool, team, "meeting", 48).await;
    assert_eq!(reminded(&remind_at(&frame, NOW).await), 1);

    sqlx::query(
        "UPDATE appointment SET starts_at = starts_at + interval '1 day', \
                                ends_at = ends_at + interval '1 day' WHERE id = $1",
    )
    .bind(appointment)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(reminded(&remind_at(&frame, NOW).await), 1);
    assert_eq!(events(&pool).await.len(), 2);
}

#[sqlx::test]
async fn the_event_comes_from_the_rule_actor(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = add_team(&pool).await;
    add_appointment(&pool, team, "meeting", 48).await;

    remind_at(&frame, NOW).await;

    let kind: String = sqlx::query_scalar(
        "SELECT p.kind FROM outbox o JOIN person p ON p.id = o.actor \
         WHERE o.event = 'response.reminder'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(kind, "rule");
}

#[sqlx::test]
async fn only_the_rule_actor_may_run_it_and_the_time_must_be_valid(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();

    let refused = frame
        .execute(
            &person,
            "response.remind_due",
            json!({}),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap_err();
    assert_eq!(refused.code, ErrorCode::NotFound);

    let invalid = frame
        .execute(
            &frame.rule_principal(),
            "response.remind_due",
            json!({ "now": "gestern" }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap_err();
    assert_eq!(invalid.code, ErrorCode::ValidationError);
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let operation = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "response.remind_due")
        .unwrap();
    insta::assert_json_snapshot!(operation);
}
