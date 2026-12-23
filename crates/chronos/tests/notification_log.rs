//! Sichten `notification_log` und `notification_delivery_rate` (#333) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::accounts::find_or_create_by_subject;
use chronos_core::{ActorKind, Environment, Error, Frame, OutboxEvent, PersonId, Run};
use chronos_domain::notifications::{
    Channel, EventId, NotificationId, Planned, PlannedNotification, Planner, claim_due,
    insert_planned, mark_failed, mark_sent, mark_skipped,
};
use chronos_domain::register_planner;
use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

/// Benachrichtigt alle Mitglieder des Teams, in dem der Termin angelegt wurde.
struct TeamPlanner;

impl Planner for TeamPlanner {
    const EVENT: &'static str = "appointment.created";

    async fn plan(
        connection: &mut PgConnection,
        event: &OutboxEvent,
    ) -> Result<Vec<Planned>, Error> {
        let team: Uuid = event.payload["team_id"].as_str().unwrap().parse().unwrap();
        let members: Vec<Uuid> =
            sqlx::query_scalar("SELECT person_id FROM membership WHERE team_id = $1")
                .bind(team)
                .fetch_all(connection)
                .await?;
        Ok(members
            .into_iter()
            .map(|id| Planned {
                recipient: PersonId::new(id),
                params: json!({ "title": "Probe" }),
            })
            .collect())
    }
}
register_planner!(TeamPlanner);

/// Fest eingetragener Akteur der Art `rule` (Migration `person_kind_rule`).
const RULE_ACTOR: Uuid = Uuid::from_u128(2);

async fn person(pool: &PgPool, subject: &str) -> PersonId {
    let mut connection = pool.acquire().await.unwrap();
    find_or_create_by_subject(&mut connection, subject, None)
        .await
        .unwrap()
}

async fn event(pool: &PgPool, name: &str, actor: Uuid, correlation_id: Uuid) -> EventId {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ($1, '{}', $2, $3) RETURNING id",
    )
    .bind(name)
    .bind(actor)
    .bind(correlation_id)
    .fetch_one(pool)
    .await
    .unwrap();
    EventId::new(id)
}

#[derive(Clone, Copy)]
enum Outcome {
    Sent,
    Failed,
    Skipped,
    Sending,
    Pending,
}

/// Legt eine Zeile über die Funktionen des Moduls an, führt sie in den Zielstatus und setzt
/// `created_at` auf `created_at` (UTC, RFC 3339). Offene Zeilen (`Pending`) müssen zuletzt
/// angelegt werden, weil `claim_due` sonst auch sie übernimmt.
async fn row(
    pool: &PgPool,
    event_id: EventId,
    trigger_actor: Uuid,
    recipient: PersonId,
    channel: Channel,
    outcome: Outcome,
    created_at: &str,
) -> NotificationId {
    let mut connection = pool.acquire().await.unwrap();
    let planned = PlannedNotification {
        event_id,
        kind: "appointment.created".to_owned(),
        recipient,
        channel,
        trigger_actor: PersonId::new(trigger_actor),
        correlation_id: Uuid::new_v4(),
        params: json!({ "title": "Geheimer Titel" }),
        fallback_of: None,
    };
    assert!(insert_planned(&mut connection, &planned).await.unwrap());
    let id: i64 = sqlx::query_scalar(
        "SELECT id FROM notification WHERE event_id = $1 AND recipient = $2 AND channel = $3",
    )
    .bind(event_id.get())
    .bind(recipient.uuid())
    .bind(channel.as_db())
    .fetch_one(pool)
    .await
    .unwrap();
    let id = NotificationId::new(id);
    match outcome {
        Outcome::Pending => {}
        Outcome::Skipped => mark_skipped(&mut connection, id, "no_target")
            .await
            .unwrap(),
        Outcome::Sending | Outcome::Sent | Outcome::Failed => {
            let claimed = claim_due(&mut connection, &[Channel::Push, Channel::Email], 10)
                .await
                .unwrap();
            assert_eq!(claimed.len(), 1);
            match outcome {
                Outcome::Sent => mark_sent(&mut connection, id).await.unwrap(),
                Outcome::Failed => mark_failed(&mut connection, id, "permanent").await.unwrap(),
                _ => {}
            }
        }
    }
    sqlx::query("UPDATE notification SET created_at = $1::timestamptz WHERE id = $2")
        .bind(created_at)
        .bind(id.get())
        .execute(pool)
        .await
        .unwrap();
    id
}

#[derive(Debug, PartialEq)]
struct Rate {
    channel: String,
    day: String,
    sent: i64,
    failed: i64,
    skipped: i64,
    rate: Option<f64>,
}

async fn rates(pool: &PgPool) -> Vec<Rate> {
    let mut connection = pool.acquire().await.unwrap();
    // Die Tage zählen nach UTC, auch wenn die Sitzung eine andere Zeitzone hat.
    sqlx::query("SET TIME ZONE 'Pacific/Auckland'")
        .execute(&mut *connection)
        .await
        .unwrap();
    let rows: Vec<(String, String, i64, i64, i64, Option<f64>)> = sqlx::query_as(
        "SELECT channel, day::text, sent, failed, skipped, delivery_rate::float8 \
         FROM notification_delivery_rate ORDER BY day, channel",
    )
    .fetch_all(&mut *connection)
    .await
    .unwrap();
    rows.into_iter()
        .map(|(channel, day, sent, failed, skipped, rate)| Rate {
            channel,
            day,
            sent,
            failed,
            skipped,
            rate,
        })
        .collect()
}

#[sqlx::test]
async fn delivery_rate_counts_per_channel_and_day_for_mixed_outcomes(pool: PgPool) {
    let actor = person(&pool, "actor").await;
    let event_id = event(&pool, "appointment.created", actor.uuid(), Uuid::new_v4()).await;
    let mut next = 0;
    let mut add = async |channel, outcome, created_at: &str| {
        next += 1;
        let recipient = person(&pool, &format!("recipient-{next}")).await;
        row(
            &pool,
            event_id,
            actor.uuid(),
            recipient,
            channel,
            outcome,
            created_at,
        )
        .await
    };
    // 1. Dezember, 23:59 UTC: der letzte Augenblick des Tages in UTC.
    let day_one = "2026-12-01T23:59:00Z";
    let day_two = "2026-12-02T00:00:00Z";
    for _ in 0..3 {
        add(Channel::Push, Outcome::Sent, day_one).await;
    }
    add(Channel::Push, Outcome::Failed, day_one).await;
    add(Channel::Push, Outcome::Skipped, day_one).await;
    add(Channel::Email, Outcome::Sent, day_one).await;
    add(Channel::Push, Outcome::Failed, day_two).await;
    add(Channel::Push, Outcome::Failed, day_two).await;
    add(Channel::Email, Outcome::Skipped, day_two).await;
    add(Channel::Email, Outcome::Sending, "2026-12-03T10:00:00Z").await;
    add(Channel::Email, Outcome::Pending, "2026-12-03T10:00:00Z").await;

    let expected = |channel: &str, day: &str, sent, failed, skipped, rate| Rate {
        channel: channel.to_owned(),
        day: day.to_owned(),
        sent,
        failed,
        skipped,
        rate,
    };
    assert_eq!(
        rates(&pool).await,
        vec![
            expected("email", "2026-12-01", 1, 0, 0, Some(1.0)),
            expected("push", "2026-12-01", 3, 1, 1, Some(0.75)),
            expected("email", "2026-12-02", 0, 0, 1, None),
            expected("push", "2026-12-02", 0, 2, 0, Some(0.0)),
            expected("email", "2026-12-03", 0, 0, 0, None),
        ]
    );
}

#[sqlx::test]
async fn log_shows_trigger_event_recipient_channel_and_result_per_notification(pool: PgPool) {
    let person_actor = person(&pool, "actor").await;
    let recipient = person(&pool, "recipient").await;
    let correlation = Uuid::new_v4();
    let by_person = event(
        &pool,
        "appointment.created",
        person_actor.uuid(),
        correlation,
    )
    .await;
    let by_rule = event(&pool, "appointment.reminder", RULE_ACTOR, Uuid::new_v4()).await;
    let sent = row(
        &pool,
        by_person,
        person_actor.uuid(),
        recipient,
        Channel::Push,
        Outcome::Sent,
        "2026-12-01T10:00:00Z",
    )
    .await;
    let failed = row(
        &pool,
        by_rule,
        RULE_ACTOR,
        recipient,
        Channel::Email,
        Outcome::Failed,
        "2026-12-01T11:00:00Z",
    )
    .await;

    type LogRow = (
        i64,
        String,
        Uuid,
        String,
        Uuid,
        String,
        String,
        i32,
        Option<String>,
        bool,
        Option<i64>,
    );
    let rows: Vec<LogRow> = sqlx::query_as(
        "SELECT notification_id, event_name, trigger_actor_id, trigger_actor_kind, recipient, \
                channel, status, attempts, last_error, sent_at IS NOT NULL, fallback_of \
         FROM notification_log ORDER BY notification_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        rows,
        vec![
            (
                sent.get(),
                "appointment.created".to_owned(),
                person_actor.uuid(),
                "person".to_owned(),
                recipient.uuid(),
                "push".to_owned(),
                "sent".to_owned(),
                1,
                None,
                true,
                None,
            ),
            (
                failed.get(),
                "appointment.reminder".to_owned(),
                RULE_ACTOR,
                "rule".to_owned(),
                recipient.uuid(),
                "email".to_owned(),
                "failed".to_owned(),
                1,
                Some("permanent".to_owned()),
                false,
                None,
            ),
        ]
    );
    let event_created: bool = sqlx::query_scalar(
        "SELECT l.event_created_at = o.created_at FROM notification_log l \
         JOIN notification n ON n.id = l.notification_id JOIN outbox o ON o.id = n.event_id \
         WHERE l.notification_id = $1",
    )
    .bind(sent.get())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(event_created);
}

#[sqlx::test]
async fn views_expose_no_addresses_keys_or_parameters_and_the_app_role_may_read_them(pool: PgPool) {
    let columns: Vec<(String, String)> = sqlx::query_as(
        "SELECT table_name, column_name FROM information_schema.columns \
         WHERE table_name IN ('notification_log', 'notification_delivery_rate') \
         ORDER BY table_name, ordinal_position",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let log: Vec<&str> = columns
        .iter()
        .filter(|(view, _)| view == "notification_log")
        .map(|(_, column)| column.as_str())
        .collect();
    assert_eq!(
        log,
        [
            "notification_id",
            "event_name",
            "event_created_at",
            "trigger_actor_id",
            "trigger_actor_kind",
            "recipient",
            "channel",
            "status",
            "attempts",
            "last_error",
            "created_at",
            "sent_at",
            "correlation_id",
            "fallback_of",
        ]
    );
    let rate: Vec<&str> = columns
        .iter()
        .filter(|(view, _)| view == "notification_delivery_rate")
        .map(|(_, column)| column.as_str())
        .collect();
    assert_eq!(
        rate,
        [
            "channel",
            "day",
            "sent",
            "failed",
            "skipped",
            "delivery_rate"
        ]
    );
    for view in ["notification_log", "notification_delivery_rate"] {
        let (select, insert): (bool, bool) = sqlx::query_as(
            "SELECT has_table_privilege('chronos_app', $1, 'SELECT'), \
                    has_table_privilege('chronos_app', $1, 'INSERT')",
        )
        .bind(view)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(select, "{view}: SELECT fehlt");
        assert!(!insert, "{view}: INSERT darf nicht möglich sein");
    }
}

/// Legt Termine über den Rahmen an, plant die Benachrichtigungen über `notification.plan` und
/// führt die Zeilen in gemischte Ergebnisse. Gibt die Auslöser-Kennung zurück.
async fn planned_notifications(pool: &PgPool) -> Uuid {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let caller = frame.test_actor(ActorKind::Person).await.unwrap();
    let team: Uuid =
        sqlx::query_scalar("INSERT INTO team (name) VALUES ('Jugendchor') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap();
    let mut members = vec![caller.id()];
    members.push(person(pool, "member-a").await);
    members.push(person(pool, "member-b").await);
    for member in &members {
        sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
            .bind(member.uuid())
            .bind(team)
            .execute(pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO push_subscription (person, endpoint, p256dh, auth) \
             VALUES ($1, $2, 'k', 'a')",
        )
        .bind(member.uuid())
        .bind(format!("https://push.example/{}", member.uuid()))
        .execute(pool)
        .await
        .unwrap();
    }
    for index in 0..3 {
        let correlation_id = Uuid::new_v4();
        frame
            .execute(
                &caller,
                "appointment.create",
                json!({
                    "team_id": team,
                    "kind": "meeting",
                    "title": format!("Probe {index}"),
                    "starts_local": "2027-01-15T18:30",
                    "ends_local": "2027-01-15T20:00",
                }),
                correlation_id,
                Run::Apply,
            )
            .await
            .unwrap();
        let event_id: i64 = sqlx::query_scalar("SELECT id FROM outbox WHERE correlation_id = $1")
            .bind(correlation_id)
            .fetch_one(pool)
            .await
            .unwrap();
        frame
            .execute(
                &frame.rule_principal(),
                "notification.plan",
                json!({ "event_id": event_id }),
                correlation_id,
                Run::Apply,
            )
            .await
            .unwrap();
    }
    let mut connection = pool.acquire().await.unwrap();
    let mut index = 0;
    loop {
        let claimed = claim_due(&mut connection, &[Channel::Push, Channel::Email], 1)
            .await
            .unwrap();
        let Some(next) = claimed.first() else { break };
        match index % 3 {
            0 | 1 => mark_sent(&mut connection, next.id).await.unwrap(),
            _ => mark_failed(&mut connection, next.id, "permanent")
                .await
                .unwrap(),
        }
        index += 1;
    }
    caller.id().uuid()
}

#[sqlx::test]
async fn every_row_has_a_trigger_actor_and_an_event(pool: PgPool) {
    planned_notifications(&pool).await;

    let (total, in_log, without_trigger_or_event): (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM notification), \
                (SELECT count(*) FROM notification_log), \
                (SELECT count(*) FROM notification_log \
                 WHERE trigger_actor_id IS NULL OR trigger_actor_kind IS NULL \
                    OR event_name IS NULL OR event_created_at IS NULL)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(total, 9);
    assert_eq!(in_log, total, "die Sicht darf keine Zeile verlieren");
    assert_eq!(without_trigger_or_event, 0);
}

#[sqlx::test]
async fn a_row_without_trigger_actor_or_event_cannot_be_stored(pool: PgPool) {
    let trigger = planned_notifications(&pool).await;
    let (event_id, recipient): (i64, Uuid) =
        sqlx::query_as("SELECT event_id, recipient FROM notification LIMIT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    let insert = "INSERT INTO notification (event_id, kind, recipient, channel, trigger_actor, \
                  correlation_id, params, status) \
                  VALUES ($1, 'appointment.created', $2, 'email', $3, $4, '{}', 'pending')";
    let attempt = |event: i64, actor: Option<Uuid>| {
        let pool = pool.clone();
        async move {
            sqlx::query(insert)
                .bind(event)
                .bind(recipient)
                .bind(actor)
                .bind(Uuid::new_v4())
                .execute(&pool)
                .await
                .unwrap_err()
        }
    };
    let code = |error: sqlx::Error| {
        error
            .as_database_error()
            .and_then(|e| e.code().map(|c| c.into_owned()))
    };
    assert_eq!(
        code(attempt(event_id, None).await).as_deref(),
        Some("23502")
    );
    assert_eq!(
        code(attempt(event_id, Some(Uuid::new_v4())).await).as_deref(),
        Some("23503")
    );
    assert_eq!(
        code(attempt(i64::MAX, Some(trigger)).await).as_deref(),
        Some("23503")
    );
}

#[sqlx::test]
async fn a_sent_row_leads_by_correlation_id_to_event_actor_and_time(pool: PgPool) {
    let trigger = planned_notifications(&pool).await;

    let sent: Vec<(i64, Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT notification_id, correlation_id, trigger_actor_id, event_name \
         FROM notification_log WHERE status = 'sent' ORDER BY notification_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(!sent.is_empty());
    for (notification_id, correlation_id, trigger_actor_id, event_name) in sent {
        assert_eq!(trigger_actor_id, trigger);
        let (event, actor, event_time): (String, Uuid, bool) = sqlx::query_as(
            "SELECT o.event, o.actor, o.created_at = l.event_created_at \
             FROM notification_log l JOIN outbox o ON o.correlation_id = l.correlation_id \
             WHERE l.notification_id = $1",
        )
        .bind(notification_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(event, event_name);
        assert_eq!(actor, trigger);
        assert!(event_time);
        let (action, history_actor, occurred_at): (String, Uuid, bool) = sqlx::query_as(
            "SELECT h.action, h.actor, h.occurred_at IS NOT NULL \
             FROM history h WHERE h.correlation_id = $1 AND h.object_kind = 'appointment'",
        )
        .bind(correlation_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(action, "appointment.create");
        assert_eq!(history_actor, trigger);
        assert!(occurred_at);
    }
}
