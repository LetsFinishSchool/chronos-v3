//! Session heartbeat (#159, ADR-008) against the mock identity service and real PostgreSQL.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chronos_adapters::identity::mock::{Fault, MockIdentityService};
use chronos_adapters::identity::{
    IdentityError, IdentityProvider, Login, LoginRequest, LogoutTarget, OidcClient, RefreshError,
    Refreshed, Secret, code_from_callback,
};
use chronos_core::session::{
    IDLE_TIMEOUT, KEY_LEN, REFRESH_INTERVAL, SessionKeys, SessionStore, SessionToken,
};
use chronos_worker::{
    ALARM_FIELD_VALUE, Clock, HeartbeatConfig, Step, refresh_next, run_heartbeat,
};
use sqlx::PgPool;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;
use tracing::instrument::WithSubscriber;

use super::support::LogBuffer;

const REDIRECT: &str = "https://chronos.test/auth/callback";
const SECOND: Duration = Duration::from_secs(1);

fn minutes(count: u64) -> Duration {
    Duration::from_secs(count * 60)
}

fn start() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_800_000_000)
}

fn keys(current: &str) -> SessionKeys {
    SessionKeys::new(current, [(current.to_owned(), [7; KEY_LEN])]).unwrap()
}

/// The real client, counting the refresh calls and optionally slowing them down.
struct Probe {
    client: OidcClient,
    calls: AtomicUsize,
    delay: Duration,
    entered: Notify,
}

impl IdentityProvider for Probe {
    async fn begin_login(&self, redirect_uri: &str) -> Result<LoginRequest, IdentityError> {
        self.client.begin_login(redirect_uri).await
    }

    async fn complete_login(
        &self,
        code: &str,
        pkce_verifier: &Secret,
        nonce: &str,
        redirect_uri: &str,
    ) -> Result<Login, IdentityError> {
        self.client
            .complete_login(code, pkce_verifier, nonce, redirect_uri)
            .await
    }

    async fn refresh(&self, refresh_token: &Secret) -> Result<Refreshed, RefreshError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.entered.notify_one();
        tokio::time::sleep(self.delay).await;
        self.client.refresh(refresh_token).await
    }

    async fn verify_logout_token(&self, token: &str) -> Result<LogoutTarget, IdentityError> {
        self.client.verify_logout_token(token).await
    }

    async fn end_session_url(
        &self,
        uri: &str,
        id_token_hint: Option<&str>,
    ) -> Result<String, IdentityError> {
        self.client.end_session_url(uri, id_token_hint).await
    }
}

struct Fixture {
    pool: PgPool,
    mock: MockIdentityService,
    identity: Probe,
    store: SessionStore,
}

impl Fixture {
    async fn new(pool: &PgPool) -> Self {
        Self::with_delay(pool, Duration::ZERO).await
    }

    async fn with_delay(pool: &PgPool, delay: Duration) -> Self {
        let mock = MockIdentityService::start().await;
        let mut config = mock.config();
        // The tests stop slow calls themselves, not the client's own limit.
        config.request_timeout = Duration::from_secs(60);
        Self {
            pool: pool.clone(),
            identity: Probe {
                client: OidcClient::new(config).unwrap(),
                calls: AtomicUsize::new(0),
                delay,
                entered: Notify::new(),
            },
            store: SessionStore::new(pool.clone(), keys("k1")),
            mock,
        }
    }

    /// Logs `subject` in at the mock and stores a session created at `at`.
    async fn session(&self, subject: &str, at: SystemTime) -> SessionToken {
        self.session_with_refresh_token(subject, at).await.0
    }

    async fn session_with_refresh_token(
        &self,
        subject: &str,
        at: SystemTime,
    ) -> (SessionToken, Secret) {
        self.session_with_operator_flag(subject, at, false).await
    }

    async fn session_with_operator_flag(
        &self,
        subject: &str,
        at: SystemTime,
        operator: bool,
    ) -> (SessionToken, Secret) {
        let session_id = format!("sid-{subject}");
        self.mock.set_user(subject, &session_id);
        let request = self.identity.client.begin_login(REDIRECT).await.unwrap();
        let callback = self.mock.follow_login(&request).await;
        let code = code_from_callback(&callback, &request.state).unwrap();
        let login = self
            .identity
            .client
            .complete_login(&code, &request.pkce_verifier, &request.nonce, REDIRECT)
            .await
            .unwrap();
        let token = self
            .store
            .sign_in(
                subject,
                None,
                operator,
                Some(&session_id),
                login.refresh_token.expose(),
                Some(login.id_token.expose()),
                at,
            )
            .await
            .unwrap();
        (token, login.refresh_token)
    }

    async fn step(&self, now: SystemTime) -> Step {
        refresh_next(
            &self.store,
            &self.identity,
            &HeartbeatConfig::default(),
            now,
            &CancellationToken::new(),
        )
        .await
        .unwrap()
    }

    fn refresh_calls(&self) -> usize {
        self.identity.calls.load(Ordering::SeqCst)
    }

    async fn next_refresh_at(&self, subject: &str) -> SystemTime {
        self.time_of(
            "SELECT (extract(epoch FROM s.next_refresh_at) * 1000000)::bigint FROM session s \
             JOIN person p ON p.id = s.person_id WHERE p.oidc_subject = $1",
            subject,
        )
        .await
        .unwrap()
    }

    async fn failed_since(&self, subject: &str) -> Option<SystemTime> {
        self.time_of(
            "SELECT (extract(epoch FROM s.refresh_failed_since) * 1000000)::bigint FROM session s \
             JOIN person p ON p.id = s.person_id WHERE p.oidc_subject = $1",
            subject,
        )
        .await
    }

    async fn time_of(&self, query: &'static str, subject: &str) -> Option<SystemTime> {
        let micros: Option<i64> = sqlx::query_scalar(query)
            .bind(subject)
            .fetch_one(&self.pool)
            .await
            .unwrap();
        micros.map(|micros| UNIX_EPOCH + Duration::from_micros(micros as u64))
    }

    async fn session_count(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM session")
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }
}

#[sqlx::test]
async fn a_due_session_is_renewed_and_the_rotated_token_is_stored(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let token = fixture.session("kc-1", start()).await;
    let due = start() + REFRESH_INTERVAL;

    assert_eq!(fixture.step(due - SECOND).await, Step::Idle);
    assert_eq!(fixture.refresh_calls(), 0);
    assert_eq!(fixture.step(due).await, Step::Renewed);

    assert_eq!(
        fixture.next_refresh_at("kc-1").await,
        due + REFRESH_INTERVAL
    );
    assert_eq!(fixture.step(due + SECOND).await, Step::Idle);
    // The mock treats a token it has already rotated as reused and ends the session, so a
    // second renewal only succeeds with the stored, rotated token.
    assert_eq!(fixture.step(due + REFRESH_INTERVAL).await, Step::Renewed);
    let principal = fixture.store.resolve(&token, due).await.unwrap();
    assert!(principal.is_some());
}

async fn is_operator(fixture: &Fixture, token: &SessionToken, at: SystemTime) -> bool {
    fixture
        .store
        .resolve(token, at)
        .await
        .unwrap()
        .unwrap()
        .is_operator()
}

#[sqlx::test]
async fn a_renewal_without_the_operator_role_withdraws_the_rights(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    fixture.mock.set_roles("kc-1", &["chronos-operator"]);
    let (token, _) = fixture
        .session_with_operator_flag("kc-1", start(), true)
        .await;
    let due = start() + REFRESH_INTERVAL;
    assert!(is_operator(&fixture, &token, start()).await);

    assert_eq!(fixture.step(due).await, Step::Renewed);
    assert!(is_operator(&fixture, &token, due).await);

    fixture.mock.set_roles("kc-1", &[]);
    assert_eq!(fixture.step(due + REFRESH_INTERVAL).await, Step::Renewed);
    assert!(!is_operator(&fixture, &token, due + REFRESH_INTERVAL).await);
}

#[sqlx::test]
async fn a_renewal_with_the_operator_role_grants_the_rights(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let (token, _) = fixture
        .session_with_operator_flag("kc-1", start(), false)
        .await;
    fixture.mock.set_roles("kc-1", &["chronos-operator"]);
    let due = start() + REFRESH_INTERVAL;

    assert_eq!(fixture.step(due).await, Step::Renewed);

    assert!(is_operator(&fixture, &token, due).await);
}

/// Makes every ID token the mock issues differ from the one before.
fn distinct_id_tokens(mock: &MockIdentityService) {
    let counter = std::sync::atomic::AtomicUsize::new(0);
    mock.tweak_id_token(move |claims| {
        claims["jti"] = serde_json::json!(counter.fetch_add(1, Ordering::SeqCst));
    });
}

#[sqlx::test]
async fn a_renewal_with_an_id_token_replaces_the_stored_one(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    distinct_id_tokens(&fixture.mock);
    let token = fixture.session("kc-1", start()).await;
    let before = fixture.store.id_token(&token).await.unwrap().unwrap();
    let due = start() + REFRESH_INTERVAL;

    assert_eq!(fixture.step(due).await, Step::Renewed);

    let after = fixture.store.id_token(&token).await.unwrap().unwrap();
    assert_ne!(after, before);
    assert_eq!(after.split('.').count(), 3);
}

#[sqlx::test]
async fn a_renewal_without_an_id_token_keeps_the_stored_one(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    distinct_id_tokens(&fixture.mock);
    let token = fixture.session("kc-1", start()).await;
    let before = fixture.store.id_token(&token).await.unwrap().unwrap();
    fixture.mock.set_refresh_without_id_token(true);
    let due = start() + REFRESH_INTERVAL;

    assert_eq!(fixture.step(due).await, Step::Renewed);

    assert_eq!(fixture.store.id_token(&token).await.unwrap(), Some(before));
}

#[sqlx::test]
async fn a_renewal_without_an_id_token_leaves_the_flag_alone(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let (token, _) = fixture
        .session_with_operator_flag("kc-1", start(), true)
        .await;
    fixture.mock.set_roles("kc-1", &[]);
    fixture.mock.set_refresh_without_id_token(true);
    let due = start() + REFRESH_INTERVAL;

    assert_eq!(fixture.step(due).await, Step::Renewed);

    assert!(is_operator(&fixture, &token, due).await);
}

#[sqlx::test]
async fn the_configured_role_name_is_the_one_that_counts(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let (token, _) = fixture
        .session_with_operator_flag("kc-1", start(), false)
        .await;
    fixture.mock.set_roles("kc-1", &["betrieb"]);
    let due = start() + REFRESH_INTERVAL;
    let config = HeartbeatConfig {
        operator_role: "betrieb".to_owned(),
        ..HeartbeatConfig::default()
    };

    let step = refresh_next(
        &fixture.store,
        &fixture.identity,
        &config,
        due,
        &CancellationToken::new(),
    )
    .await
    .unwrap();

    assert_eq!(step, Step::Renewed);
    assert!(is_operator(&fixture, &token, due).await);
}

#[sqlx::test]
async fn unavailable_keeps_the_session_and_retries_after_5_15_30_minutes_then_hourly(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let token = fixture.session("kc-1", start()).await;
    fixture.mock.set_fault(Some(Fault::ServerError));
    let first_attempt = start() + REFRESH_INTERVAL;

    let mut now = first_attempt;
    let mut waits = Vec::new();
    for _ in 0..6 {
        assert_eq!(fixture.step(now).await, Step::Retrying);
        let next = fixture.next_refresh_at("kc-1").await;
        waits.push(next.duration_since(now).unwrap());
        assert_eq!(fixture.step(next - SECOND).await, Step::Idle, "not earlier");
        now = next;
    }

    assert_eq!(waits, [5, 15, 30, 60, 60, 60].map(minutes));
    assert_eq!(fixture.failed_since("kc-1").await, Some(first_attempt));
    assert!(fixture.store.resolve(&token, now).await.unwrap().is_some());

    fixture.mock.set_fault(None);
    assert_eq!(fixture.step(now).await, Step::Renewed);
    assert_eq!(fixture.failed_since("kc-1").await, None);
    assert_eq!(
        fixture.next_refresh_at("kc-1").await,
        now + REFRESH_INTERVAL
    );
}

#[sqlx::test]
async fn a_call_that_exceeds_the_time_limit_counts_as_unavailable(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let token = fixture.session("kc-1", start()).await;
    let due = start() + REFRESH_INTERVAL;
    fixture.mock.set_fault(Some(Fault::Timeout));
    let config = HeartbeatConfig {
        refresh_timeout: Duration::from_millis(200),
        ..HeartbeatConfig::default()
    };

    let step = refresh_next(
        &fixture.store,
        &fixture.identity,
        &config,
        due,
        &CancellationToken::new(),
    )
    .await
    .unwrap();

    assert_eq!(step, Step::Retrying);
    assert_eq!(fixture.next_refresh_at("kc-1").await, due + minutes(5));
    assert!(fixture.store.resolve(&token, due).await.unwrap().is_some());
}

#[sqlx::test]
async fn a_refused_refresh_token_ends_the_session(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let token = fixture.session("kc-1", start()).await;
    let due = start() + REFRESH_INTERVAL;
    fixture.mock.set_fault(Some(Fault::InvalidGrant));

    assert_eq!(fixture.step(due).await, Step::Ended);

    assert_eq!(fixture.session_count().await, 0);
    assert!(fixture.store.resolve(&token, due).await.unwrap().is_none());
}

#[sqlx::test]
async fn a_reused_refresh_token_ends_the_session(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let (token, stored) = fixture.session_with_refresh_token("kc-1", start()).await;
    let due = start() + REFRESH_INTERVAL;
    // Someone else uses the stored token first; the service rotates it, ours is now spent.
    fixture.identity.client.refresh(&stored).await.unwrap();

    assert_eq!(fixture.step(due).await, Step::Ended);

    assert_eq!(fixture.session_count().await, 0);
    assert!(fixture.store.resolve(&token, due).await.unwrap().is_none());
}

#[sqlx::test]
async fn an_unreadable_refresh_token_ends_the_session_without_a_call(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    fixture.session("kc-1", start()).await;
    let store_without_the_key = SessionStore::new(pool.clone(), keys("k2"));

    let step = refresh_next(
        &store_without_the_key,
        &fixture.identity,
        &HeartbeatConfig::default(),
        start() + REFRESH_INTERVAL,
        &CancellationToken::new(),
    )
    .await
    .unwrap();

    assert_eq!(step, Step::Discarded);
    assert_eq!(fixture.session_count().await, 0);
    assert_eq!(fixture.refresh_calls(), 0);
}

#[sqlx::test]
async fn sessions_expired_by_idleness_are_not_renewed(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let token = fixture.session("kc-1", start()).await;
    let later = start() + IDLE_TIMEOUT + SECOND;

    assert_eq!(fixture.step(later).await, Step::Idle);

    assert_eq!(fixture.refresh_calls(), 0);
    assert!(
        fixture
            .store
            .resolve(&token, later)
            .await
            .unwrap()
            .is_none()
    );
    // Cleaning up expired sessions is #33; the heartbeat leaves the row alone.
    assert_eq!(fixture.session_count().await, 1);
}

#[sqlx::test]
async fn two_workers_renew_the_same_session_only_once(pool: PgPool) {
    let fixture = Fixture::with_delay(&pool, Duration::from_millis(300)).await;
    fixture.session("kc-1", start()).await;
    let due = start() + REFRESH_INTERVAL;

    let (first, second) = tokio::join!(fixture.step(due), fixture.step(due));

    let mut steps = [first, second];
    steps.sort_by_key(|step| format!("{step:?}"));
    assert_eq!(steps, [Step::Idle, Step::Renewed]);
    assert_eq!(fixture.refresh_calls(), 1);
    assert_eq!(
        fixture.next_refresh_at("kc-1").await,
        due + REFRESH_INTERVAL
    );
}

struct ManualClock(Mutex<SystemTime>);

impl ManualClock {
    fn at(time: SystemTime) -> Self {
        Self(Mutex::new(time))
    }

    fn set(&self, time: SystemTime) {
        *self.0.lock().unwrap() = time;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> SystemTime {
        *self.0.lock().unwrap()
    }
}

fn loop_config() -> HeartbeatConfig {
    HeartbeatConfig {
        poll_interval: Duration::from_millis(5),
        shutdown_grace: Duration::from_millis(100),
        ..HeartbeatConfig::default()
    }
}

async fn wait_until<F: Future<Output = bool>>(mut condition: impl FnMut() -> F) {
    tokio::time::timeout(Duration::from_secs(10), async {
        while !condition().await {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the condition holds in time");
}

fn count_lines(log: &LogBuffer, matches: impl Fn(&serde_json::Value) -> bool) -> usize {
    log.lines().iter().filter(|line| matches(line)).count()
}

fn is_retry_warning(line: &serde_json::Value) -> bool {
    line["fields"]["message"]
        .as_str()
        .is_some_and(|message| message.starts_with("refresh failed"))
}

fn is_alarm(line: &serde_json::Value) -> bool {
    line["level"] == "ERROR" && line["fields"]["alarm"] == ALARM_FIELD_VALUE
}

/// Runs the loop next to `driver` and fails if both do not finish within `limit`.
async fn run_loop(
    fixture: &Fixture,
    clock: &ManualClock,
    config: &HeartbeatConfig,
    shutdown: &CancellationToken,
    limit: Duration,
    driver: impl Future<Output = ()>,
) {
    let looping = run_heartbeat(
        &fixture.store,
        &fixture.identity,
        clock,
        config,
        shutdown.clone(),
    );
    tokio::time::timeout(limit, async { tokio::join!(looping, driver) })
        .await
        .expect("the loop and the test finish in time");
}

#[sqlx::test]
async fn the_alarm_comes_once_per_hour_without_success_and_stops_after_one(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    fixture.session("kc-1", start()).await;
    fixture.session("kc-2", start()).await;
    fixture.mock.set_fault(Some(Fault::ServerError));
    let first = start() + REFRESH_INTERVAL;
    let clock = ManualClock::at(first);
    let shutdown = CancellationToken::new();
    let (log, subscriber) = LogBuffer::subscriber();

    let driver = async {
        // (minute after the first attempt, failed attempts so far, alarms so far). Both
        // sessions fail at 0, 5, 20, 50, 110 and 170; the alarm comes by the clock, so also
        // at minute 60 and 120, where nothing is attempted.
        let planned = [
            (0, 2, 0),
            (5, 4, 0),
            (20, 6, 0),
            (50, 8, 0),
            (60, 8, 1),
            (110, 10, 1),
            (120, 10, 2),
            (170, 12, 2),
        ];
        for (offset, attempts, alarms) in planned {
            clock.set(first + minutes(offset));
            wait_until(|| async {
                count_lines(&log, is_retry_warning) >= attempts
                    && count_lines(&log, is_alarm) >= alarms
            })
            .await;
            // Nothing more may follow: no second alarm, no early one.
            tokio::time::sleep(Duration::from_millis(50)).await;
            assert_eq!(
                (
                    count_lines(&log, is_retry_warning),
                    count_lines(&log, is_alarm)
                ),
                (attempts, alarms),
                "at minute {offset}"
            );
        }

        fixture.mock.set_fault(None);
        let recovered = first + minutes(230);
        clock.set(recovered);
        wait_until(|| async {
            fixture.next_refresh_at("kc-1").await > recovered
                && fixture.next_refresh_at("kc-2").await > recovered
        })
        .await;
        fixture.mock.set_fault(Some(Fault::ServerError));
        clock.set(recovered + REFRESH_INTERVAL);
        wait_until(|| async { count_lines(&log, is_retry_warning) >= 14 }).await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(
            count_lines(&log, is_alarm),
            2,
            "a new series starts its hour from the beginning"
        );
        shutdown.cancel();
    };
    run_loop(
        &fixture,
        &clock,
        &loop_config(),
        &shutdown,
        Duration::from_secs(30),
        driver,
    )
    .with_subscriber(subscriber)
    .await;
}

#[sqlx::test]
async fn the_loop_renews_every_due_session_and_waits_when_none_is_due(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    fixture.session("kc-1", start()).await;
    fixture.session("kc-2", start()).await;
    let due = start() + REFRESH_INTERVAL;
    let clock = ManualClock::at(due);
    let shutdown = CancellationToken::new();

    let driver = async {
        wait_until(|| async {
            fixture.next_refresh_at("kc-1").await > due
                && fixture.next_refresh_at("kc-2").await > due
        })
        .await;
        shutdown.cancel();
    };
    run_loop(
        &fixture,
        &clock,
        &loop_config(),
        &shutdown,
        Duration::from_secs(30),
        driver,
    )
    .await;

    assert_eq!(fixture.refresh_calls(), 2);
}

#[sqlx::test]
async fn shutdown_interrupts_the_pause_without_due_sessions(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let shutdown = CancellationToken::new();
    let config = HeartbeatConfig {
        poll_interval: Duration::from_secs(3600),
        ..HeartbeatConfig::default()
    };

    let driver = async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        shutdown.cancel();
    };
    run_loop(
        &fixture,
        &ManualClock::at(start()),
        &config,
        &shutdown,
        Duration::from_secs(5),
        driver,
    )
    .await;
}

#[sqlx::test]
async fn shutdown_does_not_wait_for_a_hanging_refresh_and_leaves_the_session_untouched(
    pool: PgPool,
) {
    let fixture = Fixture::with_delay(&pool, Duration::from_secs(3600)).await;
    let token = fixture.session("kc-1", start()).await;
    let due = start() + REFRESH_INTERVAL;
    let shutdown = CancellationToken::new();

    let driver = async {
        fixture.identity.entered.notified().await;
        shutdown.cancel();
    };
    run_loop(
        &fixture,
        &ManualClock::at(due),
        &loop_config(),
        &shutdown,
        Duration::from_secs(5),
        driver,
    )
    .await;

    assert_eq!(fixture.next_refresh_at("kc-1").await, due);
    assert_eq!(fixture.failed_since("kc-1").await, None);
    assert!(fixture.store.resolve(&token, due).await.unwrap().is_some());
}

#[sqlx::test]
async fn shutdown_lets_a_running_refresh_finish_so_the_rotated_token_is_kept(pool: PgPool) {
    let fixture = Fixture::with_delay(&pool, Duration::from_millis(300)).await;
    fixture.session("kc-1", start()).await;
    let due = start() + REFRESH_INTERVAL;
    let shutdown = CancellationToken::new();
    let config = HeartbeatConfig {
        shutdown_grace: Duration::from_secs(5),
        ..loop_config()
    };

    let driver = async {
        fixture.identity.entered.notified().await;
        shutdown.cancel();
    };
    run_loop(
        &fixture,
        &ManualClock::at(due),
        &config,
        &shutdown,
        Duration::from_secs(10),
        driver,
    )
    .await;

    assert_eq!(
        fixture.next_refresh_at("kc-1").await,
        due + REFRESH_INTERVAL
    );
    assert_eq!(fixture.step(due + REFRESH_INTERVAL).await, Step::Renewed);
}

#[sqlx::test]
async fn two_workers_renew_different_due_sessions_in_parallel(pool: PgPool) {
    let call = Duration::from_secs(1);
    let fixture = Fixture::with_delay(&pool, call).await;
    fixture.session("kc-1", start()).await;
    fixture.session("kc-2", start()).await;
    let due = start() + REFRESH_INTERVAL;

    // Without `SKIP LOCKED` the second worker waits for the row of the first and only then
    // takes the other session: both are renewed, but one after the other.
    let began = std::time::Instant::now();
    let (first, second) = tokio::join!(fixture.step(due), fixture.step(due));

    assert_eq!((first, second), (Step::Renewed, Step::Renewed));
    assert_eq!(fixture.refresh_calls(), 2);
    assert!(
        began.elapsed() < call * 2 - Duration::from_millis(200),
        "{:?}",
        began.elapsed()
    );
}
