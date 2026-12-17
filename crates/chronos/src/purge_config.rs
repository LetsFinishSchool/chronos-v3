//! Takt des Bereinigungslaufs von `chronos worker` aus der Umgebung (#193).

use std::time::Duration;

use chronos_worker::PurgeConfig;

pub const ENV_PURGE_INTERVAL_SECS: &str = "CHRONOS_PURGE_INTERVAL_SECS";

/// Fehlermeldungen nennen die Variable, nie den Wert.
pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Result<PurgeConfig, String> {
    let mut config = PurgeConfig::default();
    if let Some(value) = get(ENV_PURGE_INTERVAL_SECS) {
        config.interval = value
            .trim()
            .parse()
            .ok()
            .filter(|seconds| *seconds > 0)
            .map(Duration::from_secs)
            .ok_or_else(|| {
                format!(
                    "{ENV_PURGE_INTERVAL_SECS} must be a whole number of seconds greater than zero"
                )
            })?;
    }
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(value: Option<&str>) -> Result<PurgeConfig, String> {
        from_env(|_| value.map(str::to_owned))
    }

    #[test]
    fn default_is_one_hour() {
        assert_eq!(config(None).unwrap().interval, Duration::from_secs(3600));
    }

    #[test]
    fn interval_can_be_changed_without_code() {
        assert_eq!(
            config(Some(" 5 ")).unwrap().interval,
            Duration::from_secs(5)
        );
    }

    #[test]
    fn invalid_values_are_refused_without_echoing_them() {
        for value in ["0", "-1", "soon"] {
            let error = config(Some(value)).expect_err("refused");
            assert!(error.contains(ENV_PURGE_INTERVAL_SECS), "{error}");
            assert!(!error.contains(value), "{error}");
        }
        assert!(config(Some("")).is_err());
    }
}
