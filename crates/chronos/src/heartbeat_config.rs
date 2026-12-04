//! Configuration of the session heartbeat of `chronos worker` from the environment (#159).
//!
//! Error messages name the variable, never its value: it may be a key or a secret.

use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chronos_adapters::identity::{OidcConfig, Secret};
use chronos_core::session::{KEY_LEN, SessionKeys};
use chronos_worker::HeartbeatConfig;

pub const ENV_OIDC_ISSUER: &str = "CHRONOS_OIDC_ISSUER";
pub const ENV_OIDC_CLIENT_ID: &str = "CHRONOS_OIDC_CLIENT_ID";
pub const ENV_OIDC_CLIENT_SECRET: &str = "CHRONOS_OIDC_CLIENT_SECRET";
/// `id=base64key` pairs separated by commas, each key 32 bytes.
pub const ENV_SESSION_KEYS: &str = "CHRONOS_SESSION_KEYS";
/// Which of the `CHRONOS_SESSION_KEYS` encrypts new refresh tokens.
pub const ENV_SESSION_KEY_CURRENT: &str = "CHRONOS_SESSION_KEY_CURRENT";
pub const ENV_HEARTBEAT_INTERVAL_SECS: &str = "CHRONOS_HEARTBEAT_INTERVAL_SECS";
/// Waits after the first, second, ... failed attempt, comma separated, in seconds.
pub const ENV_HEARTBEAT_RETRY_SECS: &str = "CHRONOS_HEARTBEAT_RETRY_SECS";
pub const ENV_HEARTBEAT_LATE_RETRY_SECS: &str = "CHRONOS_HEARTBEAT_LATE_RETRY_SECS";

pub struct HeartbeatSetup {
    pub oidc: OidcConfig,
    pub keys: SessionKeys,
    pub heartbeat: HeartbeatConfig,
}

/// `None` if no identity service is configured at all: then there are no sessions to renew.
pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Result<Option<HeartbeatSetup>, String> {
    let identity_vars = [
        ENV_OIDC_ISSUER,
        ENV_OIDC_CLIENT_ID,
        ENV_OIDC_CLIENT_SECRET,
        ENV_SESSION_KEYS,
        ENV_SESSION_KEY_CURRENT,
    ];
    if identity_vars.iter().all(|name| get(name).is_none()) {
        return Ok(None);
    }
    let required = |name: &str| get(name).ok_or_else(|| format!("{name} is missing"));

    let mut oidc = OidcConfig::new(required(ENV_OIDC_ISSUER)?, required(ENV_OIDC_CLIENT_ID)?);
    oidc.client_secret = get(ENV_OIDC_CLIENT_SECRET).map(Secret::new);
    let keys = session_keys(
        &required(ENV_SESSION_KEYS)?,
        &required(ENV_SESSION_KEY_CURRENT)?,
    )?;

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
    Ok(Some(HeartbeatSetup {
        oidc,
        keys,
        heartbeat,
    }))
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

fn session_keys(keys: &str, current: &str) -> Result<SessionKeys, String> {
    let malformed = || format!("{ENV_SESSION_KEYS} must be `id=base64key` pairs of 32-byte keys");
    let mut parsed = Vec::new();
    for pair in keys
        .split(',')
        .map(str::trim)
        .filter(|pair| !pair.is_empty())
    {
        let (id, encoded) = pair.split_once('=').ok_or_else(malformed)?;
        let key: [u8; KEY_LEN] = STANDARD
            .decode(encoded.trim())
            .ok()
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or_else(malformed)?;
        if id.is_empty() || parsed.iter().any(|(known, _)| known == id) {
            return Err(malformed());
        }
        parsed.push((id.to_owned(), key));
    }
    SessionKeys::new(current, parsed).map_err(|error| format!("{ENV_SESSION_KEY_CURRENT}: {error}"))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const KEY_A: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
    const KEY_B: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";

    fn setup(extra: &[(&str, &str)]) -> Result<Option<HeartbeatSetup>, String> {
        let mut env: HashMap<String, String> = [
            (ENV_OIDC_ISSUER, "https://id.example/realms/chronos"),
            (ENV_OIDC_CLIENT_ID, "chronos"),
            (ENV_SESSION_KEYS, &format!("k1={KEY_A}")),
            (ENV_SESSION_KEY_CURRENT, "k1"),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
        env.extend(
            extra
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned())),
        );
        from_env(|name| env.get(name).cloned())
    }

    fn error_of(extra: &[(&str, &str)]) -> String {
        setup(extra).err().expect("the configuration is refused")
    }

    #[test]
    fn without_any_identity_setting_there_is_no_heartbeat() {
        assert!(from_env(|_| None).unwrap().is_none());
    }

    #[test]
    fn defaults_are_six_hours_and_the_retry_schedule_of_adr_008() {
        let heartbeat = setup(&[]).unwrap().unwrap().heartbeat;
        let defaults = HeartbeatConfig::default();
        assert_eq!(heartbeat.refresh_interval, Duration::from_secs(6 * 3600));
        assert_eq!(heartbeat.retry_delays, defaults.retry_delays);
        assert_eq!(heartbeat.late_retry_delay, Duration::from_secs(3600));
    }

    #[test]
    fn intervals_can_be_changed_without_code() {
        let heartbeat = setup(&[
            (ENV_HEARTBEAT_INTERVAL_SECS, "900"),
            (ENV_HEARTBEAT_RETRY_SECS, "10, 20"),
            (ENV_HEARTBEAT_LATE_RETRY_SECS, "120"),
        ])
        .unwrap()
        .unwrap()
        .heartbeat;
        assert_eq!(heartbeat.refresh_interval, Duration::from_secs(900));
        assert_eq!(
            heartbeat.retry_delays,
            [Duration::from_secs(10), Duration::from_secs(20)]
        );
        assert_eq!(heartbeat.late_retry_delay, Duration::from_secs(120));
    }

    #[test]
    fn identity_settings_are_read_including_the_optional_secret() {
        let with_secret = setup(&[(ENV_OIDC_CLIENT_SECRET, "s3cret")])
            .unwrap()
            .unwrap();
        assert_eq!(with_secret.oidc.client_id, "chronos");
        assert_eq!(with_secret.oidc.client_secret.unwrap().expose(), "s3cret");
        assert!(setup(&[]).unwrap().unwrap().oidc.client_secret.is_none());
    }

    #[test]
    fn several_keys_with_a_current_one_are_accepted() {
        let keys = format!("k1={KEY_A}, k2={KEY_B}");
        assert!(setup(&[(ENV_SESSION_KEYS, &keys), (ENV_SESSION_KEY_CURRENT, "k2")]).is_ok());
    }

    #[test]
    fn a_partial_setup_is_refused() {
        let missing = |name: &str| {
            let env: HashMap<&str, &str> = [
                (ENV_OIDC_ISSUER, "https://id.example"),
                (ENV_OIDC_CLIENT_ID, "chronos"),
                (ENV_SESSION_KEYS, KEY_A),
                (ENV_SESSION_KEY_CURRENT, "k1"),
            ]
            .into_iter()
            .filter(|(key, _)| *key != name)
            .collect();
            from_env(|key| env.get(key).map(|value| (*value).to_owned()))
                .err()
                .expect("refused")
        };
        for name in [ENV_OIDC_ISSUER, ENV_OIDC_CLIENT_ID, ENV_SESSION_KEY_CURRENT] {
            assert!(missing(name).contains(name), "{name}");
        }
    }

    #[test]
    fn a_lone_secret_or_key_id_is_a_partial_setup_not_a_disabled_heartbeat() {
        for name in [ENV_OIDC_CLIENT_SECRET, ENV_SESSION_KEY_CURRENT] {
            let error = from_env(|key| (key == name).then(|| "x".to_owned()))
                .err()
                .expect("refused");
            assert!(error.contains("is missing"), "{error}");
        }
    }

    #[test]
    fn invalid_values_are_refused_without_echoing_them() {
        for (name, value) in [
            (ENV_HEARTBEAT_INTERVAL_SECS, "0"),
            (ENV_HEARTBEAT_INTERVAL_SECS, "soon"),
            (ENV_HEARTBEAT_RETRY_SECS, "5,x"),
            (ENV_HEARTBEAT_LATE_RETRY_SECS, "-1"),
        ] {
            let error = error_of(&[(name, value)]);
            assert!(error.contains(name), "{error}");
            assert!(!error.contains(value), "{error}");
        }
    }

    #[test]
    fn broken_keys_are_refused_and_never_printed() {
        let short = "AAAA";
        for keys in [
            "k1".to_owned(),
            format!("={KEY_A}"),
            format!("k1={short}"),
            format!("k1={KEY_A},k1={KEY_B}"),
            "k1=not base64!".to_owned(),
        ] {
            let error = error_of(&[(ENV_SESSION_KEYS, &keys)]);
            assert!(error.contains(ENV_SESSION_KEYS), "{error}");
            assert!(!error.contains(KEY_A) && !error.contains(short), "{error}");
        }
        let error = error_of(&[(ENV_SESSION_KEY_CURRENT, "unknown")]);
        assert!(error.contains("unknown"), "{error}");
    }
}
