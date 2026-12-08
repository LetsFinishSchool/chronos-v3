//! Zeiten des Sitzungs-Heartbeats von `chronos worker` aus der Umgebung (#159).
//!
//! Den Identitätsdienst und die Sitzungsschlüssel liest `auth_config`, wie bei `serve`.

use std::time::Duration;

use chronos_worker::HeartbeatConfig;

pub const ENV_HEARTBEAT_INTERVAL_SECS: &str = "CHRONOS_HEARTBEAT_INTERVAL_SECS";
/// Waits after the first, second, ... failed attempt, comma separated, in seconds.
pub const ENV_HEARTBEAT_RETRY_SECS: &str = "CHRONOS_HEARTBEAT_RETRY_SECS";
pub const ENV_HEARTBEAT_LATE_RETRY_SECS: &str = "CHRONOS_HEARTBEAT_LATE_RETRY_SECS";

/// Fehlermeldungen nennen die Variable, nie den Wert.
pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Result<HeartbeatConfig, String> {
    let mut heartbeat = HeartbeatConfig::default();
    if let Some(value) = get(ENV_HEARTBEAT_INTERVAL_SECS) {
        heartbeat.refresh_interval = seconds(ENV_HEARTBEAT_INTERVAL_SECS, &value)?;
    }
    if let Some(value) = get(ENV_HEARTBEAT_RETRY_SECS) {
        heartbeat.retry_delays = value
            .split(',')
            .filter(|part| !part.trim().is_empty())
            .map(|part| seconds(ENV_HEARTBEAT_RETRY_SECS, part))
            .collect::<Result<_, _>>()?;
    }
    if let Some(value) = get(ENV_HEARTBEAT_LATE_RETRY_SECS) {
        heartbeat.late_retry_delay = seconds(ENV_HEARTBEAT_LATE_RETRY_SECS, &value)?;
    }
    Ok(heartbeat)
}

fn seconds(name: &str, value: &str) -> Result<Duration, String> {
    value
        .trim()
        .parse()
        .ok()
        .filter(|seconds| *seconds > 0)
        .map(Duration::from_secs)
        .ok_or_else(|| format!("{name} must be a whole number of seconds greater than zero"))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn config(env: &[(&str, &str)]) -> Result<HeartbeatConfig, String> {
        let env: HashMap<_, _> = env.iter().copied().collect();
        from_env(|name| env.get(name).map(|value| (*value).to_owned()))
    }

    #[test]
    fn defaults_are_six_hours_and_the_retry_schedule_of_adr_008() {
        let heartbeat = config(&[]).unwrap();
        let minutes = |count: u64| Duration::from_secs(count * 60);
        assert_eq!(heartbeat.refresh_interval, Duration::from_secs(6 * 3600));
        assert_eq!(
            heartbeat.retry_delays,
            [minutes(5), minutes(15), minutes(30)]
        );
        assert_eq!(heartbeat.late_retry_delay, minutes(60));
    }

    #[test]
    fn intervals_can_be_changed_without_code() {
        let heartbeat = config(&[
            (ENV_HEARTBEAT_INTERVAL_SECS, "900"),
            (ENV_HEARTBEAT_RETRY_SECS, "10, 20"),
            (ENV_HEARTBEAT_LATE_RETRY_SECS, "120"),
        ])
        .unwrap();
        assert_eq!(heartbeat.refresh_interval, Duration::from_secs(900));
        assert_eq!(
            heartbeat.retry_delays,
            [Duration::from_secs(10), Duration::from_secs(20)]
        );
        assert_eq!(heartbeat.late_retry_delay, Duration::from_secs(120));
    }

    #[test]
    fn invalid_values_are_refused_without_echoing_them() {
        for (name, value) in [
            (ENV_HEARTBEAT_INTERVAL_SECS, "0"),
            (ENV_HEARTBEAT_INTERVAL_SECS, "soon"),
            (ENV_HEARTBEAT_RETRY_SECS, "5,x"),
            (ENV_HEARTBEAT_LATE_RETRY_SECS, "-1"),
        ] {
            let error = config(&[(name, value)]).expect_err("refused");
            assert!(error.contains(name), "{error}");
            assert!(!error.contains(value), "{error}");
        }
    }
}
