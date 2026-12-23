//! Tabelle `notification` und Modul `notifications` (#315) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::PersonId;
use chronos_core::accounts::find_or_create_by_subject;
use chronos_core::time::Timestamp;
use chronos_domain::notifications::{
    Channel, EventId, LAST_ERROR_MAX_CHARS, NotificationError, NotificationId, PlannedNotification,
    Status, StuckNotification, UNKNOWN_OUTCOME, claim_due, fail_stuck, insert_email_fallback,
    insert_planned, mark_failed, mark_retry, mark_sent, mark_skipped,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

const ALL: [Channel; 2] = [Channel::Push, Channel::Email];

async fn person(pool: &PgPool, subject: &str) -> PersonId {
    let mut connection = pool.acquire().await.unwrap();
    find_or_create_by_subject(&mut connection, subject, None)
        .await
        .unwrap()
}

async fn event(pool: &PgPool, actor: PersonId) -> EventId {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ('appointment.created', '{}', $1, $2) RETURNING id",
    )
    .bind(actor.uuid())
    .bind(Uuid::new_v4())
    .fetch_one(pool)
    .await
    .unwrap();
    EventId::new(id)
}

fn planned(
    event_id: EventId,
    recipient: PersonId,
    trigger_actor: PersonId,
    channel: Channel,
) -> PlannedNotification {
    PlannedNotification {
        event_id,
        kind: "appointment.created".to_owned(),
        recipient,
        channel,
        trigger_actor,
        correlation_id: Uuid::new_v4(),
        params: json!({ "title": "Probe" }),
        fallback_of: None,
    }
}

async fn count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM notification")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn inserting_the_same_event_recipient_and_channel_twice_yields_one_row(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let recipient = person(&pool, "recipient").await;
    let event_id = event(&pool, actor).await;
    let first = planned(event_id, recipient, actor, Channel::Push);
    let mut again = planned(event_id, recipient, actor, Channel::Push);
    again.params = json!({ "title": "Andere Parameter" });
    let mut connection = pool.acquire().await.unwrap();

    assert!(insert_planned(&mut connection, &first).await.unwrap());
    assert!(!insert_planned(&mut connection, &again).await.unwrap());

    assert_eq!(count(&pool).await, 1);
    let params: serde_json::Value = sqlx::query_scalar("SELECT params FROM notification")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        params,
        json!({ "title": "Probe" }),
        "bestehende Zeile bleibt unverändert"
    );
}

#[sqlx::test]
async fn another_channel_or_recipient_is_a_separate_row(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let recipient = person(&pool, "recipient").await;
    let other = person(&pool, "other").await;
    let event_id = event(&pool, actor).await;
    let mut connection = pool.acquire().await.unwrap();

    for (who, channel) in [
        (recipient, Channel::Push),
        (recipient, Channel::Email),
        (other, Channel::Push),
    ] {
        assert!(
            insert_planned(&mut connection, &planned(event_id, who, actor, channel))
                .await
                .unwrap()
        );
    }

    assert_eq!(count(&pool).await, 3);
}

#[sqlx::test]
async fn a_new_row_is_pending_without_attempts_and_keeps_the_log_fields(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let recipient = person(&pool, "recipient").await;
    let event_id = event(&pool, actor).await;
    let planned = planned(event_id, recipient, actor, Channel::Email);
    let mut connection = pool.acquire().await.unwrap();
    insert_planned(&mut connection, &planned).await.unwrap();

    let row: (String, i32, Uuid, Uuid, Uuid, String, Option<i64>) = sqlx::query_as(
        "SELECT status, attempts, trigger_actor, recipient, correlation_id, channel, fallback_of \
         FROM notification",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(
        row,
        (
            "pending".to_owned(),
            0,
            actor.uuid(),
            recipient.uuid(),
            planned.correlation_id,
            "email".to_owned(),
            None
        )
    );
}

#[sqlx::test]
async fn the_database_rejects_unknown_channel_status_and_empty_kind(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let event_id = event(&pool, actor).await;
    let insert = |channel: &'static str, status: &'static str, kind: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query(
                "INSERT INTO notification \
                     (event_id, kind, recipient, channel, trigger_actor, correlation_id, params, \
                      status) \
                 VALUES ($1, $2, $3, $4, $3, $5, '{}', $6)",
            )
            .bind(event_id.get())
            .bind(kind)
            .bind(actor.uuid())
            .bind(channel)
            .bind(Uuid::new_v4())
            .bind(status)
            .execute(&pool)
            .await
        }
    };

    assert!(insert("sms", "pending", "x").await.is_err());
    assert!(insert("push", "done", "x").await.is_err());
    assert!(insert("push", "pending", "").await.is_err());
    assert!(insert("push", "pending", "x").await.is_ok());
}

#[sqlx::test]
async fn a_fallback_refers_to_an_existing_row(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let recipient = person(&pool, "recipient").await;
    let event_id = event(&pool, actor).await;
    let mut connection = pool.acquire().await.unwrap();
    let mut fallback = planned(event_id, recipient, actor, Channel::Email);
    fallback.fallback_of = Some(NotificationId::new(9999));

    assert!(insert_planned(&mut connection, &fallback).await.is_err());
}

/// Legt eine Zeile an und bringt sie direkt in den gewünschten Status.
async fn row_in(pool: &PgPool, status: Status) -> NotificationId {
    let actor = person(pool, &format!("actor-{}", Uuid::new_v4())).await;
    let event_id = event(pool, actor).await;
    let mut connection = pool.acquire().await.unwrap();
    insert_planned(
        &mut connection,
        &planned(event_id, actor, actor, Channel::Push),
    )
    .await
    .unwrap();
    let id: i64 = sqlx::query_scalar(
        "UPDATE notification SET status = $1, \
                sent_at = CASE WHEN $1 = 'sent' THEN now() END \
         WHERE event_id = $2 RETURNING id",
    )
    .bind(status.as_db())
    .bind(event_id.get())
    .fetch_one(pool)
    .await
    .unwrap();
    NotificationId::new(id)
}

async fn status_of(pool: &PgPool, id: NotificationId) -> String {
    sqlx::query_scalar("SELECT status FROM notification WHERE id = $1")
        .bind(id.get())
        .fetch_one(pool)
        .await
        .unwrap()
}

fn later() -> Timestamp {
    "2099-01-01T00:00:00Z".parse().unwrap()
}

#[derive(Clone, Copy, Debug)]
enum Transition {
    Sent,
    Retry,
    Failed,
    Skipped,
}

impl Transition {
    const ALL: [Self; 4] = [Self::Sent, Self::Retry, Self::Failed, Self::Skipped];

    fn target(self) -> Status {
        match self {
            Self::Sent => Status::Sent,
            Self::Retry => Status::Pending,
            Self::Failed => Status::Failed,
            Self::Skipped => Status::Skipped,
        }
    }

    async fn apply(self, pool: &PgPool, id: NotificationId) -> Result<(), NotificationError> {
        let mut connection = pool.acquire().await.unwrap();
        match self {
            Self::Sent => mark_sent(&mut connection, id).await,
            Self::Retry => mark_retry(&mut connection, id, later(), "Fehler").await,
            Self::Failed => mark_failed(&mut connection, id, "Fehler").await,
            Self::Skipped => mark_skipped(&mut connection, id, "Grund").await,
        }
    }
}

#[sqlx::test]
async fn only_the_documented_transitions_are_allowed(pool: PgPool) {
    let all = [
        Status::Pending,
        Status::Sending,
        Status::Sent,
        Status::Failed,
        Status::Skipped,
    ];
    for from in all {
        for transition in Transition::ALL {
            let allowed = matches!(
                (from, transition),
                (
                    Status::Sending,
                    Transition::Sent | Transition::Retry | Transition::Failed
                ) | (Status::Pending | Status::Sending, Transition::Skipped)
            );
            let id = row_in(&pool, from).await;

            let result = transition.apply(&pool, id).await;

            if allowed {
                result.unwrap_or_else(|e| panic!("{from:?} -> {transition:?}: {e}"));
                assert_eq!(status_of(&pool, id).await, transition.target().as_db());
            } else {
                assert!(
                    matches!(
                        result,
                        Err(NotificationError::InvalidTransition { from: f, to, .. })
                            if f == from && to == transition.target()
                    ),
                    "{from:?} -> {transition:?} muss abgelehnt werden: {result:?}"
                );
                assert_eq!(status_of(&pool, id).await, from.as_db(), "unverändert");
            }
        }
    }
}

#[sqlx::test]
async fn a_transition_of_an_unknown_row_is_not_found(pool: PgPool) {
    let mut connection = pool.acquire().await.unwrap();

    let result = mark_sent(&mut connection, NotificationId::new(4242)).await;

    assert!(matches!(result, Err(NotificationError::NotFound(_))));
}

#[sqlx::test]
async fn the_transitions_set_the_fields_of_the_log(pool: PgPool) {
    let sent = row_in(&pool, Status::Sending).await;
    let retry = row_in(&pool, Status::Sending).await;
    let failed = row_in(&pool, Status::Sending).await;
    let skipped = row_in(&pool, Status::Pending).await;
    let mut connection = pool.acquire().await.unwrap();
    mark_sent(&mut connection, sent).await.unwrap();
    mark_retry(&mut connection, retry, later(), "Zeitüberschreitung")
        .await
        .unwrap();
    mark_failed(
        &mut connection,
        failed,
        &"x".repeat(LAST_ERROR_MAX_CHARS + 50),
    )
    .await
    .unwrap();
    mark_skipped(&mut connection, skipped, "Kanal nicht erlaubt")
        .await
        .unwrap();

    let fetch = |id: NotificationId| {
        let pool = pool.clone();
        async move {
            sqlx::query_as::<_, (bool, bool, Option<String>)>(
                "SELECT sent_at IS NOT NULL, COALESCE(next_attempt_at = '2099-01-01T00:00:00Z', false), last_error \
                 FROM notification WHERE id = $1",
            )
            .bind(id.get())
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    assert_eq!(fetch(sent).await, (true, false, None));
    assert_eq!(
        fetch(retry).await,
        (false, true, Some("Zeitüberschreitung".to_owned()))
    );
    let (_, _, error) = fetch(failed).await;
    assert_eq!(error.unwrap().chars().count(), LAST_ERROR_MAX_CHARS);
    assert_eq!(
        fetch(skipped).await,
        (false, false, Some("Kanal nicht erlaubt".to_owned()))
    );
}

#[sqlx::test]
async fn claim_due_takes_due_rows_marks_them_sending_and_counts_the_attempt(pool: PgPool) {
    let due = row_in(&pool, Status::Pending).await;
    let waiting = row_in(&pool, Status::Pending).await;
    let sent = row_in(&pool, Status::Sent).await;
    sqlx::query(
        "UPDATE notification SET next_attempt_at = now() + interval '1 hour' WHERE id = $1",
    )
    .bind(waiting.get())
    .execute(&pool)
    .await
    .unwrap();
    let mut connection = pool.acquire().await.unwrap();

    let claimed = claim_due(&mut connection, &ALL, 10).await.unwrap();

    assert_eq!(claimed.len(), 1);
    assert_eq!(claimed[0].id, due);
    assert_eq!(claimed[0].attempts, 1);
    assert_eq!(status_of(&pool, due).await, "sending");
    assert_eq!(status_of(&pool, waiting).await, "pending");
    assert_eq!(status_of(&pool, sent).await, "sent");
    assert!(
        claim_due(&mut connection, &ALL, 10)
            .await
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test]
async fn a_retried_row_is_claimed_again_when_due_and_counts_the_next_attempt(pool: PgPool) {
    let id = row_in(&pool, Status::Pending).await;
    let mut connection = pool.acquire().await.unwrap();
    claim_due(&mut connection, &ALL, 1).await.unwrap();
    mark_retry(
        &mut connection,
        id,
        "2020-01-01T00:00:00Z".parse().unwrap(),
        "e",
    )
    .await
    .unwrap();

    let claimed = claim_due(&mut connection, &ALL, 1).await.unwrap();

    assert_eq!(claimed.len(), 1);
    assert_eq!(claimed[0].attempts, 2);
}

#[sqlx::test]
async fn claim_due_respects_the_limit(pool: PgPool) {
    for _ in 0..3 {
        row_in(&pool, Status::Pending).await;
    }
    let mut connection = pool.acquire().await.unwrap();

    assert_eq!(claim_due(&mut connection, &ALL, 2).await.unwrap().len(), 2);
    assert_eq!(claim_due(&mut connection, &ALL, 2).await.unwrap().len(), 1);
}

#[sqlx::test]
async fn a_row_goes_to_only_one_of_two_concurrent_callers(pool: PgPool) {
    let id = row_in(&pool, Status::Pending).await;
    let mut first = pool.acquire().await.unwrap();
    let mut second = pool.acquire().await.unwrap();
    // Der erste Aufrufer hält die Sperre, bis seine Transaktion endet.
    let mut transaction = sqlx::Connection::begin(&mut *first).await.unwrap();
    let claimed_first = claim_due(&mut transaction, &ALL, 10).await.unwrap();

    let claimed_second = claim_due(&mut second, &ALL, 10).await.unwrap();

    assert_eq!(
        claimed_first.iter().map(|c| c.id).collect::<Vec<_>>(),
        vec![id]
    );
    assert!(
        claimed_second.is_empty(),
        "zweiter Aufrufer überspringt die gesperrte Zeile"
    );
    transaction.commit().await.unwrap();
    assert!(claim_due(&mut second, &ALL, 10).await.unwrap().is_empty());
}

#[sqlx::test]
async fn parallel_callers_claim_disjoint_rows(pool: PgPool) {
    for _ in 0..20 {
        row_in(&pool, Status::Pending).await;
    }
    let run = || {
        let pool = pool.clone();
        tokio::spawn(async move {
            let mut connection = pool.acquire().await.unwrap();
            claim_due(&mut connection, &ALL, 20).await.unwrap()
        })
    };

    let (a, b) = (run(), run());
    let mut ids: Vec<_> = a
        .await
        .unwrap()
        .into_iter()
        .chain(b.await.unwrap())
        .map(|c| c.id.get())
        .collect();

    assert_eq!(ids.len(), 20, "insgesamt genau 20 Übernahmen");
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 20, "keine Zeile doppelt");
}

#[sqlx::test]
async fn claim_due_leaves_rows_of_other_channels_alone(pool: PgPool) {
    let push = row_in(&pool, Status::Pending).await;
    let mut connection = pool.acquire().await.unwrap();

    let claimed = claim_due(&mut connection, &[Channel::Email], 10)
        .await
        .unwrap();

    assert!(claimed.is_empty());
    assert_eq!(status_of(&pool, push).await, "pending");
}

#[sqlx::test]
async fn fail_stuck_marks_old_sending_rows_as_unknown_outcome(pool: PgPool) {
    let old = row_in(&pool, Status::Pending).await;
    let fresh = row_in(&pool, Status::Pending).await;
    let mut connection = pool.acquire().await.unwrap();
    claim_due(&mut connection, &ALL, 10).await.unwrap();
    sqlx::query("UPDATE notification SET claimed_at = now() - interval '1 hour' WHERE id = $1")
        .bind(old.get())
        .execute(&pool)
        .await
        .unwrap();

    let stuck = fail_stuck(&mut connection, std::time::Duration::from_secs(600))
        .await
        .unwrap();

    assert_eq!(
        stuck,
        vec![StuckNotification {
            id: old,
            channel: Channel::Push
        }]
    );
    assert_eq!(status_of(&pool, old).await, "failed");
    assert_eq!(status_of(&pool, fresh).await, "sending");
    let error: Option<String> =
        sqlx::query_scalar("SELECT last_error FROM notification WHERE id = $1")
            .bind(old.get())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(error.as_deref(), Some(UNKNOWN_OUTCOME));
}

async fn confirm_address(pool: &PgPool, id: NotificationId) {
    sqlx::query(
        "UPDATE person SET notify_email = 'a@example.org', notify_email_confirmed_at = now() \
         WHERE id = (SELECT recipient FROM notification WHERE id = $1)",
    )
    .bind(id.get())
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test]
async fn the_email_fallback_needs_a_confirmed_address_and_is_created_once(pool: PgPool) {
    let id = row_in(&pool, Status::Failed).await;
    let mut connection = pool.acquire().await.unwrap();
    assert!(!insert_email_fallback(&mut connection, id).await.unwrap());

    confirm_address(&pool, id).await;
    assert!(insert_email_fallback(&mut connection, id).await.unwrap());
    assert!(!insert_email_fallback(&mut connection, id).await.unwrap());

    let rows: Vec<(String, String, Option<i64>)> =
        sqlx::query_as("SELECT channel, status, fallback_of FROM notification ORDER BY channel")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        rows,
        vec![
            ("email".to_owned(), "pending".to_owned(), Some(id.get())),
            ("push".to_owned(), "failed".to_owned(), None),
        ]
    );
}
