//! Operationen `notification.recover`, `notification.claim` und `notification.settle` (#323)
//! über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::accounts::find_or_create_by_subject;
use chronos_core::{Environment, ErrorCode, Frame, PersonId, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

fn frame(pool: &PgPool) -> Frame {
    Frame::new(pool.clone(), Environment::Test)
}

async fn call(frame: &Frame, name: &str, params: Value) -> Result<Value, chronos_core::Error> {
    frame
        .execute(
            &frame.rule_principal(),
            name,
            params,
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .map(|outcome| outcome.result)
}

async fn person(pool: &PgPool, subject: &str) -> PersonId {
    let mut connection = pool.acquire().await.unwrap();
    find_or_create_by_subject(&mut connection, subject, None)
        .await
        .unwrap()
}

async fn subscribe(pool: &PgPool, person: PersonId, endpoint: &str) {
    sqlx::query(
        "INSERT INTO push_subscription (person, endpoint, p256dh, auth) VALUES ($1, $2, 'k', 'a')",
    )
    .bind(person.uuid())
    .bind(endpoint)
    .execute(pool)
    .await
    .unwrap();
}

async fn confirm_email(pool: &PgPool, person: PersonId) {
    sqlx::query(
        "UPDATE person SET notify_email = 'p@example.org', notify_email_confirmed_at = now() \
         WHERE id = $1",
    )
    .bind(person.uuid())
    .execute(pool)
    .await
    .unwrap();
}

/// Eine `pending`-Zeile auf `channel` für `recipient`.
async fn row(pool: &PgPool, recipient: PersonId, channel: &str) -> i64 {
    let event: i64 = sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ('delivery_test.happened', '{}', $1, $2) RETURNING id",
    )
    .bind(recipient.uuid())
    .bind(Uuid::new_v4())
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "INSERT INTO notification \
             (event_id, kind, recipient, channel, trigger_actor, correlation_id, params, status) \
         VALUES ($1, 'delivery_test.happened', $2, $3, $2, $4, '{\"title\":\"Probe\"}', 'pending') \
         RETURNING id",
    )
    .bind(event)
    .bind(recipient.uuid())
    .bind(channel)
    .bind(Uuid::new_v4())
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn status_of(pool: &PgPool, id: i64) -> (String, Option<String>) {
    sqlx::query_as("SELECT status, last_error FROM notification WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn claim(frame: &Frame, channels: &[&str]) -> Value {
    call(
        frame,
        "notification.claim",
        json!({ "channels": channels, "limit": 10 }),
    )
    .await
    .unwrap()
}

#[sqlx::test]
async fn claim_returns_the_text_inputs_and_the_current_targets(pool: PgPool) {
    let recipient = person(&pool, "recipient").await;
    subscribe(&pool, recipient, "https://push.example/a").await;
    subscribe(&pool, recipient, "https://push.example/b").await;
    confirm_email(&pool, recipient).await;
    sqlx::query("UPDATE person SET language = 'en', time_zone = 'Asia/Tokyo' WHERE id = $1")
        .bind(recipient.uuid())
        .execute(&pool)
        .await
        .unwrap();
    let push = row(&pool, recipient, "push").await;
    let email = row(&pool, recipient, "email").await;

    let claimed = claim(&frame(&pool), &["push", "email"]).await;

    let deliveries = claimed["deliveries"].as_array().unwrap();
    assert_eq!(deliveries.len(), 2);
    let of = |id: i64| deliveries.iter().find(|d| d["id"] == id).unwrap();
    assert_eq!(of(push)["kind"], "delivery_test.happened");
    assert_eq!(of(push)["attempts"], 1);
    assert_eq!(of(push)["language"], "en");
    assert_eq!(of(push)["time_zone"], "Asia/Tokyo");
    assert_eq!(of(push)["params"], json!({ "title": "Probe" }));
    let endpoints: Vec<_> = of(push)["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["kind"].as_str().unwrap(), t["endpoint"].as_str().unwrap()))
        .collect();
    assert_eq!(
        endpoints,
        [
            ("push", "https://push.example/a"),
            ("push", "https://push.example/b")
        ]
    );
    assert_eq!(
        of(email)["targets"],
        json!([{ "kind": "email", "address": "p@example.org" }])
    );
    assert_eq!(status_of(&pool, push).await.0, "sending");
}

#[sqlx::test]
async fn claim_only_takes_the_requested_channels_and_reports_missing_targets(pool: PgPool) {
    let recipient = person(&pool, "recipient").await;
    let push = row(&pool, recipient, "push").await;
    let email = row(&pool, recipient, "email").await;

    let claimed = claim(&frame(&pool), &["push"]).await;

    assert_eq!(claimed["deliveries"][0]["id"], push);
    assert_eq!(claimed["deliveries"][0]["language"], Value::Null);
    assert_eq!(claimed["deliveries"][0]["targets"], json!([]));
    assert_eq!(status_of(&pool, email).await.0, "pending");
}

#[sqlx::test]
async fn claim_refuses_unknown_channels_and_bad_limits(pool: PgPool) {
    let frame = frame(&pool);
    for params in [
        json!({ "channels": ["sms"], "limit": 1 }),
        json!({ "channels": ["push"], "limit": 0 }),
        json!({ "channels": ["push"], "limit": 101 }),
    ] {
        let error = call(&frame, "notification.claim", params)
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::ValidationError);
    }
}

#[sqlx::test]
async fn only_the_rule_actor_may_run_the_delivery_operations(pool: PgPool) {
    let frame = frame(&pool);
    let principal = frame.test_principal().await.unwrap();
    let calls = [
        ("notification.claim", json!({ "channels": [], "limit": 1 })),
        ("notification.recover", json!({ "stuck_after_secs": 1 })),
        ("notification.settle", json!({ "id": 1, "outcome": "sent" })),
    ];
    for (name, params) in calls {
        let error = frame
            .execute(&principal, name, params, Uuid::new_v4(), Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::NotFound, "{name}");
    }
}

async fn claimed_row(pool: &PgPool, frame: &Frame, recipient: PersonId, channel: &str) -> i64 {
    let id = row(pool, recipient, channel).await;
    claim(frame, &[channel]).await;
    id
}

#[sqlx::test]
async fn settle_sent_retry_and_failed_set_the_status(pool: PgPool) {
    let frame = frame(&pool);
    let recipient = person(&pool, "recipient").await;
    let sent = claimed_row(&pool, &frame, recipient, "email").await;
    let retry = claimed_row(&pool, &frame, recipient, "email").await;
    let failed = claimed_row(&pool, &frame, recipient, "email").await;

    call(
        &frame,
        "notification.settle",
        json!({ "id": sent, "outcome": "sent" }),
    )
    .await
    .unwrap();
    call(
        &frame,
        "notification.settle",
        json!({ "id": retry, "outcome": "retry", "in_secs": 3600, "error": "timeout" }),
    )
    .await
    .unwrap();
    let result = call(
        &frame,
        "notification.settle",
        json!({ "id": failed, "outcome": "failed", "error": "refused" }),
    )
    .await
    .unwrap();

    assert_eq!(status_of(&pool, sent).await, ("sent".to_owned(), None));
    assert_eq!(
        status_of(&pool, retry).await,
        ("pending".to_owned(), Some("timeout".to_owned()))
    );
    let waiting: bool = sqlx::query_scalar(
        "SELECT next_attempt_at > now() + interval '59 minutes' FROM notification WHERE id = $1",
    )
    .bind(retry)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(waiting);
    assert_eq!(
        status_of(&pool, failed).await,
        ("failed".to_owned(), Some("refused".to_owned()))
    );
    assert_eq!(result, json!({ "fallback_created": false }));
}

#[sqlx::test]
async fn a_failed_or_skipped_push_row_gets_exactly_one_email_fallback(pool: PgPool) {
    let frame = frame(&pool);
    let recipient = person(&pool, "recipient").await;
    confirm_email(&pool, recipient).await;
    let failed = claimed_row(&pool, &frame, recipient, "push").await;

    let first = call(
        &frame,
        "notification.settle",
        json!({ "id": failed, "outcome": "failed", "error": "gone" }),
    )
    .await
    .unwrap();

    assert_eq!(first, json!({ "fallback_created": true }));
    let email: (String, Option<i64>) =
        sqlx::query_as("SELECT status, fallback_of FROM notification WHERE channel = 'email'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(email, ("pending".to_owned(), Some(failed)));

    // Eine bereits beendete Zeile lässt sich nicht noch einmal beenden; es entsteht keine zweite
    // E-Mail-Zeile.
    let error = call(
        &frame,
        "notification.settle",
        json!({ "id": failed, "outcome": "skipped", "reason": "no_subscription" }),
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::ValidationError);
    let emails: i64 =
        sqlx::query_scalar("SELECT count(*) FROM notification WHERE channel = 'email'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(emails, 1);
}

#[sqlx::test]
async fn skipped_push_falls_back_but_a_failed_email_does_not(pool: PgPool) {
    let frame = frame(&pool);
    let recipient = person(&pool, "recipient").await;
    confirm_email(&pool, recipient).await;
    let push = claimed_row(&pool, &frame, recipient, "push").await;

    let skipped = call(
        &frame,
        "notification.settle",
        json!({ "id": push, "outcome": "skipped", "reason": "no_subscription" }),
    )
    .await
    .unwrap();
    let email = claim(&frame, &["email"]).await["deliveries"][0]["id"]
        .as_i64()
        .unwrap();
    let failed = call(
        &frame,
        "notification.settle",
        json!({ "id": email, "outcome": "failed", "error": "refused" }),
    )
    .await
    .unwrap();

    assert_eq!(skipped, json!({ "fallback_created": true }));
    assert_eq!(failed, json!({ "fallback_created": false }));
    assert_eq!(
        status_of(&pool, push).await,
        ("skipped".to_owned(), Some("no_subscription".to_owned()))
    );
}

#[sqlx::test]
async fn no_fallback_without_a_confirmed_address_or_when_an_email_row_exists(pool: PgPool) {
    let frame = frame(&pool);
    let nobody = person(&pool, "nobody").await;
    let push = claimed_row(&pool, &frame, nobody, "push").await;
    let result = call(
        &frame,
        "notification.settle",
        json!({ "id": push, "outcome": "failed", "error": "e" }),
    )
    .await
    .unwrap();
    assert_eq!(result, json!({ "fallback_created": false }));

    let both = person(&pool, "both").await;
    confirm_email(&pool, both).await;
    let push = claimed_row(&pool, &frame, both, "push").await;
    sqlx::query(
        "INSERT INTO notification (event_id, kind, recipient, channel, trigger_actor, \
                                   correlation_id, params, status) \
         SELECT event_id, kind, recipient, 'email', trigger_actor, correlation_id, params, 'pending' \
         FROM notification WHERE id = $1",
    )
    .bind(push)
    .execute(&pool)
    .await
    .unwrap();
    let result = call(
        &frame,
        "notification.settle",
        json!({ "id": push, "outcome": "failed", "error": "e" }),
    )
    .await
    .unwrap();

    assert_eq!(result, json!({ "fallback_created": false }));
    let emails: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM notification WHERE channel = 'email' AND recipient = $1",
    )
    .bind(both.uuid())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(emails, 1);
}

#[sqlx::test]
async fn settle_refuses_rows_that_are_not_sending_or_unknown(pool: PgPool) {
    let frame = frame(&pool);
    let recipient = person(&pool, "recipient").await;
    let pending = row(&pool, recipient, "email").await;

    let not_sending = call(
        &frame,
        "notification.settle",
        json!({ "id": pending, "outcome": "sent" }),
    )
    .await
    .unwrap_err();
    let unknown = call(
        &frame,
        "notification.settle",
        json!({ "id": -1, "outcome": "sent" }),
    )
    .await
    .unwrap_err();

    assert_eq!(not_sending.code, ErrorCode::ValidationError);
    assert_eq!(unknown.code, ErrorCode::NotFound);
    assert_eq!(status_of(&pool, pending).await.0, "pending");
}

#[sqlx::test]
async fn recover_fails_stuck_rows_and_falls_back_for_push(pool: PgPool) {
    let frame = frame(&pool);
    let recipient = person(&pool, "recipient").await;
    confirm_email(&pool, recipient).await;
    let stuck_push = claimed_row(&pool, &frame, recipient, "push").await;
    let stuck_email = claimed_row(&pool, &frame, recipient, "email").await;
    let fresh = claimed_row(&pool, &frame, recipient, "email").await;
    sqlx::query(
        "UPDATE notification SET claimed_at = now() - interval '2 hours' WHERE id = ANY($1)",
    )
    .bind([stuck_push, stuck_email])
    .execute(&pool)
    .await
    .unwrap();

    let result = call(
        &frame,
        "notification.recover",
        json!({ "stuck_after_secs": 600 }),
    )
    .await
    .unwrap();

    assert_eq!(result, json!({ "failed": 2, "fallbacks": 1 }));
    for id in [stuck_push, stuck_email] {
        assert_eq!(
            status_of(&pool, id).await,
            ("failed".to_owned(), Some("unknown_outcome".to_owned()))
        );
    }
    assert_eq!(status_of(&pool, fresh).await.0, "sending");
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

const KIND: &str = "delivery_test.happened";

#[sqlx::test]
async fn a_channel_switched_off_after_planning_is_skipped_without_being_taken_over(pool: PgPool) {
    let frame = frame(&pool);
    let off = person(&pool, "off").await;
    let other = person(&pool, "other").await;
    for who in [off, other] {
        subscribe(&pool, who, &format!("https://push.example/{}", who.uuid())).await;
    }
    let skipped = row(&pool, off, "push").await;
    let untouched = row(&pool, other, "push").await;
    disable(&pool, off, KIND, "push").await;

    let claimed = claim(&frame, &["push", "email"]).await;

    let ids: Vec<i64> = claimed["deliveries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, [untouched]);
    assert_eq!(
        status_of(&pool, skipped).await,
        ("skipped".to_owned(), Some("channel_disabled".to_owned()))
    );
    let attempts: i32 = sqlx::query_scalar("SELECT attempts FROM notification WHERE id = $1")
        .bind(skipped)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(attempts, 0);
    assert_eq!(status_of(&pool, untouched).await.0, "sending");
}

#[sqlx::test]
async fn only_the_switched_off_channel_and_event_kind_is_skipped(pool: PgPool) {
    let frame = frame(&pool);
    let who = person(&pool, "who").await;
    confirm_email(&pool, who).await;
    let email = row(&pool, who, "email").await;
    disable(&pool, who, KIND, "push").await;
    disable(&pool, who, "other.event", "email").await;

    let claimed = claim(&frame, &["email"]).await;

    assert_eq!(claimed["deliveries"].as_array().unwrap().len(), 1);
    assert_eq!(status_of(&pool, email).await.0, "sending");
}

#[sqlx::test]
async fn a_retry_row_switched_off_meanwhile_is_skipped_when_due(pool: PgPool) {
    let frame = frame(&pool);
    let who = person(&pool, "who").await;
    subscribe(&pool, who, "https://push.example/who").await;
    let id = claimed_row(&pool, &frame, who, "push").await;
    call(
        &frame,
        "notification.settle",
        json!({ "id": id, "outcome": "retry", "in_secs": 0, "error": "busy" }),
    )
    .await
    .unwrap();
    disable(&pool, who, KIND, "push").await;

    let claimed = claim(&frame, &["push"]).await;

    assert!(claimed["deliveries"].as_array().unwrap().is_empty());
    assert_eq!(
        status_of(&pool, id).await,
        ("skipped".to_owned(), Some("channel_disabled".to_owned()))
    );
}

#[sqlx::test]
async fn no_email_fallback_when_email_is_switched_off_for_the_event(pool: PgPool) {
    let frame = frame(&pool);
    let who = person(&pool, "who").await;
    confirm_email(&pool, who).await;
    disable(&pool, who, KIND, "email").await;
    let push = claimed_row(&pool, &frame, who, "push").await;

    let settled = call(
        &frame,
        "notification.settle",
        json!({ "id": push, "outcome": "failed", "error": "gone" }),
    )
    .await
    .unwrap();

    assert_eq!(settled, json!({ "fallback_created": false }));
    let emails: i64 =
        sqlx::query_scalar("SELECT count(*) FROM notification WHERE channel = 'email'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(emails, 0);
}

#[sqlx::test]
async fn a_push_switched_off_does_not_block_the_fallback_of_another_event_kind(pool: PgPool) {
    let frame = frame(&pool);
    let who = person(&pool, "who").await;
    confirm_email(&pool, who).await;
    disable(&pool, who, "other.event", "email").await;
    let push = claimed_row(&pool, &frame, who, "push").await;

    let settled = call(
        &frame,
        "notification.settle",
        json!({ "id": push, "outcome": "failed", "error": "gone" }),
    )
    .await
    .unwrap();

    assert_eq!(settled, json!({ "fallback_created": true }));
}

#[sqlx::test]
async fn a_row_ending_with_channel_disabled_triggers_no_fallback(pool: PgPool) {
    let frame = frame(&pool);
    let who = person(&pool, "who").await;
    confirm_email(&pool, who).await;
    let skipped = claimed_row(&pool, &frame, who, "push").await;
    let failed = claimed_row(&pool, &frame, who, "push").await;

    let settled = call(
        &frame,
        "notification.settle",
        json!({ "id": skipped, "outcome": "skipped", "reason": "channel_disabled" }),
    )
    .await
    .unwrap();
    assert_eq!(settled, json!({ "fallback_created": false }));
    // Gegenprobe: ein anderer Grund löst den Rückfall aus.
    let other = call(
        &frame,
        "notification.settle",
        json!({ "id": failed, "outcome": "skipped", "reason": "no_subscription" }),
    )
    .await
    .unwrap();
    assert_eq!(other, json!({ "fallback_created": true }));
}

#[sqlx::test]
async fn a_confirmation_row_switched_off_meanwhile_loses_its_link_when_skipped(pool: PgPool) {
    let frame = frame(&pool);
    let who = person(&pool, "who").await;
    confirm_email(&pool, who).await;
    let id = row(&pool, who, "email").await;
    let kind = "person.email_confirmation_requested";
    sqlx::query(
        "UPDATE notification SET kind = $2, params = '{\"url\":\"/x#token=geheim\"}' WHERE id = $1",
    )
    .bind(id)
    .bind(kind)
    .execute(&pool)
    .await
    .unwrap();
    disable(&pool, who, kind, "email").await;

    claim(&frame, &["email"]).await;

    let params: Value = sqlx::query_scalar("SELECT params FROM notification WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        status_of(&pool, id).await,
        ("skipped".to_owned(), Some("channel_disabled".to_owned()))
    );
    assert_eq!(params, json!({}));
}
