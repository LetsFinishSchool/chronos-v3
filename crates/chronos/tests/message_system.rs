//! Operation `message.record_system` (#426) über den Rahmen gegen echtes PostgreSQL. Die
//! Ereignisse entstehen durch die echten Termin-Operationen, damit Nutzlast und Operation
//! zusammenpassen. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain::appointments::AppointmentId;
use chronos_domain::messages::{MessageKind, list_messages_of_appointment};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Setup {
    frame: Frame,
    pool: PgPool,
    caller: Principal,
    appointment: Uuid,
}

async fn setup(pool: PgPool) -> Setup {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let caller = frame.test_actor(ActorKind::Person).await.unwrap();
    let team: Uuid = sqlx::query_scalar("INSERT INTO team (name) VALUES ('Chor') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(caller.id().uuid())
        .bind(team)
        .execute(&pool)
        .await
        .unwrap();
    let appointment: Uuid = sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, description, location, starts_at, \
             ends_at, time_zone) \
         VALUES ($1, 'meeting', 'Probe', 'Noten', 'Gemeindehaus', \
             '2027-01-15T17:30:00Z', '2027-01-15T19:00:00Z', 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .fetch_one(&pool)
    .await
    .unwrap();
    Setup {
        frame,
        pool,
        caller,
        appointment,
    }
}

impl Setup {
    /// Führt eine Termin-Operation aus und gibt die Kennung des neuesten Ereignisses zurück.
    async fn act(&self, operation: &str, mut params: Value) -> i64 {
        params["id"] = json!(self.appointment);
        self.frame
            .execute(&self.caller, operation, params, Uuid::new_v4(), Run::Apply)
            .await
            .unwrap();
        sqlx::query_scalar("SELECT max(id) FROM outbox")
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn record(&self, event_id: i64) -> Result<Value, Value> {
        self.frame
            .execute(
                &self.frame.rule_principal(),
                "message.record_system",
                json!({ "event_id": event_id }),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .map(|outcome| outcome.result)
            .map_err(|error| serde_json::to_value(error).unwrap())
    }

    async fn messages(&self) -> Vec<chronos_domain::messages::Message> {
        let mut connection = self.pool.acquire().await.unwrap();
        list_messages_of_appointment(
            &mut connection,
            AppointmentId::new(self.appointment),
            None,
            100,
        )
        .await
        .unwrap()
    }
}

#[sqlx::test]
async fn cancelling_and_reinstating_each_record_one_system_message(pool: PgPool) {
    let setup = setup(pool).await;

    let cancelled = setup.act("appointment.cancel", json!({})).await;
    let reinstated = {
        setup.record(cancelled).await.unwrap();
        setup.act("appointment.reinstate", json!({})).await
    };
    assert_eq!(
        setup.record(reinstated).await.unwrap(),
        json!({ "recorded": true })
    );

    let messages = setup.messages().await;
    let params: Vec<_> = messages.iter().map(|m| m.params.clone()).collect();
    assert_eq!(
        params,
        [
            Some(json!({ "type": "cancelled" })),
            Some(json!({ "type": "reinstated" }))
        ]
    );
    let rule = setup.frame.rule_principal().id();
    for (message, event) in messages.iter().zip([cancelled, reinstated]) {
        assert_eq!(message.kind, MessageKind::System);
        assert_eq!(message.body, None);
        assert_eq!(message.author_id, rule);
        assert_eq!(message.event_id, Some(event));
        assert_eq!(message.deleted_at, None);
    }
}

#[sqlx::test]
async fn a_new_time_is_recorded_with_old_and_new_values(pool: PgPool) {
    let setup = setup(pool).await;
    let event = setup
        .act(
            "appointment.update",
            json!({ "starts_local": "2027-01-16T18:00:00", "ends_local": "2027-01-16T20:30:00" }),
        )
        .await;

    assert_eq!(
        setup.record(event).await.unwrap(),
        json!({ "recorded": true })
    );

    let messages = setup.messages().await;
    assert_eq!(messages.len(), 1);
    assert_eq!(
        messages[0].params,
        Some(json!({
            "type": "updated",
            "time": {
                "starts_at": "2027-01-16T17:00:00Z",
                "ends_at": "2027-01-16T19:30:00Z",
                "previous_starts_at": "2027-01-15T17:30:00Z",
                "previous_ends_at": "2027-01-15T19:00:00Z",
                "time_zone": "Europe/Berlin",
            }
        }))
    );
}

#[sqlx::test]
async fn a_new_location_is_recorded_and_an_empty_one_is_null(pool: PgPool) {
    let setup = setup(pool).await;
    let moved = setup
        .act("appointment.update", json!({ "location": "Aula" }))
        .await;
    let cleared = setup
        .act("appointment.update", json!({ "location": "" }))
        .await;

    setup.record(moved).await.unwrap();
    setup.record(cleared).await.unwrap();

    let params: Vec<_> = setup
        .messages()
        .await
        .into_iter()
        .map(|m| m.params.unwrap())
        .collect();
    assert_eq!(
        params,
        [
            json!({ "type": "updated",
                    "location": { "location": null, "previous_location": "Gemeindehaus" } }),
            json!({ "type": "updated",
                    "location": { "location": null, "previous_location": "Aula" } }),
        ]
    );
}

#[sqlx::test]
async fn time_and_location_together_make_one_message_with_both_parts(pool: PgPool) {
    let setup = setup(pool).await;
    let event = setup
        .act(
            "appointment.update",
            json!({ "starts_local": "2027-01-16T18:00:00", "ends_local": "2027-01-16T20:30:00", "location": "Aula" }),
        )
        .await;

    setup.record(event).await.unwrap();

    let messages = setup.messages().await;
    assert_eq!(messages.len(), 1);
    let params = messages[0].params.as_ref().unwrap();
    assert_eq!(params["type"], "updated");
    assert_eq!(params["time"]["starts_at"], "2027-01-16T17:00:00Z");
    assert_eq!(
        params["location"],
        json!({ "location": "Aula", "previous_location": "Gemeindehaus" })
    );
}

#[sqlx::test]
async fn only_title_or_description_changes_create_nothing(pool: PgPool) {
    let setup = setup(pool).await;
    let event = setup
        .act(
            "appointment.update",
            json!({ "title": "Neue Probe", "description": "Andere Noten" }),
        )
        .await;

    assert_eq!(
        setup.record(event).await.unwrap(),
        json!({ "recorded": false })
    );
    assert!(setup.messages().await.is_empty());
}

#[sqlx::test]
async fn processing_the_same_event_twice_creates_one_message_and_one_history_entry(pool: PgPool) {
    let setup = setup(pool).await;
    let event = setup.act("appointment.cancel", json!({})).await;

    let first = setup.record(event).await.unwrap();
    let second = setup.record(event).await.unwrap();

    assert_eq!(first, json!({ "recorded": true }));
    assert_eq!(second, json!({ "recorded": false }));
    assert_eq!(setup.messages().await.len(), 1);
    let entries: i64 =
        sqlx::query_scalar("SELECT count(*) FROM history WHERE action = 'message.record_system'")
            .fetch_one(&setup.pool)
            .await
            .unwrap();
    assert_eq!(entries, 1);
}

#[sqlx::test]
async fn the_history_entry_names_the_message_the_rule_and_the_correlation_id_of_the_event(
    pool: PgPool,
) {
    let setup = setup(pool).await;
    let event = setup.act("appointment.cancel", json!({})).await;
    let correlation_id: Uuid =
        sqlx::query_scalar("SELECT correlation_id FROM outbox WHERE id = $1")
            .bind(event)
            .fetch_one(&setup.pool)
            .await
            .unwrap();

    setup
        .frame
        .execute(
            &setup.frame.rule_principal(),
            "message.record_system",
            json!({ "event_id": event }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    let entry: (Uuid, String, Uuid, Uuid) = sqlx::query_as(
        "SELECT actor, object_kind, object_id, correlation_id FROM history \
         WHERE action = 'message.record_system'",
    )
    .fetch_one(&setup.pool)
    .await
    .unwrap();
    let message = &setup.messages().await[0];
    assert_eq!(
        entry,
        (
            setup.frame.rule_principal().id().uuid(),
            "message".to_owned(),
            message.id.uuid(),
            correlation_id
        )
    );
}

#[sqlx::test]
async fn a_system_message_emits_no_event_and_plans_no_notification(pool: PgPool) {
    let setup = setup(pool).await;
    let event = setup.act("appointment.cancel", json!({})).await;
    let events_before: i64 = sqlx::query_scalar("SELECT count(*) FROM outbox")
        .fetch_one(&setup.pool)
        .await
        .unwrap();

    setup.record(event).await.unwrap();

    let events_after: i64 = sqlx::query_scalar("SELECT count(*) FROM outbox")
        .fetch_one(&setup.pool)
        .await
        .unwrap();
    let notifications: i64 = sqlx::query_scalar("SELECT count(*) FROM notification")
        .fetch_one(&setup.pool)
        .await
        .unwrap();
    assert_eq!((events_after, notifications), (events_before, 0));
}

#[sqlx::test]
async fn an_appointment_that_is_gone_records_nothing(pool: PgPool) {
    let setup = setup(pool).await;
    let event = setup.act("appointment.cancel", json!({})).await;
    sqlx::query("DELETE FROM appointment WHERE id = $1")
        .bind(setup.appointment)
        .execute(&setup.pool)
        .await
        .unwrap();

    assert_eq!(
        setup.record(event).await.unwrap(),
        json!({ "recorded": false })
    );
    let messages: i64 = sqlx::query_scalar("SELECT count(*) FROM message")
        .fetch_one(&setup.pool)
        .await
        .unwrap();
    assert_eq!(messages, 0);
}

#[sqlx::test]
async fn a_soft_deleted_appointment_still_gets_its_message(pool: PgPool) {
    let setup = setup(pool).await;
    let event = setup.act("appointment.cancel", json!({})).await;
    sqlx::query("UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1")
        .bind(setup.appointment)
        .execute(&setup.pool)
        .await
        .unwrap();

    assert_eq!(
        setup.record(event).await.unwrap(),
        json!({ "recorded": true })
    );
    assert_eq!(setup.messages().await.len(), 1);
}

#[sqlx::test]
async fn messages_are_ordered_by_the_time_of_the_event_not_of_processing(pool: PgPool) {
    let setup = setup(pool).await;
    let cancelled = setup.act("appointment.cancel", json!({})).await;
    let reinstated = setup.act("appointment.reinstate", json!({})).await;
    sqlx::query("UPDATE outbox SET created_at = '2027-01-01T10:00:00Z' WHERE id = $1")
        .bind(cancelled)
        .execute(&setup.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE outbox SET created_at = '2027-01-01T10:00:05.123456Z' WHERE id = $1")
        .bind(reinstated)
        .execute(&setup.pool)
        .await
        .unwrap();

    setup.record(reinstated).await.unwrap();
    setup.record(cancelled).await.unwrap();

    let messages = setup.messages().await;
    let types: Vec<_> = messages
        .iter()
        .map(|m| m.params.as_ref().unwrap()["type"].clone())
        .collect();
    assert_eq!(types, [json!("cancelled"), json!("reinstated")]);
    assert_eq!(
        messages[1].created_at.to_string(),
        "2027-01-01T10:00:05.123456Z"
    );
}

#[sqlx::test]
async fn an_unknown_event_is_not_found_and_another_type_is_a_validation_error(pool: PgPool) {
    let setup = setup(pool).await;
    let created = setup
        .act("appointment.update", json!({ "title": "x" }))
        .await;
    sqlx::query("UPDATE outbox SET event = 'appointment.created' WHERE id = $1")
        .bind(created)
        .execute(&setup.pool)
        .await
        .unwrap();

    let unknown = setup.record(created + 1000).await.unwrap_err();
    let other = setup.record(created).await.unwrap_err();

    assert_eq!(unknown["code"], json!(ErrorCode::NotFound));
    assert_eq!(other["code"], json!(ErrorCode::ValidationError));
    assert_eq!(other["params"]["field"], "event_id");
    assert_eq!(other["params"]["reason"], "unsupported_event");
}

#[sqlx::test]
async fn only_the_rule_actor_may_run_it(pool: PgPool) {
    let setup = setup(pool).await;
    let event = setup.act("appointment.cancel", json!({})).await;

    let result = setup
        .frame
        .execute(
            &setup.caller,
            "message.record_system",
            json!({ "event_id": event }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await;

    assert!(result.is_err());
    assert!(setup.messages().await.is_empty());
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let operation = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "message.record_system")
        .unwrap();
    insta::assert_json_snapshot!(operation);
}

#[sqlx::test]
async fn an_older_event_without_previous_location_gets_a_message_without_it(pool: PgPool) {
    let setup = setup(pool).await;
    let event = setup
        .act("appointment.update", json!({ "location": "Aula" }))
        .await;
    sqlx::query("UPDATE outbox SET payload = payload - 'previous_location' WHERE id = $1")
        .bind(event)
        .execute(&setup.pool)
        .await
        .unwrap();

    assert_eq!(
        setup.record(event).await.unwrap(),
        json!({ "recorded": true })
    );
    assert_eq!(
        setup.messages().await[0].params,
        Some(json!({ "type": "updated",
                     "location": { "location": "Aula", "previous_location": null } }))
    );
}
