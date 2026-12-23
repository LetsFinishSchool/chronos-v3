//! Heartbeat: renews the refresh token of every active session at the identity service
//! (ADR-008 section 1, #159).
//!
//! The clock is a parameter everywhere, so tests move time instead of waiting.

use std::time::{Duration, SystemTime};

use chronos_adapters::identity::{IdentityProvider, RefreshError, Refreshed, Secret};
use chronos_core::session::{DEFAULT_OPERATOR_ROLE, REFRESH_INTERVAL, SessionError, SessionStore};
use tokio::time::{sleep, timeout};
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};

/// Fixed field value of the log entry the operator's monitoring matches on.
pub const ALARM_FIELD_VALUE: &str = "oidc_heartbeat_failing";

pub trait Clock: Send + Sync {
    fn now(&self) -> SystemTime;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

#[derive(Clone, Debug)]
pub struct HeartbeatConfig {
    pub refresh_interval: Duration,
    /// Waits after the first, second, ... failed attempt of a series.
    pub retry_delays: Vec<Duration>,
    /// Wait after every failure once `retry_delays` is used up.
    pub late_retry_delay: Duration,
    pub poll_interval: Duration,
    /// Upper bound for one call to the identity service. The row lock of the session is held
    /// during the call.
    pub refresh_timeout: Duration,
    /// On shutdown, a running call may finish within this time: a refresh token that the
    /// identity service has already rotated but we did not store would end the session at the
    /// next attempt.
    pub shutdown_grace: Duration,
    pub alarm_after: Duration,
    pub alarm_interval: Duration,
    /// Role in the ID token that makes a session an operator session. A renewal that brings
    /// roles sets the flag again, so a revoked role ends the operator rights.
    pub operator_role: String,
}

impl Default for HeartbeatConfig {
    fn default() -> Self {
        const MINUTE: Duration = Duration::from_secs(60);
        Self {
            refresh_interval: REFRESH_INTERVAL,
            retry_delays: vec![5 * MINUTE, 15 * MINUTE, 30 * MINUTE],
            late_retry_delay: 60 * MINUTE,
            poll_interval: Duration::from_secs(10),
            refresh_timeout: Duration::from_secs(30),
            shutdown_grace: Duration::from_secs(5),
            alarm_after: 60 * MINUTE,
            alarm_interval: 60 * MINUTE,
            operator_role: DEFAULT_OPERATOR_ROLE.to_owned(),
        }
    }
}

impl HeartbeatConfig {
    /// Wait until the next attempt after a failed one. `failing_for` is the time since the
    /// first failure of the series (zero for the first failure).
    ///
    /// The step is derived from the time, not from a stored counter: the attempts of a series
    /// lie at the sums of the delays, and each attempt happens at or after its planned time.
    pub fn retry_delay(&self, failing_for: Duration) -> Duration {
        let mut planned_attempt = Duration::ZERO;
        for delay in &self.retry_delays {
            planned_attempt += *delay;
            if failing_for < planned_attempt {
                return *delay;
            }
        }
        self.late_retry_delay
    }
}

/// Result of one [`refresh_next`] call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Idle,
    Renewed,
    /// The identity service refused the refresh token; the session was ended.
    Ended,
    /// The refresh token could not be decrypted; the session was ended without a call.
    Discarded,
    /// The identity service did not answer; the next attempt is planned.
    Retrying,
    /// Shutdown during the call; the session stays as it was.
    Interrupted,
}

/// Renews the session whose renewal is due first, if there is one.
pub async fn refresh_next<I: IdentityProvider>(
    store: &SessionStore,
    identity: &I,
    config: &HeartbeatConfig,
    now: SystemTime,
    shutdown: &CancellationToken,
) -> Result<Step, SessionError> {
    let Some(mut claim) = store.claim_due_for_refresh(now).await? else {
        return Ok(Step::Idle);
    };
    let refresh_token = match claim.refresh_token() {
        Ok(token) => Secret::new(token),
        Err(source) => {
            warn!(error = %source, "refresh token of a session is unreadable, ending the session");
            claim.end().await?;
            return Ok(Step::Discarded);
        }
    };
    let Some(result) = call_refresh(identity, &refresh_token, config, shutdown).await else {
        return Ok(Step::Interrupted);
    };
    match result {
        Ok(refreshed) => {
            if let Some(roles) = &refreshed.roles {
                claim
                    .set_operator(roles.contains(&config.operator_role))
                    .await?;
            }
            claim
                .store_refreshed(
                    refreshed.refresh_token.expose(),
                    refreshed.id_token.as_ref().map(Secret::expose),
                    now + config.refresh_interval,
                )
                .await
                .inspect_err(|_| {
                    error!("rotated refresh token could not be stored, the session will end at the next attempt");
                })?;
            Ok(Step::Renewed)
        }
        Err(reason @ (RefreshError::Rejected | RefreshError::Reused)) => {
            warn!(%reason, "identity service ended the session, ending it here, too");
            claim.end().await?;
            Ok(Step::Ended)
        }
        Err(RefreshError::Unavailable) => {
            let failing_for = claim
                .refresh_failed_since()
                .and_then(|since| now.duration_since(since).ok())
                .unwrap_or_default();
            let delay = config.retry_delay(failing_for);
            claim.mark_failed(now, now + delay).await?;
            warn!(
                retry_in_secs = delay.as_secs(),
                "refresh failed, the session stays and the attempt is repeated"
            );
            Ok(Step::Retrying)
        }
    }
}

/// `None` if the shutdown interrupted the call.
async fn call_refresh<I: IdentityProvider>(
    identity: &I,
    refresh_token: &Secret,
    config: &HeartbeatConfig,
    shutdown: &CancellationToken,
) -> Option<Result<Refreshed, RefreshError>> {
    let call = timeout(config.refresh_timeout, identity.refresh(refresh_token));
    tokio::pin!(call);
    let finished = tokio::select! {
        outcome = &mut call => Some(outcome),
        () = shutdown.cancelled() => None,
    };
    let outcome = match finished {
        Some(outcome) => outcome,
        None => timeout(config.shutdown_grace, call).await.ok()?,
    };
    Some(outcome.unwrap_or(Err(RefreshError::Unavailable)))
}

/// Remembers how long no renewal has succeeded, to log the alarm at most once per interval.
#[derive(Debug, Default)]
struct AlarmTracker {
    failing_since: Option<SystemTime>,
    last_failure: Option<SystemTime>,
    last_alarm: Option<SystemTime>,
}

impl AlarmTracker {
    /// The identity service answered (renewed or refused): it is not down.
    fn record_reachable(&mut self) {
        *self = Self::default();
    }

    fn record_failure(&mut self, now: SystemTime) {
        self.failing_since.get_or_insert(now);
        self.last_failure = Some(now);
    }

    /// Returns how long the failure has lasted if the alarm is due now. Checked by the clock,
    /// not after an attempt: the attempts of a series (0, 5, 20, 50, 110 minutes) do not fall
    /// on the hour.
    ///
    /// A failing session is attempted at least every `late_retry_delay`. If the last failure
    /// is much older, the sessions that failed are gone (logged out, expired) and the series
    /// is over, so a later single failure does not inherit its age.
    fn alarm_due(&mut self, now: SystemTime, config: &HeartbeatConfig) -> Option<Duration> {
        let since = self.failing_since?;
        let silent_for = now.duration_since(self.last_failure?).unwrap_or_default();
        if silent_for > 2 * config.late_retry_delay {
            *self = Self::default();
            return None;
        }
        let failing_for = now.duration_since(since).unwrap_or_default();
        let repeated_too_soon = self.last_alarm.is_some_and(|last| {
            now.duration_since(last).unwrap_or_default() < config.alarm_interval
        });
        if failing_for < config.alarm_after || repeated_too_soon {
            return None;
        }
        self.last_alarm = Some(now);
        Some(failing_for)
    }
}

/// Renews due sessions one after the other until `shutdown` is triggered. Several workers may
/// run this at the same time: the store hands each session to one of them.
pub async fn run_heartbeat<I: IdentityProvider, C: Clock>(
    store: &SessionStore,
    identity: &I,
    clock: &C,
    config: &HeartbeatConfig,
    shutdown: CancellationToken,
) {
    info!(
        refresh_interval_secs = config.refresh_interval.as_secs(),
        "heartbeat started"
    );
    let mut alarm = AlarmTracker::default();
    while !shutdown.is_cancelled() {
        let now = clock.now();
        let pause = match refresh_next(store, identity, config, now, &shutdown).await {
            Ok(Step::Renewed | Step::Ended) => {
                alarm.record_reachable();
                false
            }
            Ok(Step::Discarded) => false,
            Ok(Step::Retrying) => {
                alarm.record_failure(now);
                false
            }
            Ok(Step::Interrupted) => break,
            Ok(Step::Idle) => true,
            Err(source) => {
                error!(error = %source, "heartbeat step failed");
                true
            }
        };
        if let Some(failing_for) = alarm.alarm_due(now, config) {
            error!(
                alarm = ALARM_FIELD_VALUE,
                failing_for_secs = failing_for.as_secs(),
                "no session heartbeat has succeeded for the alarm period",
            );
        }
        if pause {
            wait(config.poll_interval, &shutdown).await;
        }
    }
    info!("heartbeat stopped");
}

async fn wait(duration: Duration, shutdown: &CancellationToken) {
    tokio::select! {
        () = shutdown.cancelled() => {}
        () = sleep(duration) => {}
    }
}

#[cfg(test)]
mod tests {
    use std::time::UNIX_EPOCH;

    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    fn minutes(count: u64) -> Duration {
        Duration::from_secs(count * 60)
    }

    #[test]
    fn retries_after_5_15_and_30_minutes_then_hourly() {
        let config = HeartbeatConfig::default();
        // Failed attempts at 0, 5, 20, 50, 110 and 170 minutes after the first failure.
        let attempts = [0, 5, 20, 50, 110, 170];
        let delays: Vec<_> = attempts
            .iter()
            .map(|count| config.retry_delay(minutes(*count)))
            .collect();
        assert_eq!(delays, [5, 15, 30, 60, 60, 60].map(minutes));
    }

    #[test]
    fn a_late_attempt_still_continues_at_the_right_step() {
        let config = HeartbeatConfig::default();
        assert_eq!(
            config.retry_delay(5 * MINUTE + Duration::from_secs(40)),
            15 * MINUTE
        );
        assert_eq!(
            config.retry_delay(20 * MINUTE + Duration::from_secs(40)),
            30 * MINUTE
        );
        assert_eq!(
            config.retry_delay(50 * MINUTE + Duration::from_secs(40)),
            60 * MINUTE
        );
    }

    fn at(count: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(1_800_000_000) + minutes(count)
    }

    #[test]
    fn alarm_is_due_an_hour_after_the_first_failure_and_then_once_per_hour() {
        let config = HeartbeatConfig::default();
        let mut tracker = AlarmTracker::default();
        for attempt in [0, 5, 20, 50] {
            tracker.record_failure(at(attempt));
            assert!(tracker.alarm_due(at(attempt), &config).is_none());
        }
        // No attempt falls on the hour (the next one is at 110), the alarm does not wait for it.
        assert!(tracker.alarm_due(at(59), &config).is_none());
        assert_eq!(tracker.alarm_due(at(60), &config), Some(60 * MINUTE));
        assert!(tracker.alarm_due(at(61), &config).is_none());
        tracker.record_failure(at(110));
        assert!(tracker.alarm_due(at(110), &config).is_none());
        assert!(tracker.alarm_due(at(119), &config).is_none());
        assert_eq!(tracker.alarm_due(at(120), &config), Some(120 * MINUTE));
    }

    #[test]
    fn a_success_ends_the_alarm_and_a_new_failure_starts_the_hour_again() {
        let config = HeartbeatConfig::default();
        let mut tracker = AlarmTracker::default();
        tracker.record_failure(at(0));
        assert!(tracker.alarm_due(at(60), &config).is_some());
        tracker.record_reachable();
        assert!(tracker.alarm_due(at(65), &config).is_none());
        tracker.record_failure(at(70));
        assert!(tracker.alarm_due(at(129), &config).is_none());
        assert!(tracker.alarm_due(at(130), &config).is_some());
    }

    #[test]
    fn a_series_nobody_attempts_any_more_expires_instead_of_alarming_later() {
        let config = HeartbeatConfig::default();
        let mut tracker = AlarmTracker::default();
        tracker.record_failure(at(0));
        assert!(tracker.alarm_due(at(60), &config).is_some());
        // The failing session was logged out; weeks later a single failure is not an outage.
        assert!(tracker.alarm_due(at(300), &config).is_none());
        tracker.record_failure(at(305));
        assert!(tracker.alarm_due(at(305), &config).is_none());
        assert!(tracker.alarm_due(at(364), &config).is_none());
        assert!(tracker.alarm_due(at(365), &config).is_some());
    }
}
