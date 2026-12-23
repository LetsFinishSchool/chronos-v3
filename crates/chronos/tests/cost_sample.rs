//! Stichprobe nach QA-009 (#324): Jeder Kostenposten führt zur auslösenden Aktion zurück, und die
//! Summe der Posten entspricht einer vorgegebenen Anbieterrechnung auf den Mikro-Euro genau.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::costs::{Attribution, CostItem, CostRecorder, MicroEur, Outcome};
use chronos_core::{ActorKind, Environment, Frame, Run};
// Bindet `chronos-domain` ein, damit die Operationen im Verzeichnis der Operationen stehen.
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const AMOUNTS_MICRO_EUR: [i64; 10] = [
    1, 3, 17, 4_999, 12_345, 100_000, 250_001, 999_999, 1_000_000, 7_654_321,
];

#[sqlx::test]
async fn ten_items_trace_back_to_their_action_and_add_up_to_the_invoice(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let caller = frame.test_actor(ActorKind::Person).await.unwrap();
    let operator = frame.test_operator().await.unwrap();
    let team: Uuid =
        sqlx::query_scalar("INSERT INTO team (name) VALUES ('Jugendchor') RETURNING id")
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(caller.id().uuid())
        .bind(team)
        .execute(&pool)
        .await
        .unwrap();
    let recorder = CostRecorder::new(pool.clone());

    // (Posten, Korrelations-ID, Termin) je echter Operation
    let mut expected = Vec::new();
    for (index, amount) in AMOUNTS_MICRO_EUR.into_iter().enumerate() {
        let correlation_id = Uuid::new_v4();
        let params = json!({
            "team_id": team,
            "kind": "meeting",
            "title": format!("Probe {index}"),
            "starts_local": "2027-01-15T18:30",
            "ends_local": "2027-01-15T20:00",
        });
        let appointment = frame
            .execute(
                &caller,
                "appointment.create",
                params,
                correlation_id,
                Run::Apply,
            )
            .await
            .unwrap()
            .result["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let item = recorder
            .record(&CostItem {
                attribution: Attribution::Person(caller.id()),
                trigger_name: "appointment.created".to_owned(),
                correlation_id,
                provider: "mail".to_owned(),
                unit: "email".to_owned(),
                quantity: 1,
                amount: MicroEur::new(amount).unwrap(),
                outcome: if index == 4 {
                    Outcome::Failed
                } else {
                    Outcome::Succeeded
                },
            })
            .await
            .unwrap();
        expected.push((item.uuid(), correlation_id, appointment));
    }
    let invoice: i64 = AMOUNTS_MICRO_EUR.iter().sum();

    for (item, correlation_id, appointment) in &expected {
        let traced = frame
            .execute(
                &operator,
                "cost.trace",
                json!({ "id": item }),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap()
            .result;
        assert_eq!(traced["item"]["correlation_id"], json!(correlation_id));
        let history = traced["history"].as_array().unwrap();
        assert_eq!(history.len(), 1, "item {item}");
        assert_eq!(history[0]["action"], "appointment.create");
        assert_eq!(history[0]["object_id"], json!(appointment));
        assert_eq!(history[0]["actor"], json!(caller.id().uuid()));
        assert_eq!(traced["events"][0]["name"], "appointment.created");
    }

    let mut listed_sum = 0_i64;
    let mut listed = 0;
    let mut failed = 0;
    let mut cursor = Value::Null;
    loop {
        let params = json!({
            "from": "2000-01-01T00:00:00Z",
            "to": "2100-01-01T00:00:00Z",
            "limit": 4,
            "cursor": cursor,
        });
        let page = frame
            .execute(&operator, "cost.list", params, Uuid::new_v4(), Run::Apply)
            .await
            .unwrap()
            .result;
        for item in page["items"].as_array().unwrap() {
            listed += 1;
            listed_sum += item["amount_micro_eur"].as_i64().unwrap();
            failed += i32::from(item["outcome"] == "failed");
        }
        cursor = page["next_cursor"].clone();
        if cursor.is_null() {
            break;
        }
    }

    assert_eq!(listed, 10);
    assert_eq!(failed, 1);
    assert_eq!(listed_sum, invoice);
}
