//! Zustelllauf (#323): Wiederholung, Rückfall auf E-Mail, Sprachen, Neustart und Protokoll
//! gegen echtes PostgreSQL. Die Kanäle sind Testkanäle; echte folgen mit #325 und #326.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chronos_channels::testing::{ACCEPT, mock_server};
use chronos_channels::{Channel, ChannelError, Charge, EmailChannel, Message, Outcome, Target};
use chronos_core::costs::NoopCostSink;
use chronos_core::{ConsumerRegistry, Environment, Error, Frame, Outbox, OutboxEvent, PersonId};
use chronos_domain::notifications::{Planned, Planner};
use chronos_domain::register_planner;
use chronos_i18n::Catalog;
use chronos_worker::{
    ChannelRegistry, DeliveryConfig, PlanConsumer, Renderer, deliver_due, run_delivery,
};
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

const KIND: &str = "delivery_run.happened";
const PLANNED_KIND: &str = "delivery_run.planned";

const CATALOG: &[(&str, &str)] = &[
    (
        "de",
        "notification-delivery-run-happened-title = Hallo { $name }\n\
         notification-delivery-run-happened-body = Beginn { $starts_at }\n\
         notification-delivery-run-planned-title = Geplant\n\
         notification-delivery-run-planned-body = Text\n",
    ),
    (
        "en",
        "notification-delivery-run-happened-title = Hello { $name }\n\
         notification-delivery-run-happened-body = Starts { $starts_at }\n",
    ),
];

/// Die einzige Empfängerin ist die Person, die das Ereignis ausgelöst hat.
struct ActorPlanner;

impl Planner for ActorPlanner {
    const EVENT: &'static str = PLANNED_KIND;

    async fn plan(_: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        Ok(vec![Planned {
            recipient: PersonId::new(event.actor),
            params: json!({}),
        }])
    }
}
register_planner!(ActorPlanner);

/// Testkanal: antwortet der Reihe nach mit den vorbereiteten Ergebnissen, danach mit `Delivered`,
/// und hält jede gesendete Nachricht fest. Mit `block` hängt er, bis die Task abgebrochen wird.
#[derive(Clone)]
struct Probe {
    name: &'static str,
    script: Arc<Mutex<VecDeque<Result<Outcome, ChannelError>>>>,
    sent: Arc<Mutex<Vec<(Message, Target)>>>,
    calls: Arc<AtomicUsize>,
    started: Arc<Notify>,
    block: bool,
}

impl Probe {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            script: Arc::default(),
            sent: Arc::default(),
            calls: Arc::default(),
            started: Arc::default(),
            block: false,
        }
    }

    fn answering(self, answers: impl IntoIterator<Item = Result<Outcome, ChannelError>>) -> Self {
        self.script.lock().unwrap().extend(answers);
        self
    }

    fn always(self, answer: Result<Outcome, ChannelError>) -> Self {
        self.answering(std::iter::repeat_n(answer, 50))
    }

    fn blocking(mut self) -> Self {
        self.block = true;
        self
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    fn messages(&self) -> Vec<Message> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .map(|(message, _)| message.clone())
            .collect()
    }
}

impl Channel for Probe {
    fn name(&self) -> &'static str {
        self.name
    }

    async fn send(
        &self,
        message: &Message,
        target: &Target,
        _: &Charge,
    ) -> Result<Outcome, ChannelError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.sent
            .lock()
            .unwrap()
            .push((message.clone(), target.clone()));
        if self.block {
            self.started.notify_one();
            std::future::pending::<()>().await;
        }
        self.script
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(Ok(Outcome::Delivered))
    }
}

fn registry(channels: &[&Probe]) -> ChannelRegistry {
    let mut registry = ChannelRegistry::new();
    for channel in channels {
        registry.register((*channel).clone());
    }
    registry
}

fn renderer() -> Renderer {
    Renderer::new(Catalog::from_sources(CATALOG).unwrap())
}

fn frame(pool: &PgPool) -> Frame {
    Frame::new(pool.clone(), Environment::Production)
}

fn instant_config() -> DeliveryConfig {
    DeliveryConfig {
        poll_interval: Duration::from_millis(20),
        retry_delays: vec![Duration::ZERO],
        ..DeliveryConfig::default()
    }
}

async fn person(pool: &PgPool, language: Option<&str>, email: bool, push: bool) -> PersonId {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO person (kind, language, notify_email, notify_email_confirmed_at) \
         VALUES ('person', $1, CASE WHEN $2 THEN 'p@example.org' END, CASE WHEN $2 THEN now() END) \
         RETURNING id",
    )
    .bind(language)
    .bind(email)
    .fetch_one(pool)
    .await
    .unwrap();
    if push {
        sqlx::query(
            "INSERT INTO push_subscription (person, endpoint, p256dh, auth) \
             VALUES ($1, $2, 'k', 'a')",
        )
        .bind(id)
        .bind(format!("https://push.example/{id}"))
        .execute(pool)
        .await
        .unwrap();
    }
    PersonId::new(id)
}

/// Ein Ereignis und eine `pending`-Zeile für `recipient` auf `channel`.
async fn pending(pool: &PgPool, recipient: PersonId, channel: &str, kind: &str) -> i64 {
    let event: i64 = sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ($1, '{}', $2, $3) RETURNING id",
    )
    .bind(kind)
    .bind(recipient.uuid())
    .bind(Uuid::new_v4())
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "INSERT INTO notification \
             (event_id, kind, recipient, channel, trigger_actor, correlation_id, params, status) \
         VALUES ($1, $2, $3, $4, $3, $5, $6, 'pending') RETURNING id",
    )
    .bind(event)
    .bind(kind)
    .bind(recipient.uuid())
    .bind(channel)
    .bind(Uuid::new_v4())
    .bind(json!({ "name": "Ada", "starts_at": "2026-07-01T16:30:00Z" }))
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn state(pool: &PgPool, id: i64) -> (String, i32, Option<String>) {
    sqlx::query_as("SELECT status, attempts, last_error FROM notification WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Nimmt Takt für Takt alles Fällige, bis nichts mehr übernommen wird.
async fn drain(pool: &PgPool, channels: &ChannelRegistry, config: &DeliveryConfig) {
    let frame = frame(pool);
    let renderer = renderer();
    while deliver_due(&frame, channels, &renderer, config).await > 0 {}
}

fn transient() -> Result<Outcome, ChannelError> {
    Err(ChannelError::retryable("timeout"))
}

#[sqlx::test]
async fn retries_wait_one_five_thirty_and_one_hundred_twenty_minutes_then_fail(pool: PgPool) {
    let push = Probe::new("push").always(transient());
    let channels = registry(&[&push]);
    let recipient = person(&pool, None, false, true).await;
    let id = pending(&pool, recipient, "push", KIND).await;
    let (frame, renderer, config) = (frame(&pool), renderer(), DeliveryConfig::default());

    let mut waits = Vec::new();
    for attempt in 1..=5 {
        assert_eq!(deliver_due(&frame, &channels, &renderer, &config).await, 1);
        let (status, attempts, _) = state(&pool, id).await;
        assert_eq!(attempts, attempt);
        if status == "pending" {
            let minutes: f64 = sqlx::query_scalar(
                "SELECT (extract(epoch FROM next_attempt_at - now()) / 60)::float8 \
                 FROM notification WHERE id = $1",
            )
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
            waits.push(minutes.round());
            sqlx::query("UPDATE notification SET next_attempt_at = now() WHERE id = $1")
                .bind(id)
                .execute(&pool)
                .await
                .unwrap();
        }
    }

    assert_eq!(waits, [1.0, 5.0, 30.0, 120.0]);
    assert_eq!(
        state(&pool, id).await,
        (
            "failed".to_owned(),
            5,
            Some("max_attempts: timeout".to_owned())
        )
    );
    assert_eq!(push.calls(), 5);
    assert_eq!(deliver_due(&frame, &channels, &renderer, &config).await, 0);
}

#[sqlx::test]
async fn the_maximum_comes_from_the_configuration(pool: PgPool) {
    let push = Probe::new("push").always(transient());
    let recipient = person(&pool, None, false, true).await;
    let id = pending(&pool, recipient, "push", KIND).await;
    let config = DeliveryConfig {
        max_attempts: 2,
        ..instant_config()
    };

    drain(&pool, &registry(&[&push]), &config).await;

    assert_eq!(push.calls(), 2);
    assert_eq!(state(&pool, id).await.0, "failed");
}

#[sqlx::test]
async fn a_permanent_push_failure_falls_back_to_exactly_one_email(pool: PgPool) {
    let push = Probe::new("push").always(Err(ChannelError::permanent("rejected")));
    let email = Probe::new("email");
    let recipient = person(&pool, None, true, true).await;
    let id = pending(&pool, recipient, "push", KIND).await;

    drain(&pool, &registry(&[&push, &email]), &instant_config()).await;
    drain(&pool, &registry(&[&push, &email]), &instant_config()).await;

    assert_eq!(
        state(&pool, id).await,
        ("failed".to_owned(), 1, Some("rejected".to_owned()))
    );
    let rows: Vec<(String, String, Option<i64>)> =
        sqlx::query_as("SELECT channel, status, fallback_of FROM notification ORDER BY channel")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        rows,
        [
            ("email".to_owned(), "sent".to_owned(), Some(id)),
            ("push".to_owned(), "failed".to_owned(), None)
        ]
    );
    assert_eq!(email.calls(), 1);
    assert!(matches!(
        email.sent.lock().unwrap()[0].1,
        Target::Address(_)
    ));
}

#[sqlx::test]
async fn push_without_subscription_is_skipped_and_falls_back_unless_an_email_row_exists(
    pool: PgPool,
) {
    let push = Probe::new("push");
    let email = Probe::new("email");
    let alone = person(&pool, None, true, false).await;
    let alone_row = pending(&pool, alone, "push", KIND).await;
    let both = person(&pool, None, true, false).await;
    let both_push = pending(&pool, both, "push", KIND).await;
    sqlx::query(
        "INSERT INTO notification (event_id, kind, recipient, channel, trigger_actor, \
                                   correlation_id, params, status) \
         SELECT event_id, kind, recipient, 'email', trigger_actor, correlation_id, params, 'pending' \
         FROM notification WHERE id = $1",
    )
    .bind(both_push)
    .execute(&pool)
    .await
    .unwrap();

    drain(&pool, &registry(&[&push, &email]), &instant_config()).await;

    assert_eq!(push.calls(), 0);
    assert_eq!(
        state(&pool, alone_row).await,
        ("skipped".to_owned(), 1, Some("no_target".to_owned()))
    );
    let emails: i64 =
        sqlx::query_scalar("SELECT count(*) FROM notification WHERE channel = 'email'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        emails, 2,
        "one fallback for `alone`, the existing row for `both`"
    );
    let fallbacks: i64 =
        sqlx::query_scalar("SELECT count(*) FROM notification WHERE fallback_of IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(fallbacks, 1);
    assert_eq!(email.calls(), 2);
}

#[sqlx::test]
async fn an_expired_subscription_is_removed_and_the_row_fails_with_a_fallback(pool: PgPool) {
    let push = Probe::new("push").always(Ok(Outcome::TargetGone));
    let email = Probe::new("email");
    let recipient = person(&pool, None, true, true).await;
    let id = pending(&pool, recipient, "push", KIND).await;

    drain(&pool, &registry(&[&push, &email]), &instant_config()).await;

    assert_eq!(
        state(&pool, id).await,
        ("failed".to_owned(), 1, Some("target_gone".to_owned()))
    );
    let subscriptions: i64 = sqlx::query_scalar("SELECT count(*) FROM push_subscription")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(subscriptions, 0);
    assert_eq!(email.calls(), 1);
}

#[sqlx::test]
async fn texts_follow_the_language_of_the_recipient_with_german_as_fallback(pool: PgPool) {
    let email = Probe::new("email");
    for language in [Some("en"), Some("de"), None, Some("fr")] {
        let recipient = person(&pool, language, true, false).await;
        pending(&pool, recipient, "email", KIND).await;
    }

    drain(&pool, &registry(&[&email]), &instant_config()).await;

    let subjects: Vec<String> = email.messages().into_iter().map(|m| m.subject).collect();
    assert_eq!(
        subjects,
        ["Hello Ada", "Hallo Ada", "Hallo Ada", "Hallo Ada"]
    );
    assert_eq!(email.messages()[0].text, "Starts 2026-07-01 18:30");
}

#[sqlx::test]
async fn a_send_that_outlasts_half_the_deadline_ends_unclear_and_is_not_repeated(pool: PgPool) {
    let push = Probe::new("push").blocking();
    let recipient = person(&pool, None, false, true).await;
    let id = pending(&pool, recipient, "push", KIND).await;
    let config = DeliveryConfig {
        stuck_after: Duration::from_millis(200),
        ..instant_config()
    };

    drain(&pool, &registry(&[&push]), &config).await;

    assert_eq!(
        state(&pool, id).await,
        ("failed".to_owned(), 1, Some("send_timeout".to_owned()))
    );
    assert_eq!(push.calls(), 1);
}

#[sqlx::test]
async fn a_kind_without_a_catalog_entry_fails_with_no_template(pool: PgPool) {
    let email = Probe::new("email");
    let recipient = person(&pool, None, true, false).await;
    let id = pending(&pool, recipient, "email", "delivery_run.unknown").await;

    drain(&pool, &registry(&[&email]), &instant_config()).await;

    assert_eq!(
        state(&pool, id).await,
        ("failed".to_owned(), 1, Some("no_template".to_owned()))
    );
    assert_eq!(email.calls(), 0);
}

#[sqlx::test]
async fn rows_of_a_channel_that_is_not_configured_stay_pending(pool: PgPool) {
    let email = Probe::new("email");
    let recipient = person(&pool, None, true, true).await;
    let push = pending(&pool, recipient, "push", KIND).await;
    let mail = pending(&pool, recipient, "email", KIND).await;

    drain(&pool, &registry(&[&email]), &instant_config()).await;

    assert_eq!(state(&pool, push).await, ("pending".to_owned(), 0, None));
    assert_eq!(state(&pool, mail).await.0, "sent");
}

#[sqlx::test]
async fn after_a_restart_nothing_is_lost_and_nothing_is_delivered_twice(pool: PgPool) {
    let blocked = Probe::new("push").blocking();
    let recipients = [
        person(&pool, None, true, true).await,
        person(&pool, None, true, true).await,
        person(&pool, None, true, true).await,
    ];
    let mut rows = Vec::new();
    for recipient in recipients {
        rows.push(pending(&pool, recipient, "push", KIND).await);
    }
    let config = DeliveryConfig {
        stuck_after: Duration::from_secs(3600),
        ..instant_config()
    };
    let channels = registry(&[&blocked]);
    let shutdown = CancellationToken::new();
    let first_run = tokio::spawn({
        let (frame, config) = (frame(&pool), config.clone());
        async move { run_delivery(&frame, &channels, &renderer(), &config, shutdown).await }
    });
    blocked.started.notified().await;

    first_run.abort();
    let _ = first_run.await;

    let sending: i64 =
        sqlx::query_scalar("SELECT count(*) FROM notification WHERE status = 'sending'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(sending, 1, "the interrupted send stays unclear");
    sqlx::query(
        "UPDATE notification SET claimed_at = now() - interval '2 hours' WHERE status = 'sending'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let push = Probe::new("push");
    let email = Probe::new("email");
    drain(&pool, &registry(&[&push, &email]), &config).await;
    drain(&pool, &registry(&[&push, &email]), &config).await;

    let interrupted = rows[0];
    assert_eq!(blocked.calls(), 1);
    assert_eq!(
        state(&pool, interrupted).await,
        ("failed".to_owned(), 1, Some("unknown_outcome".to_owned()))
    );
    for row in &rows[1..] {
        assert_eq!(state(&pool, *row).await, ("sent".to_owned(), 1, None));
    }
    assert_eq!(
        push.calls(),
        2,
        "the interrupted row is not repeated on push"
    );
    assert_eq!(
        email.calls(),
        1,
        "the interrupted row falls back to email once"
    );
    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM notification WHERE status IN ('pending', 'sending')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(open, 0);
}

#[sqlx::test]
async fn a_sent_row_leads_to_event_actor_time_and_correlation_id_by_sql(pool: PgPool) {
    let push = Probe::new("push");
    let actor = person(&pool, None, false, true).await;
    let correlation_id = Uuid::new_v4();
    let event: i64 = sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ($1, '{}', $2, $3) RETURNING id",
    )
    .bind(PLANNED_KIND)
    .bind(actor.uuid())
    .bind(correlation_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let frame = frame(&pool);
    let mut consumers = ConsumerRegistry::new();
    consumers.register(PLANNED_KIND, PlanConsumer::new(frame.clone()));
    Outbox::new(pool.clone())
        .process_batch(&consumers, 10)
        .await
        .unwrap();

    drain(&pool, &registry(&[&push]), &instant_config()).await;

    let row: (String, Uuid, bool, Uuid, String, bool) = sqlx::query_as(
        "SELECT o.event, o.actor, o.created_at <= n.sent_at, h.correlation_id, h.action, \
                h.occurred_at <= n.sent_at \
         FROM notification n \
         JOIN outbox o ON o.id = n.event_id \
         JOIN history h ON h.correlation_id = n.correlation_id \
         WHERE n.status = 'sent' AND n.event_id = $1",
    )
    .bind(event)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        row,
        (
            PLANNED_KIND.to_owned(),
            actor.uuid(),
            true,
            correlation_id,
            "notification.plan".to_owned(),
            true
        )
    );
}

async fn disable(pool: &PgPool, person: PersonId, event: &str, channel: &str) {
    sqlx::query(
        "INSERT INTO notification_preference (person, event, channel, enabled) \
         VALUES ($1, $2, $3, false)",
    )
    .bind(person.uuid())
    .bind(event)
    .bind(channel)
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test]
async fn a_channel_switched_off_after_planning_gets_nothing_and_others_are_untouched(pool: PgPool) {
    let push = Probe::new("push");
    let email = Probe::new("email");
    let off = person(&pool, None, true, true).await;
    let other = person(&pool, None, true, true).await;
    let off_push = pending(&pool, off, "push", KIND).await;
    let off_email = pending(&pool, off, "email", KIND).await;
    let other_push = pending(&pool, other, "push", KIND).await;
    disable(&pool, off, KIND, "push").await;

    drain(&pool, &registry(&[&push, &email]), &instant_config()).await;

    assert_eq!(
        state(&pool, off_push).await,
        ("skipped".to_owned(), 0, Some("channel_disabled".to_owned()))
    );
    assert_eq!(state(&pool, off_email).await.0, "sent");
    assert_eq!(state(&pool, other_push).await.0, "sent");
    assert_eq!(push.calls(), 1);
    assert_eq!(email.calls(), 1);
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM notification")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 3, "kein Rückfall nach channel_disabled");
}

#[sqlx::test]
async fn end_to_end_nothing_is_sent_on_switched_off_channels_and_no_fallback_follows(pool: PgPool) {
    let push = Probe::new("push");
    let email = Probe::new("email");
    let actor = person(&pool, None, true, true).await;
    disable(&pool, actor, PLANNED_KIND, "push").await;
    disable(&pool, actor, PLANNED_KIND, "email").await;
    sqlx::query(
        "INSERT INTO outbox (event, payload, actor, correlation_id) VALUES ($1, '{}', $2, $3)",
    )
    .bind(PLANNED_KIND)
    .bind(actor.uuid())
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await
    .unwrap();
    let frame = frame(&pool);
    let mut consumers = ConsumerRegistry::new();
    consumers.register(PLANNED_KIND, PlanConsumer::new(frame.clone()));
    Outbox::new(pool.clone())
        .process_batch(&consumers, 10)
        .await
        .unwrap();

    drain(&pool, &registry(&[&push, &email]), &instant_config()).await;

    let rows: Vec<(String, String, Option<String>)> =
        sqlx::query_as("SELECT channel, status, last_error FROM notification ORDER BY channel")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        rows,
        [
            (
                "email".to_owned(),
                "skipped".to_owned(),
                Some("channel_disabled".to_owned())
            ),
            (
                "push".to_owned(),
                "skipped".to_owned(),
                Some("channel_disabled".to_owned())
            )
        ]
    );
    assert_eq!(push.calls() + email.calls(), 0);
}

#[sqlx::test]
async fn a_push_that_fails_for_good_gets_no_email_when_email_is_switched_off(pool: PgPool) {
    let push = Probe::new("push").always(Err(ChannelError::permanent("rejected")));
    let email = Probe::new("email");
    let who = person(&pool, None, true, true).await;
    pending(&pool, who, "push", KIND).await;
    disable(&pool, who, KIND, "email").await;

    drain(&pool, &registry(&[&push, &email]), &instant_config()).await;

    let channels: Vec<String> = sqlx::query_scalar("SELECT channel FROM notification")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(channels, ["push"]);
    assert_eq!(email.calls(), 0);
}

/// Ein echter E-Mail-Kanal gegen einen lokalen SMTP-Server statt eines Testkanals (#478).
fn smtp_registry(port: u16) -> ChannelRegistry {
    let channel =
        EmailChannel::plaintext_for_tests(port, "Chronos <chronos@example.org>", NoopCostSink)
            .unwrap();
    let mut registry = ChannelRegistry::new();
    registry.register(channel);
    registry
}

#[sqlx::test]
async fn a_pending_email_row_is_sent_through_the_smtp_relay(pool: PgPool) {
    let (port, relay) = mock_server(ACCEPT).await;
    let recipient = person(&pool, Some("de"), true, false).await;
    let id = pending(&pool, recipient, "email", KIND).await;

    drain(&pool, &smtp_registry(port), &instant_config()).await;

    assert_eq!(state(&pool, id).await, ("sent".to_owned(), 1, None));
    let received = relay.await.unwrap();
    assert!(received.contains("RCPT TO:<p@example.org>"), "{received}");
    assert!(received.contains("Hallo Ada"), "{received}");
}

#[sqlx::test]
async fn an_email_row_stays_pending_without_an_email_channel(pool: PgPool) {
    let recipient = person(&pool, Some("de"), true, false).await;
    let id = pending(&pool, recipient, "email", KIND).await;

    drain(&pool, &ChannelRegistry::new(), &instant_config()).await;

    assert_eq!(state(&pool, id).await, ("pending".to_owned(), 0, None));
}
