//! Purge loop (#193): runs the operation on every tick, survives failures, stops on signal.

use std::time::Duration;

use chronos_core::{Environment, Frame};
use chronos_domain as _;
use chronos_worker::{PurgeConfig, run_purge};
use sqlx::PgPool;
use tokio_util::sync::CancellationToken;
use tracing::instrument::WithSubscriber;

use super::support::LogBuffer;

const WAIT_LIMIT: Duration = Duration::from_secs(10);

fn every(interval: Duration) -> PurgeConfig {
    PurgeConfig { interval }
}

async fn add_expired_team(pool: &PgPool, name: &str) {
    sqlx::query(
        "INSERT INTO team (name, deleted_at, deletion_group_id) \
         VALUES ($1, now() - interval '31 days', gen_random_uuid())",
    )
    .bind(name)
    .execute(pool)
    .await
    .unwrap();
}

async fn teams(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM team")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn wait_until_teams(pool: &PgPool, expected: i64) {
    tokio::time::timeout(WAIT_LIMIT, async {
        while teams(pool).await != expected {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the purge reaches the expected state in time");
}

async fn stop(purge: tokio::task::JoinHandle<()>, token: &CancellationToken) {
    token.cancel();
    tokio::time::timeout(WAIT_LIMIT, purge)
        .await
        .expect("the purge stops in time")
        .unwrap();
}

#[sqlx::test]
async fn purges_at_start_and_at_every_tick_and_stops_during_the_wait(pool: PgPool) {
    add_expired_team(&pool, "Alt 1").await;
    let frame = Frame::new(pool.clone(), Environment::Production);
    let token = CancellationToken::new();
    let purge = tokio::spawn({
        let token = token.clone();
        async move { run_purge(&frame, &every(Duration::from_millis(50)), token).await }
    });

    wait_until_teams(&pool, 0).await;
    add_expired_team(&pool, "Alt 2").await;
    wait_until_teams(&pool, 0).await;

    stop(purge, &token).await;
}

#[sqlx::test]
async fn a_long_interval_does_not_delay_the_stop(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Production);
    let token = CancellationToken::new();
    let purge = tokio::spawn({
        let token = token.clone();
        async move { run_purge(&frame, &every(Duration::from_secs(3600)), token).await }
    });
    tokio::time::sleep(Duration::from_millis(200)).await;

    stop(purge, &token).await;
}

#[sqlx::test]
async fn a_failed_run_is_logged_without_content_and_repeated(pool: PgPool) {
    add_expired_team(&pool, "Geheimname").await;
    sqlx::query("ALTER TABLE appointment RENAME TO appointment_away")
        .execute(&pool)
        .await
        .unwrap();
    let frame = Frame::new(pool.clone(), Environment::Production);
    let token = CancellationToken::new();
    let (buffer, subscriber) = LogBuffer::subscriber();
    let purge = tokio::spawn({
        let token = token.clone();
        async move {
            run_purge(&frame, &every(Duration::from_millis(50)), token)
                .with_subscriber(subscriber)
                .await
        }
    });

    tokio::time::timeout(WAIT_LIMIT, async {
        while !buffer.lines().iter().any(|line| line["level"] == "ERROR") {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the failure is logged");
    assert_eq!(teams(&pool).await, 1);
    sqlx::query("ALTER TABLE appointment_away RENAME TO appointment")
        .execute(&pool)
        .await
        .unwrap();
    wait_until_teams(&pool, 0).await;
    stop(purge, &token).await;

    let lines = buffer.lines();
    let failure = lines
        .iter()
        .find(|line| line["level"] == "ERROR")
        .expect("an error entry");
    assert_eq!(failure["fields"]["error_code"], "database");
    assert!(failure["fields"]["correlation_id"].is_string());
    assert!(
        !lines
            .iter()
            .any(|line| line.to_string().contains("Geheimname"))
    );
    assert!(lines.iter().any(|line| line["fields"]["purged_teams"] == 1));
}
