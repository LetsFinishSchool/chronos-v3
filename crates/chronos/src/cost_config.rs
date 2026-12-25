//! Tarife der kostenverursachenden Kanäle von `chronos worker` aus der Umgebung (#504).

use chronos_core::costs::Tariffs;

pub const ENV_TARIFFS: &str = "CHRONOS_COST_TARIFFS";

/// Form `smtp/email=0,web-push/push=0` in Mikro-Euro. Nicht gesetzt oder leer: keine Einträge, es
/// wird mit Betrag 0 gebucht. Die Fehlermeldung nennt die Variable, nie den Wert.
pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Result<Tariffs, String> {
    get(ENV_TARIFFS)
        .unwrap_or_default()
        .parse()
        .map_err(|error| format!("{ENV_TARIFFS}: {error}"))
}

#[cfg(test)]
mod tests {
    use chronos_core::costs::MicroEur;

    use super::*;

    fn load(value: Option<&str>) -> Result<Tariffs, String> {
        from_env(|name| {
            assert_eq!(name, ENV_TARIFFS);
            value.map(str::to_owned)
        })
    }

    #[test]
    fn without_the_variable_everything_is_free() {
        assert_eq!(load(None).unwrap(), Tariffs::default());
        assert_eq!(load(Some("  ")).unwrap(), Tariffs::default());
    }

    #[test]
    fn the_variable_sets_a_price_per_provider_and_unit() {
        let tariffs = load(Some("smtp/email=1000")).unwrap();
        assert_eq!(tariffs.price("smtp", "email"), MicroEur::new(1000).unwrap());
        assert_eq!(tariffs.price("web-push", "push"), MicroEur::ZERO);
    }

    #[test]
    fn an_invalid_value_names_the_variable_and_not_the_value() {
        let error = load(Some("smtp/email=teuer")).unwrap_err();
        assert!(error.starts_with(ENV_TARIFFS), "{error}");
        assert!(!error.contains("teuer"), "{error}");
    }
}
