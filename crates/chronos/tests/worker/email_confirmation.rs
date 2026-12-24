//! Bestätigungsmail (#329) von der Eingabe der Adresse über Planer, Zustelllauf und Testkanal bis
//! zur Bestätigung, gegen echtes PostgreSQL.

use std::sync::{Arc, Mutex};

use chronos_channels::{Channel, ChannelError, Charge, Message, Outcome, Target};
use chronos_core::{
    ActorKind, ConsumerRegistry, Environment, Error, Frame, Outbox, OutboxEvent, PersonId,
    Principal, Run,
};
use chronos_domain::notifications::{Planned, Planner, planned_events};
use chronos_domain::register_planner;
use chronos_i18n::Catalog;
use chronos_worker::{ChannelRegistry, DeliveryConfig, PlanConsumer, Renderer, deliver_due};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

const PUBLIC_URL: &str = "https://chronos.example";
const OTHER_EVENT: &str = "email_confirmation_run.other";

/// Eine Benachrichtigung anderer Art an die Auslöserin, um zu zeigen, dass die unbestätigte
/// Adresse nur die Bestätigungsmail bekommt.
struct OtherPlanner;

impl Planner for OtherPlanner {
    const EVENT: &'static str = OTHER_EVENT;

    async fn plan(_: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        Ok(vec![Planned {
            recipient: PersonId::new(event.actor),
            params: json!({}),
        }])
    }
}
register_planner!(OtherPlanner);

#[derive(Clone)]
struct Mailbox {
    sent: Arc<Mutex<Vec<(Message, Target)>>>,
    answer: Arc<Mutex<Result<Outcome, ChannelError>>>,
}

impl Mailbox {
    fn new() -> Self {
        Self {
            sent: Arc::default(),
            answer: Arc::new(Mutex::new(Ok(Outcome::Delivered))),
        }
    }

    fn answering(self, answer: Result<Outcome, ChannelError>) -> Self {
        *self.answer.lock().unwrap() = answer;
        self
    }

    fn sent(&self) -> Vec<(Message, Target)> {
        self.sent.lock().unwrap().clone()
    }
}

impl Channel for Mailbox {
    fn name(&self) -> &'static str {
        "email"
    }

    async fn send(
        &self,
        message: &Message,
        target: &Target,
        _: &Charge,
    ) -> Result<Outcome, ChannelError> {
        self.sent
            .lock()
            .unwrap()
            .push((message.clone(), target.clone()));
        self.answer.lock().unwrap().clone()
    }
}

fn renderer() -> Renderer {
    Renderer::new(Catalog::new()).with_public_url(PUBLIC_URL)
}

async fn setup(pool: &PgPool) -> (Frame, Principal) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    (frame, person)
}

async fn call(frame: &Frame, caller: &Principal, operation: &str, params: Value) -> Value {
    frame
        .execute(caller, operation, params, Uuid::new_v4(), Run::Apply)
        .await
        .unwrap()
        .result
}

async fn plan_and_deliver(pool: &PgPool, frame: &Frame, mailbox: &Mailbox) {
    let mut registry = ConsumerRegistry::new();
    for event in planned_events() {
        registry.register(event, PlanConsumer::new(frame.clone()));
    }
    Outbox::new(pool.clone())
        .process_batch(&registry, 50)
        .await
        .unwrap();
    let mut channels = ChannelRegistry::new();
    channels.register(mailbox.clone());
    let config = DeliveryConfig::default();
    while deliver_due(frame, &channels, &renderer(), &config).await > 0 {}
}

fn token_in(message: &Message) -> String {
    message
        .text
        .split("#token=")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .unwrap()
        .to_owned()
}

async fn rows(pool: &PgPool) -> Vec<(String, String, String, Option<String>, Value)> {
    sqlx::query_as("SELECT kind, channel, status, last_error, params FROM notification ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn the_mail_goes_to_the_unconfirmed_address_and_the_link_confirms_it(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    sqlx::query(
        "INSERT INTO push_subscription (person, endpoint, p256dh, auth) VALUES ($1, $2, 'k', 'a')",
    )
    .bind(person.id().uuid())
    .bind("https://push.example/abo")
    .execute(&pool)
    .await
    .unwrap();
    let mailbox = Mailbox::new();

    call(
        &frame,
        &person,
        "person.set_email",
        json!({ "email": "anna@example.org" }),
    )
    .await;
    plan_and_deliver(&pool, &frame, &mailbox).await;

    let sent = mailbox.sent();
    assert_eq!(sent.len(), 1);
    let (message, target) = &sent[0];
    assert!(matches!(target, Target::Address(address) if address == "anna@example.org"));
    assert_eq!(message.subject, "E-Mail-Adresse bestätigen");
    assert!(
        message
            .text
            .contains(&format!("{PUBLIC_URL}/profil/email-bestaetigen#token="))
    );
    let confirmed = call(
        &frame,
        &person,
        "person.confirm_email",
        json!({ "token": token_in(message) }),
    )
    .await;
    assert_eq!(confirmed["email_confirmed"], true);
    // Kein Push trotz Abo, keine weitere Zeile, kein Rückfall.
    let rows = rows(&pool).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, "person.email_confirmation_requested");
    assert_eq!(rows[0].1, "email");
    assert_eq!(rows[0].2, "sent");
}

#[sqlx::test]
async fn the_unconfirmed_address_gets_nothing_else(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    let mailbox = Mailbox::new();
    call(
        &frame,
        &person,
        "person.set_email",
        json!({ "email": "anna@example.org" }),
    )
    .await;
    sqlx::query(
        "INSERT INTO outbox (event, payload, actor, correlation_id) VALUES ($1, '{}', $2, $3)",
    )
    .bind(OTHER_EVENT)
    .bind(person.id().uuid())
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await
    .unwrap();

    plan_and_deliver(&pool, &frame, &mailbox).await;

    assert_eq!(mailbox.sent().len(), 1);
    let other: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT status, last_error FROM notification WHERE kind = $1")
            .bind(OTHER_EVENT)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        other,
        [("skipped".to_owned(), Some("no_target".to_owned()))]
    );
}

#[sqlx::test]
async fn the_plain_token_stays_only_until_the_mail_is_sent(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    let mailbox = Mailbox::new();
    call(
        &frame,
        &person,
        "person.set_email",
        json!({ "email": "anna@example.org" }),
    )
    .await;
    let (frame_for_plan, mut registry) = (frame.clone(), ConsumerRegistry::new());
    for event in planned_events() {
        registry.register(event, PlanConsumer::new(frame_for_plan.clone()));
    }
    Outbox::new(pool.clone())
        .process_batch(&registry, 50)
        .await
        .unwrap();

    // Geplant, aber noch nicht versandt: nur hier steht der Link.
    let planned = rows(&pool).await;
    let link = planned[0].4["url"].as_str().unwrap().to_owned();
    let token = link.split("#token=").nth(1).unwrap().to_owned();
    assert_eq!(planned[0].2, "pending");
    assert_eq!(dump(&pool, &token).await, ["notification"]);

    plan_and_deliver(&pool, &frame, &mailbox).await;

    assert_eq!(mailbox.sent().len(), 1);
    assert!(mailbox.sent()[0].0.text.contains(&token));
    assert!(dump(&pool, &token).await.is_empty());
    assert_eq!(rows(&pool).await[0].4.get("url"), None);
}

/// Tabellen, in deren Inhalt das Token im Klartext vorkommt.
async fn dump(pool: &PgPool, token: &str) -> Vec<String> {
    let texts: [(&str, String); 4] = [
        (
            "email_confirmation",
            sqlx::query_scalar(
                "SELECT coalesce(string_agg(t::text, ' '), '') FROM email_confirmation t",
            )
            .fetch_one(pool)
            .await
            .unwrap(),
        ),
        (
            "history",
            sqlx::query_scalar("SELECT coalesce(string_agg(t::text, ' '), '') FROM history t")
                .fetch_one(pool)
                .await
                .unwrap(),
        ),
        (
            "outbox",
            sqlx::query_scalar("SELECT coalesce(string_agg(t::text, ' '), '') FROM outbox t")
                .fetch_one(pool)
                .await
                .unwrap(),
        ),
        (
            "notification",
            sqlx::query_scalar("SELECT coalesce(string_agg(t::text, ' '), '') FROM notification t")
                .fetch_one(pool)
                .await
                .unwrap(),
        ),
    ];
    texts
        .into_iter()
        .filter(|(_, text)| text.contains(token))
        .map(|(table, _)| table.to_owned())
        .collect()
}

#[sqlx::test]
async fn a_failed_send_also_removes_the_link_and_has_no_fallback(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    let mailbox = Mailbox::new().answering(Err(ChannelError::permanent("rejected")));
    call(
        &frame,
        &person,
        "person.set_email",
        json!({ "email": "anna@example.org" }),
    )
    .await;

    plan_and_deliver(&pool, &frame, &mailbox).await;

    let rows = rows(&pool).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].2, "failed");
    assert_eq!(rows[0].4.get("url"), None);
}

#[sqlx::test]
async fn a_changed_address_before_the_send_skips_the_mail_and_removes_the_link(pool: PgPool) {
    let (frame, person) = setup(&pool).await;
    let mailbox = Mailbox::new();
    call(
        &frame,
        &person,
        "person.set_email",
        json!({ "email": "alt@example.org" }),
    )
    .await;
    let mut registry = ConsumerRegistry::new();
    for event in planned_events() {
        registry.register(event, PlanConsumer::new(frame.clone()));
    }
    Outbox::new(pool.clone())
        .process_batch(&registry, 50)
        .await
        .unwrap();
    // Die Person ändert die Adresse, bevor der erste Versand läuft.
    sqlx::query("UPDATE person SET notify_email = 'neu@example.org' WHERE id = $1")
        .bind(person.id().uuid())
        .execute(&pool)
        .await
        .unwrap();

    plan_and_deliver(&pool, &frame, &mailbox).await;

    assert!(mailbox.sent().is_empty());
    let first = &rows(&pool).await[0];
    assert_eq!(first.2, "skipped");
    assert_eq!(first.3.as_deref(), Some("no_target"));
    assert_eq!(first.4.get("url"), None);
}
