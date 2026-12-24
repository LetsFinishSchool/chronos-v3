//! Reminder loop (#507): runs once a day at 08:00 Europe/Berlin, catches up a missed run at
//! the start, never twice. The clock is moved by the test, nothing waits for real time.

use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use chronos_core::{Environment, Frame};
use chronos_domain as _;
use chronos_worker::{Clock, RemindersConfig, run_reminders};
use sqlx::PgPool;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

const WAIT_LIMIT: Duration = Duration::from_secs(10);
/// Time the loop gets to do something it should not do.
const QUIET: Duration = Duration::from_millis(400);

#[derive(Clone)]
struct ManualClock(Arc<Mutex<SystemTime>>);

impl ManualClock {
    /// `text` is an RFC 3339 instant.
    fn at(text: &str) -> Self {
        let clock = Self(Arc::new(Mutex::new(SystemTime::UNIX_EPOCH)));
        clock.set(text);
        clock
    }

    fn set(&self, text: &str) {
        let instant: chronos_core::time::Timestamp = text.parse().unwrap();
        *self.0.lock().unwrap() = SystemTime::UNIX_EPOCH
            + Duration::from_micros(u64::try_from(chronos_core::time::micros(instant)).unwrap());
    }
}

impl Clock for ManualClock {
    fn now(&self) -> SystemTime {
        *self.0.lock().unwrap()
    }
}

fn fast() -> RemindersConfig {
    RemindersConfig {
        poll_interval: Duration::from_millis(20),
    }
}

async fn add_meeting(pool: &PgPool, team: Uuid, starts_at: &str) {
    sqlx::query(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, 'meeting', 'Probe', $2::timestamptz, $2::timestamptz + interval '1 hour', \
                 'Europe/Berlin')",
    )
    .bind(team)
    .bind(starts_at)
    .execute(pool)
    .await
    .unwrap();
}

async fn add_team(pool: &PgPool) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name) VALUES ('Chor') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn events(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM outbox WHERE event = 'response.reminder'")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn wait_for_events(pool: &PgPool, expected: i64) {
    tokio::time::timeout(WAIT_LIMIT, async {
        while events(pool).await != expected {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the reminder run happens in time");
}

fn start(pool: &PgPool, clock: &ManualClock) -> (tokio::task::JoinHandle<()>, CancellationToken) {
    let frame = Frame::new(pool.clone(), Environment::Production);
    let token = CancellationToken::new();
    let handle = tokio::spawn({
        let (token, clock) = (token.clone(), clock.clone());
        async move { run_reminders(&frame, &clock, &fast(), token).await }
    });
    (handle, token)
}

async fn stop(handle: tokio::task::JoinHandle<()>, token: &CancellationToken) {
    token.cancel();
    tokio::time::timeout(WAIT_LIMIT, handle)
        .await
        .expect("the loop stops in time")
        .unwrap();
}

#[sqlx::test]
async fn waits_for_eight_runs_once_that_day_and_again_the_next_day(pool: PgPool) {
    let team = add_team(&pool).await;
    add_meeting(&pool, team, "2027-01-20T18:00:00Z").await;
    // 07:30 in Berlin.
    let clock = ManualClock::at("2027-01-15T06:30:00Z");
    let (handle, token) = start(&pool, &clock);

    tokio::time::sleep(QUIET).await;
    assert_eq!(events(&pool).await, 0, "not before 08:00");

    clock.set("2027-01-15T07:00:00Z");
    wait_for_events(&pool, 1).await;
    // A new appointment of the same day waits for the next run.
    add_meeting(&pool, team, "2027-01-21T18:00:00Z").await;
    clock.set("2027-01-15T15:00:00Z");
    tokio::time::sleep(QUIET).await;
    assert_eq!(events(&pool).await, 1, "one run per day");

    clock.set("2027-01-16T07:00:00Z");
    wait_for_events(&pool, 2).await;
    stop(handle, &token).await;
}

#[sqlx::test]
async fn a_start_after_eight_catches_up_the_missed_run_but_a_restart_adds_nothing(pool: PgPool) {
    let team = add_team(&pool).await;
    add_meeting(&pool, team, "2027-01-20T18:00:00Z").await;
    // The worker was off at 08:00 and starts at 11:00 Berlin time.
    let clock = ManualClock::at("2027-01-15T10:00:00Z");

    let (handle, token) = start(&pool, &clock);
    wait_for_events(&pool, 1).await;
    stop(handle, &token).await;

    // Later that day a restart finds the window of 08:00, not that of its own start: an
    // appointment that enters the week only after 08:00 waits for tomorrow.
    clock.set("2027-01-15T15:00:00Z");
    add_meeting(&pool, team, "2027-01-22T10:00:00Z").await;
    let (handle, token) = start(&pool, &clock);
    tokio::time::sleep(QUIET).await;
    stop(handle, &token).await;
    assert_eq!(events(&pool).await, 1);
}

#[sqlx::test]
async fn two_workers_at_the_same_time_enter_the_reminders_once(pool: PgPool) {
    let team = add_team(&pool).await;
    add_meeting(&pool, team, "2027-01-20T18:00:00Z").await;
    add_meeting(&pool, team, "2027-01-19T18:00:00Z").await;
    let clock = ManualClock::at("2027-01-15T10:00:00Z");

    let first = start(&pool, &clock);
    let second = start(&pool, &clock);
    wait_for_events(&pool, 1).await;
    tokio::time::sleep(QUIET).await;
    stop(first.0, &first.1).await;
    stop(second.0, &second.1).await;

    assert_eq!(events(&pool).await, 1);
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM response_reminder")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 2);
}
