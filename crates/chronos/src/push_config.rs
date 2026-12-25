//! Push-Kanal von `chronos worker` aus der Umgebung (#326).
//!
//! Den öffentlichen Schlüssel liest `instance_config` für `serve`; er wird nicht aus dem
//! privaten abgeleitet, sondern getrennt gesetzt (Helm: `push.publicKey`).

use chronos_channels::{PushChannel, VapidKey};
use chronos_core::costs::CostSink;

const ENV_VAPID_PRIVATE_KEY: &str = "CHRONOS_VAPID_PRIVATE_KEY";
const ENV_VAPID_SUBJECT: &str = "CHRONOS_VAPID_SUBJECT";

/// Ohne privaten Schlüssel gibt es keinen Push-Kanal (`Ok(None)`, der Aufrufer warnt). Ein
/// gesetzter, aber ungültiger Schlüssel oder Kontakt verhindert den Start; die Meldung nennt
/// die Variable, nie den Wert. Leer zählt wie nicht gesetzt.
pub(crate) fn load<S: CostSink>(
    get: impl Fn(&str) -> Option<String>,
    costs: S,
) -> Result<Option<PushChannel<S>>, String> {
    let non_empty = |name: &str| get(name).filter(|value| !value.trim().is_empty());
    let Some(key) = non_empty(ENV_VAPID_PRIVATE_KEY) else {
        return Ok(None);
    };
    let subject = non_empty(ENV_VAPID_SUBJECT).ok_or_else(|| {
        format!("{ENV_VAPID_SUBJECT} is missing (needed with {ENV_VAPID_PRIVATE_KEY})")
    })?;
    let key = VapidKey::from_base64url(&key)
        .map_err(|error| format!("{ENV_VAPID_PRIVATE_KEY}: {error}"))?;
    PushChannel::new(key, &subject, costs)
        .map(Some)
        .map_err(|error| format!("{ENV_VAPID_SUBJECT}: {error}"))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use chronos_core::costs::NoopCostSink;

    use super::*;

    /// Beispielschlüssel aus der Dokumentation von `web-push-native`; kein Geheimnis.
    const KEY: &str = "RS0WdYWWo1HajXg3NZR1olzCf31i-ZBGDkFyCs7j1jw";
    const SUBJECT: &str = "mailto:ops@example.org";

    fn load_from(env: &[(&str, &str)]) -> Result<Option<PushChannel<NoopCostSink>>, String> {
        let env: HashMap<_, _> = env.iter().copied().collect();
        load(
            |name| env.get(name).map(|value| (*value).to_owned()),
            NoopCostSink,
        )
    }

    #[test]
    fn without_a_private_key_there_is_no_channel() {
        assert!(load_from(&[]).unwrap().is_none());
        assert!(
            load_from(&[("CHRONOS_VAPID_SUBJECT", SUBJECT)])
                .unwrap()
                .is_none()
        );
        assert!(
            load_from(&[("CHRONOS_VAPID_PRIVATE_KEY", " ")])
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn key_and_subject_give_a_channel() {
        let env = [
            ("CHRONOS_VAPID_PRIVATE_KEY", KEY),
            ("CHRONOS_VAPID_SUBJECT", SUBJECT),
        ];
        assert!(load_from(&env).unwrap().is_some());
    }

    #[test]
    fn a_key_without_a_subject_is_an_error_naming_the_variable() {
        let error = load_from(&[("CHRONOS_VAPID_PRIVATE_KEY", KEY)]).unwrap_err();
        assert!(error.starts_with("CHRONOS_VAPID_SUBJECT"), "{error}");
    }

    #[test]
    fn a_key_of_the_wrong_length_stops_the_start_without_leaking_it() {
        for bad in [
            "AAAA",
            "RS0WdYWWo1HajXg3NZR1olzCf31i-ZBGDkFyCs7j1jwAAAA",
            "***",
        ] {
            let env = [
                ("CHRONOS_VAPID_PRIVATE_KEY", bad),
                ("CHRONOS_VAPID_SUBJECT", SUBJECT),
            ];
            let error = load_from(&env).unwrap_err();
            assert!(error.starts_with("CHRONOS_VAPID_PRIVATE_KEY"), "{error}");
            assert!(!error.contains(bad), "{error}");
        }
    }

    #[test]
    fn a_subject_that_is_not_mailto_or_https_is_an_error() {
        let env = [
            ("CHRONOS_VAPID_PRIVATE_KEY", KEY),
            ("CHRONOS_VAPID_SUBJECT", "ops@example.org"),
        ];
        let error = load_from(&env).unwrap_err();
        assert!(error.starts_with("CHRONOS_VAPID_SUBJECT"), "{error}");
    }
}
