//! Einstellungen des Zustelllaufs von `chronos worker` aus der Umgebung (#323).

use std::time::Duration;

use chronos_worker::DeliveryConfig;

pub const ENV_MAX_ATTEMPTS: &str = "CHRONOS_DELIVERY_MAX_ATTEMPTS";
pub const ENV_STUCK_SECS: &str = "CHRONOS_DELIVERY_STUCK_SECS";
pub const ENV_RETRY_DELAYS_SECS: &str = "CHRONOS_DELIVERY_RETRY_DELAYS_SECS";

fn positive(name: &str, value: &str) -> Result<u64, String> {
    value
        .trim()
        .parse()
        .ok()
        .filter(|number| *number > 0)
        .ok_or_else(|| format!("{name} must be a whole number greater than zero"))
}

/// Fehlermeldungen nennen die Variable, nie den Wert. `poll_interval` kommt aus
/// `CHRONOS_WORKER_POLL_MS` und wird vom Aufrufer übergeben.
pub fn from_env(
    get: impl Fn(&str) -> Option<String>,
    poll_interval: Duration,
) -> Result<DeliveryConfig, String> {
    let mut config = DeliveryConfig {
        poll_interval,
        ..DeliveryConfig::default()
    };
    if let Some(value) = get(ENV_MAX_ATTEMPTS) {
        config.max_attempts = u32::try_from(positive(ENV_MAX_ATTEMPTS, &value)?)
            .map_err(|_| format!("{ENV_MAX_ATTEMPTS} is too large"))?;
    }
    if let Some(value) = get(ENV_STUCK_SECS) {
        config.stuck_after = Duration::from_secs(positive(ENV_STUCK_SECS, &value)?);
    }
    if let Some(value) = get(ENV_RETRY_DELAYS_SECS) {
        config.retry_delays = value
            .split(',')
            .map(|part| positive(ENV_RETRY_DELAYS_SECS, part).map(Duration::from_secs))
            .collect::<Result<_, _>>()?;
    }
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(pairs: &[(&str, &str)]) -> Result<DeliveryConfig, String> {
        from_env(
            |name| {
                pairs
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| (*value).to_owned())
            },
            Duration::from_millis(250),
        )
    }

    #[test]
    fn defaults_are_five_attempts_ten_minutes_and_the_documented_delays() {
        let config = config(&[]).unwrap();

        assert_eq!(config.max_attempts, 5);
        assert_eq!(config.stuck_after, Duration::from_secs(600));
        assert_eq!(
            config.retry_delays,
            [60, 300, 1800, 7200].map(Duration::from_secs)
        );
        assert_eq!(config.poll_interval, Duration::from_millis(250));
    }

    #[test]
    fn every_value_can_be_changed_without_code() {
        let config = config(&[
            (ENV_MAX_ATTEMPTS, " 3 "),
            (ENV_STUCK_SECS, "5"),
            (ENV_RETRY_DELAYS_SECS, "1, 2"),
        ])
        .unwrap();

        assert_eq!(config.max_attempts, 3);
        assert_eq!(config.stuck_after, Duration::from_secs(5));
        assert_eq!(config.retry_delays, [1, 2].map(Duration::from_secs));
    }

    #[test]
    fn invalid_values_are_refused_without_echoing_them() {
        for (name, value) in [
            (ENV_MAX_ATTEMPTS, "0"),
            (ENV_STUCK_SECS, "soon"),
            (ENV_RETRY_DELAYS_SECS, "1,,2"),
            (ENV_RETRY_DELAYS_SECS, ""),
        ] {
            let error = config(&[(name, value)]).expect_err("refused");
            assert!(error.contains(name), "{error}");
            assert!(value.is_empty() || !error.contains(value), "{error}");
        }
    }
}
