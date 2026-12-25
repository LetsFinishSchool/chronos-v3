//! `RecordingCostSink` (#504): Versand über die echten Kanäle landet als Posten in `cost_item`,
//! mit dem Betrag aus dem Tarif. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL`
//! und `DATABASE_URL_APP`.

use std::time::Duration;

use chronos_channels::testing::{ACCEPT, Script, mock_server};
use chronos_channels::{Channel, Charge, EmailChannel, Message, Outcome, Target};
use chronos_core::costs::{
    Billing, CostRecorder, CostSink, Metered, MicroEur, RecordingCostSink, Tariffs,
};
use chronos_core::{Environment, Frame, PersonId, Run};
use chronos_domain as _;
use serde_json::json;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use uuid::Uuid;

fn sink(pool: &PgPool, tariffs: &str) -> RecordingCostSink {
    RecordingCostSink::new(CostRecorder::new(pool.clone()), tariffs.parse().unwrap())
}

fn charge(person: PersonId, correlation_id: Uuid) -> Charge {
    Charge {
        person,
        team: None,
        trigger_name: "appointment.created".to_owned(),
        correlation_id,
    }
}

fn message() -> Message {
    Message {
        subject: "Betreff".to_owned(),
        text: "Text".to_owned(),
        url: "/termine".to_owned(),
    }
}

async fn send_email(
    port: u16,
    costs: RecordingCostSink,
    charge: &Charge,
) -> Result<Outcome, chronos_channels::ChannelError> {
    EmailChannel::plaintext_for_tests(port, "Chronos <chronos@example.org>", costs)
        .unwrap()
        .send(
            &message(),
            &Target::Address("p@example.org".to_owned()),
            charge,
        )
        .await
}

type Row = (
    String,
    String,
    i64,
    i64,
    String,
    Option<Uuid>,
    Option<Uuid>,
    Uuid,
    String,
);

async fn items(pool: &PgPool) -> Vec<Row> {
    sqlx::query_as(
        "SELECT provider, unit, quantity, amount_micro_eur, outcome, person_id, team_id, \
         correlation_id, trigger_name FROM cost_item ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test]
async fn a_sent_email_is_booked_once_at_the_tariff_for_the_recipient(pool: PgPool) {
    let (port, _relay) = mock_server(ACCEPT).await;
    let person = PersonId::new(Uuid::new_v4());
    let correlation_id = Uuid::new_v4();

    let outcome = send_email(
        port,
        sink(&pool, "smtp/email=1000"),
        &charge(person, correlation_id),
    )
    .await;

    assert_eq!(outcome.unwrap(), Outcome::Delivered);
    assert_eq!(
        items(&pool).await,
        [(
            "smtp".to_owned(),
            "email".to_owned(),
            1,
            1000,
            "succeeded".to_owned(),
            Some(person.uuid()),
            None,
            correlation_id,
            "appointment.created".to_owned()
        )]
    );
}

#[sqlx::test]
async fn without_a_tariff_the_email_is_booked_with_zero(pool: PgPool) {
    let (port, _relay) = mock_server(ACCEPT).await;

    send_email(
        port,
        sink(&pool, ""),
        &charge(PersonId::new(Uuid::new_v4()), Uuid::new_v4()),
    )
    .await
    .unwrap();

    let rows = items(&pool).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].3, 0);
}

#[sqlx::test]
async fn a_refusal_by_the_server_is_booked_as_failed_with_the_price(pool: PgPool) {
    for rcpt in ["451 try later", "550 no such user"] {
        let (port, _relay) = mock_server(Script {
            rcpt,
            data_end: "250 queued",
        })
        .await;

        let outcome = send_email(
            port,
            sink(&pool, "smtp/email=1000"),
            &charge(PersonId::new(Uuid::new_v4()), Uuid::new_v4()),
        )
        .await;

        assert!(outcome.is_err(), "{rcpt}");
    }

    let rows = items(&pool).await;
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.4 == "failed" && row.3 == 1000));
}

#[sqlx::test]
async fn a_connection_error_is_not_booked(pool: PgPool) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);

    let outcome = send_email(
        port,
        sink(&pool, "smtp/email=1000"),
        &charge(PersonId::new(Uuid::new_v4()), Uuid::new_v4()),
    )
    .await;

    assert!(outcome.is_err());
    assert!(items(&pool).await.is_empty());
}

#[sqlx::test]
async fn a_push_is_booked_with_amount_zero(pool: PgPool) {
    let person = PersonId::new(Uuid::new_v4());
    let meta = charge(person, Uuid::new_v4()).meta("web-push", "push");

    let settled = sink(&pool, "smtp/email=1000")
        .metered(meta, async {
            Metered::<_, String>::Succeeded {
                value: (),
                billing: Billing {
                    quantity: 1,
                    amount: MicroEur::ZERO,
                },
            }
        })
        .await;

    assert!(settled.booking.unwrap().is_some());
    let rows = items(&pool).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].0.as_str(), rows[0].1.as_str(), rows[0].2, rows[0].3),
        ("web-push", "push", 1, 0)
    );
}

#[sqlx::test]
async fn a_call_without_a_bill_is_not_booked(pool: PgPool) {
    let meta = charge(PersonId::new(Uuid::new_v4()), Uuid::new_v4()).meta("web-push", "push");

    let settled = sink(&pool, "")
        .metered(meta, async {
            Metered::<(), _>::Failed {
                error: "unreachable",
                billing: None,
            }
        })
        .await;

    assert_eq!(settled.result, Err("unreachable"));
    assert!(matches!(settled.booking, Ok(None)));
    assert!(items(&pool).await.is_empty());
}

#[sqlx::test]
async fn a_booking_error_leaves_the_email_delivered(pool: PgPool) {
    let (port, _relay) = mock_server(ACCEPT).await;
    let unreachable = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(300))
        .connect_lazy("postgres://nobody@127.0.0.1:1/none")
        .unwrap();
    let costs = RecordingCostSink::new(CostRecorder::new(unreachable), Tariffs::default());

    let outcome = send_email(
        port,
        costs,
        &charge(PersonId::new(Uuid::new_v4()), Uuid::new_v4()),
    )
    .await;

    assert_eq!(outcome.unwrap(), Outcome::Delivered);
    assert!(items(&pool).await.is_empty());
}

#[sqlx::test]
async fn the_operator_sees_the_item_and_its_trigger_in_cost_list_and_cost_trace(pool: PgPool) {
    let (port, _relay) = mock_server(ACCEPT).await;
    let correlation_id = Uuid::new_v4();
    send_email(
        port,
        sink(&pool, "smtp/email=1000"),
        &charge(PersonId::new(Uuid::new_v4()), correlation_id),
    )
    .await
    .unwrap();
    let frame = Frame::new(pool.clone(), Environment::Test);
    let operator = frame.test_operator().await.unwrap();

    let listed = frame
        .execute(
            &operator,
            "cost.list",
            json!({ "from": "2000-01-01T00:00:00Z", "to": "2100-01-01T00:00:00Z" }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap()
        .result;
    let [item] = listed["items"].as_array().unwrap().as_slice() else {
        panic!("expected one item: {listed}");
    };
    assert_eq!(item["trigger_name"], "appointment.created");
    assert_eq!(item["provider"], "smtp");
    assert_eq!(item["amount_micro_eur"], 1000);

    let traced = frame
        .execute(
            &operator,
            "cost.trace",
            json!({ "id": item["id"] }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap()
        .result;
    assert_eq!(traced["item"]["correlation_id"], json!(correlation_id));
    assert_eq!(traced["item"]["trigger_name"], "appointment.created");
}
