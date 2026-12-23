//! Operation `cost.trace` (#324) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
// Bindet `chronos-domain` ein, damit die Operation im Verzeichnis der Operationen steht.
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn insert_item(pool: &PgPool, correlation_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO cost_item (person_id, trigger_name, correlation_id, provider, unit, \
         quantity, amount_micro_eur, outcome, occurred_at) \
         VALUES ($1, 'appointment.created', $2, 'mail', 'email', 1, 42, 'succeeded', now()) \
         RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(correlation_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn trace(frame: &Frame, caller: &Principal, id: Uuid) -> Result<Value, Value> {
    frame
        .execute(
            caller,
            "cost.trace",
            json!({ "id": id }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn create_appointment(
    frame: &Frame,
    pool: &PgPool,
    correlation_id: Uuid,
) -> (Principal, Uuid) {
    let caller = frame.test_actor(ActorKind::Person).await.unwrap();
    let team: Uuid =
        sqlx::query_scalar("INSERT INTO team (name) VALUES ('Jugendchor') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap();
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(caller.id().uuid())
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
    let params = json!({
        "team_id": team,
        "kind": "meeting",
        "title": "Probe",
        "starts_local": "2027-01-15T18:30",
        "ends_local": "2027-01-15T20:00",
    });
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
    (
        caller,
        outcome.result["id"]
            .as_str()
            .map(|id| id.parse().unwrap())
            .unwrap(),
    )
}

#[sqlx::test]
async fn finds_history_and_events_with_the_same_correlation_id_and_nothing_else(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let correlation_id = Uuid::new_v4();
    let (caller, appointment) = create_appointment(&frame, &pool, correlation_id).await;
    // Eine fremde Aktion unter anderer Korrelations-ID darf nicht auftauchen.
    let other = Uuid::new_v4();
    frame
        .execute(
            &caller,
            "appointment.create",
            json!({
                "team_id": sqlx::query_scalar::<_, Uuid>("SELECT team_id FROM membership LIMIT 1")
                    .fetch_one(&pool).await.unwrap(),
                "kind": "meeting", "title": "Andere",
                "starts_local": "2027-01-16T18:30", "ends_local": "2027-01-16T20:00",
            }),
            other,
            Run::Apply,
        )
        .await
        .unwrap();
    let id = insert_item(&pool, correlation_id).await;
    let operator = frame.test_operator().await.unwrap();

    let traced = trace(&frame, &operator, id).await.unwrap();

    assert_eq!(traced["item"]["id"], json!(id));
    assert_eq!(traced["item"]["correlation_id"], json!(correlation_id));
    let history = traced["history"].as_array().unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["action"], "appointment.create");
    assert_eq!(history[0]["object_kind"], "appointment");
    assert_eq!(history[0]["object_id"], json!(appointment));
    assert_eq!(history[0]["actor"], json!(caller.id().uuid()));
    assert!(history[0]["occurred_at"].is_string());
    let events = traced["events"].as_array().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["name"], "appointment.created");
    assert!(events[0]["occurred_at"].is_string());
    assert!(events[0].get("payload").is_none());
}

#[sqlx::test]
async fn an_item_without_matching_history_has_empty_lists(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let operator = frame.test_operator().await.unwrap();
    let id = insert_item(&pool, Uuid::new_v4()).await;

    let traced = trace(&frame, &operator, id).await.unwrap();

    assert_eq!(traced["history"], json!([]));
    assert_eq!(traced["events"], json!([]));
    assert_eq!(traced["item"]["amount_micro_eur"], 42);
}

#[sqlx::test]
async fn an_unknown_item_is_not_found(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let operator = frame.test_operator().await.unwrap();

    let error = trace(&frame, &operator, Uuid::new_v4()).await.unwrap_err();

    assert_eq!(error["code"], "not_found");
}

#[sqlx::test]
async fn everyone_but_the_operator_gets_not_found(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let id = insert_item(&pool, Uuid::new_v4()).await;
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    for actor in [person, guest, frame.rule_principal()] {
        let error = frame
            .execute(
                &actor,
                "cost.trace",
                json!({ "id": id }),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::NotFound);
    }
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let operation = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "cost.trace")
        .unwrap();
    insta::assert_json_snapshot!(operation);
}
