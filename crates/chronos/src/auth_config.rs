//! Konfiguration der Anmeldung aus der Umgebung beim Start von `serve` (#158).
//!
//! Keine Fehlermeldung nennt einen Wert, nur Namen der Variablen und Stellen.

use std::io;

use chronos_adapters::identity::{OidcClient, OidcConfig, Secret};
use chronos_core::Environment;
use chronos_core::session::{SessionKeys, SessionStore};
use chronos_web::Auth;
use sqlx::PgPool;

const ENV_PUBLIC_URL: &str = "CHRONOS_PUBLIC_URL";
const ENV_ISSUER: &str = "CHRONOS_OIDC_ISSUER";
const ENV_CLIENT_ID: &str = "CHRONOS_OIDC_CLIENT_ID";
const ENV_CLIENT_SECRET: &str = "CHRONOS_OIDC_CLIENT_SECRET";
const ENV_CLIENT_SECRET_FILE: &str = "CHRONOS_OIDC_CLIENT_SECRET_FILE";
const ENV_SESSION_KEYS: &str = "CHRONOS_SESSION_KEYS";

/// Woher die Werte kommen; Tests setzen eigene Quellen statt der Prozessumgebung.
pub(crate) struct Sources<'a> {
    pub variable: &'a dyn Fn(&str) -> Option<String>,
    pub file: &'a dyn Fn(&str) -> io::Result<String>,
}

pub(crate) struct AuthSettings {
    public_url: String,
    issuer: String,
    client_id: String,
    client_secret: Secret,
    session_keys: SessionKeys,
}

/// Produktion verlangt die ganze Konfiguration. Sonst darf sie ganz fehlen (Testmodus, dann gibt
/// es keine Anmeldung); eine halbe Konfiguration ist immer ein Fehler.
pub(crate) fn load(
    environment: Environment,
    sources: &Sources<'_>,
) -> Result<Option<AuthSettings>, String> {
    let public_url = (sources.variable)(ENV_PUBLIC_URL);
    let issuer = (sources.variable)(ENV_ISSUER);
    let client_id = (sources.variable)(ENV_CLIENT_ID);
    let secret_variable = (sources.variable)(ENV_CLIENT_SECRET);
    let secret_file = (sources.variable)(ENV_CLIENT_SECRET_FILE);
    let session_keys = (sources.variable)(ENV_SESSION_KEYS);

    let nothing_configured = [
        &public_url,
        &issuer,
        &client_id,
        &secret_variable,
        &secret_file,
        &session_keys,
    ]
    .iter()
    .all(|value| value.is_none());
    if nothing_configured && environment.allows_test_principal() {
        return Ok(None);
    }

    let public_url = required(ENV_PUBLIC_URL, public_url)?;
    let issuer = required(ENV_ISSUER, issuer)?;
    let client_id = required(ENV_CLIENT_ID, client_id)?;
    let client_secret = match (secret_variable, secret_file) {
        (Some(_), Some(_)) => {
            return Err(format!(
                "set only one of {ENV_CLIENT_SECRET} and {ENV_CLIENT_SECRET_FILE}"
            ));
        }
        (Some(value), None) => required(ENV_CLIENT_SECRET, Some(value))?,
        (None, Some(path)) => {
            let content = (sources.file)(&path).map_err(|error| {
                format!("cannot read {ENV_CLIENT_SECRET_FILE}: {}", error.kind())
            })?;
            required(
                ENV_CLIENT_SECRET_FILE,
                Some(content.trim_end_matches(['\r', '\n']).to_owned()),
            )?
        }
        (None, None) => {
            return Err(format!(
                "environment variable {ENV_CLIENT_SECRET} (or {ENV_CLIENT_SECRET_FILE}) is missing"
            ));
        }
    };
    let session_keys = SessionKeys::from_spec(&required(ENV_SESSION_KEYS, session_keys)?)
        .map_err(|error| format!("{ENV_SESSION_KEYS}: {error}"))?;

    Ok(Some(AuthSettings {
        public_url,
        issuer,
        client_id,
        client_secret: Secret::new(client_secret),
        session_keys,
    }))
}

fn required(name: &str, value: Option<String>) -> Result<String, String> {
    match value {
        None => Err(format!("environment variable {name} is missing")),
        Some(value) if value.trim().is_empty() => Err(format!("{name} must not be empty")),
        Some(value) => Ok(value),
    }
}

/// Der Identitätsdienst wird erst bei der ersten Anmeldung abgefragt: Ist er beim Start nicht
/// erreichbar, läuft `serve` trotzdem (ADR-008, Keycloak-Ausfall meldet niemanden ab).
pub(crate) fn build(settings: AuthSettings, pool: PgPool) -> Result<Auth, String> {
    let mut oidc = OidcConfig::new(settings.issuer, settings.client_id);
    oidc.client_secret = Some(settings.client_secret);
    let client = OidcClient::new(oidc).map_err(|error| format!("{ENV_ISSUER}: {error}"))?;
    let sessions = SessionStore::new(pool, settings.session_keys.clone());
    Auth::new(
        &settings.public_url,
        client,
        sessions,
        settings.session_keys,
    )
    .map_err(|error| format!("{ENV_PUBLIC_URL}: {error}"))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;

    use super::*;

    const SECRET: &str = "very-secret-client-secret";

    fn valid() -> BTreeMap<&'static str, String> {
        BTreeMap::from([
            (ENV_PUBLIC_URL, "https://chronos.example".to_owned()),
            (ENV_ISSUER, "https://id.example/realms/chronos".to_owned()),
            (ENV_CLIENT_ID, "chronos".to_owned()),
            (ENV_CLIENT_SECRET, SECRET.to_owned()),
            (ENV_SESSION_KEYS, format!("k1:{}", STANDARD.encode([9; 32]))),
        ])
    }

    fn run(
        environment: Environment,
        variables: &BTreeMap<&'static str, String>,
        file: Option<&str>,
    ) -> Result<Option<AuthSettings>, String> {
        let file = file.map(str::to_owned);
        load(
            environment,
            &Sources {
                variable: &|name| variables.get(name).cloned(),
                file: &|_| {
                    file.clone()
                        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
                },
            },
        )
    }

    #[test]
    fn complete_configuration_loads_in_every_environment() {
        for environment in [
            Environment::Production,
            Environment::Test,
            Environment::Development,
        ] {
            assert!(run(environment, &valid(), None).unwrap().is_some());
        }
    }

    #[test]
    fn nothing_configured_is_fine_outside_production_only() {
        let none = BTreeMap::new();
        assert!(run(Environment::Test, &none, None).unwrap().is_none());
        assert!(
            run(Environment::Development, &none, None)
                .unwrap()
                .is_none()
        );
        let error = run(Environment::Production, &none, None).err().unwrap();
        assert!(error.contains(ENV_PUBLIC_URL), "{error}");
    }

    #[test]
    fn a_partial_configuration_is_an_error_even_outside_production() {
        for missing in [
            ENV_PUBLIC_URL,
            ENV_ISSUER,
            ENV_CLIENT_ID,
            ENV_CLIENT_SECRET,
            ENV_SESSION_KEYS,
        ] {
            let mut variables = valid();
            variables.remove(missing);
            for environment in [Environment::Test, Environment::Production] {
                let error = run(environment, &variables, None).err().unwrap();
                assert!(error.contains(missing), "{missing}: {error}");
            }
        }
    }

    #[test]
    fn empty_values_are_errors() {
        for name in [ENV_PUBLIC_URL, ENV_ISSUER, ENV_CLIENT_ID, ENV_CLIENT_SECRET] {
            let mut variables = valid();
            variables.insert(name, "  ".to_owned());
            let error = run(Environment::Production, &variables, None)
                .err()
                .unwrap();
            assert!(error.contains(name) && error.contains("empty"), "{error}");
        }
    }

    #[test]
    fn client_secret_can_come_from_a_file_without_its_trailing_newline() {
        let mut variables = valid();
        variables.remove(ENV_CLIENT_SECRET);
        variables.insert(ENV_CLIENT_SECRET_FILE, "/run/secrets/client".to_owned());

        let settings = run(Environment::Production, &variables, Some("from-file\n"))
            .unwrap()
            .unwrap();

        assert_eq!(settings.client_secret.expose(), "from-file");
    }

    #[test]
    fn variable_and_file_together_or_an_unreadable_file_are_errors() {
        let mut both = valid();
        both.insert(ENV_CLIENT_SECRET_FILE, "/run/secrets/client".to_owned());
        let error = run(Environment::Production, &both, Some("x"))
            .err()
            .unwrap();
        assert!(error.contains("only one"), "{error}");

        let mut unreadable = valid();
        unreadable.remove(ENV_CLIENT_SECRET);
        unreadable.insert(ENV_CLIENT_SECRET_FILE, "/missing".to_owned());
        let error = run(Environment::Production, &unreadable, None)
            .err()
            .unwrap();
        assert!(error.contains(ENV_CLIENT_SECRET_FILE), "{error}");

        let error = run(Environment::Production, &unreadable, Some("\n"))
            .err()
            .unwrap();
        assert!(error.contains("empty"), "{error}");
    }

    #[test]
    fn invalid_session_keys_are_an_error_that_names_the_variable_only() {
        let mut variables = valid();
        variables.insert(ENV_SESSION_KEYS, "k1:c2hvcnQ=".to_owned());

        let error = run(Environment::Production, &variables, None)
            .err()
            .unwrap();

        assert!(error.contains(ENV_SESSION_KEYS), "{error}");
        assert!(!error.contains("c2hvcnQ"), "{error}");
    }

    #[test]
    fn no_error_contains_the_client_secret() {
        let mut variables = valid();
        variables.remove(ENV_ISSUER);
        let error = run(Environment::Production, &variables, None)
            .err()
            .unwrap();
        assert!(!error.contains(SECRET), "{error}");
    }
}
