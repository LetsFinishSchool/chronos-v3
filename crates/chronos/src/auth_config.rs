//! Konfiguration der Anmeldung aus der Umgebung beim Start von `serve` (#158).
//!
//! Keine Fehlermeldung nennt einen Wert, nur Namen der Variablen und Stellen.

use std::io;

use chronos_adapters::identity::{OidcClient, OidcConfig, Secret};
use chronos_core::Environment;
use chronos_core::session::{DEFAULT_OPERATOR_ROLE, SessionKeys, SessionStore};
use chronos_web::Auth;
use sqlx::PgPool;

const ENV_PUBLIC_URL: &str = "CHRONOS_PUBLIC_URL";
const ENV_ISSUER: &str = "CHRONOS_OIDC_ISSUER";
const ENV_CLIENT_ID: &str = "CHRONOS_OIDC_CLIENT_ID";
const ENV_CLIENT_SECRET: &str = "CHRONOS_OIDC_CLIENT_SECRET";
const ENV_CLIENT_SECRET_FILE: &str = "CHRONOS_OIDC_CLIENT_SECRET_FILE";
const ENV_SESSION_KEYS: &str = "CHRONOS_SESSION_KEYS";
const ENV_OPERATOR_ROLE: &str = "CHRONOS_OPERATOR_ROLE";

/// Woher die Werte kommen; Tests setzen eigene Quellen statt der Prozessumgebung.
pub(crate) struct Sources<'a> {
    pub variable: &'a dyn Fn(&str) -> Option<String>,
    pub file: &'a dyn Fn(&str) -> io::Result<String>,
}

pub(crate) struct AuthSettings {
    public_url: String,
    operator_role: String,
    identity: IdentitySettings,
}

/// Was `serve` und `worker` gemeinsam für den Identitätsdienst brauchen.
pub(crate) struct IdentitySettings {
    issuer: String,
    client_id: String,
    client_secret: Secret,
    pub(crate) session_keys: SessionKeys,
    pub(crate) operator_role: String,
}

/// Die Variablen des Identitätsdienstes, noch ungeprüft.
struct IdentityVariables {
    issuer: Option<String>,
    client_id: Option<String>,
    secret_variable: Option<String>,
    secret_file: Option<String>,
    session_keys: Option<String>,
}

impl IdentityVariables {
    fn read(sources: &Sources<'_>) -> Self {
        Self {
            issuer: (sources.variable)(ENV_ISSUER),
            client_id: (sources.variable)(ENV_CLIENT_ID),
            secret_variable: (sources.variable)(ENV_CLIENT_SECRET),
            secret_file: (sources.variable)(ENV_CLIENT_SECRET_FILE),
            session_keys: (sources.variable)(ENV_SESSION_KEYS),
        }
    }

    fn is_unset(&self) -> bool {
        [
            &self.issuer,
            &self.client_id,
            &self.secret_variable,
            &self.secret_file,
            &self.session_keys,
        ]
        .iter()
        .all(|value| value.is_none())
    }

    fn parse(
        self,
        sources: &Sources<'_>,
        operator_role: String,
    ) -> Result<IdentitySettings, String> {
        let issuer = required(ENV_ISSUER, self.issuer)?;
        let client_id = required(ENV_CLIENT_ID, self.client_id)?;
        let client_secret = match (self.secret_variable, self.secret_file) {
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
        let session_keys = SessionKeys::from_spec(&required(ENV_SESSION_KEYS, self.session_keys)?)
            .map_err(|error| format!("{ENV_SESSION_KEYS}: {error}"))?;
        Ok(IdentitySettings {
            issuer,
            client_id,
            client_secret: Secret::new(client_secret),
            session_keys,
            operator_role,
        })
    }
}

/// Geprüft wird auch ohne Anmeldekonfiguration: Ein Tippfehler soll beim Start auffallen, nicht
/// erst, wenn die Anmeldung eingerichtet ist.
fn operator_role(sources: &Sources<'_>) -> Result<String, String> {
    let Some(role) = (sources.variable)(ENV_OPERATOR_ROLE) else {
        return Ok(DEFAULT_OPERATOR_ROLE.to_owned());
    };
    if role.trim().is_empty() {
        return Err(format!("{ENV_OPERATOR_ROLE} must not be empty"));
    }
    if role.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(format!(
            "{ENV_OPERATOR_ROLE} must not contain whitespace or control characters"
        ));
    }
    Ok(role)
}

/// Produktion verlangt die ganze Konfiguration. Sonst darf sie ganz fehlen (Testmodus, dann gibt
/// es keine Anmeldung); eine halbe Konfiguration ist immer ein Fehler.
pub(crate) fn load(
    environment: Environment,
    sources: &Sources<'_>,
) -> Result<Option<AuthSettings>, String> {
    let operator_role = operator_role(sources)?;
    let public_url = (sources.variable)(ENV_PUBLIC_URL);
    let identity = IdentityVariables::read(sources);
    if public_url.is_none() && identity.is_unset() && environment.allows_test_principal() {
        return Ok(None);
    }
    let public_url = required(ENV_PUBLIC_URL, public_url)?;
    Ok(Some(AuthSettings {
        public_url,
        identity: identity.parse(sources, operator_role.clone())?,
        operator_role,
    }))
}

/// Für den Worker: Ohne jede Angabe gibt es nichts zu erneuern (`None`), eine halbe
/// Konfiguration ist ein Fehler. Anders als bei [`load`] zwingt die Umgebung nichts auf.
pub(crate) fn load_identity(sources: &Sources<'_>) -> Result<Option<IdentitySettings>, String> {
    let operator_role = operator_role(sources)?;
    let identity = IdentityVariables::read(sources);
    if identity.is_unset() {
        return Ok(None);
    }
    identity.parse(sources, operator_role).map(Some)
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
pub(crate) fn oidc_client(identity: &IdentitySettings) -> Result<OidcClient, String> {
    let mut oidc = OidcConfig::new(&identity.issuer, &identity.client_id);
    oidc.client_secret = Some(identity.client_secret.clone());
    OidcClient::new(oidc).map_err(|error| format!("{ENV_ISSUER}: {error}"))
}

pub(crate) fn build(settings: AuthSettings, pool: PgPool) -> Result<Auth, String> {
    let client = oidc_client(&settings.identity)?;
    let session_keys = settings.identity.session_keys;
    let sessions = SessionStore::new(pool, session_keys.clone());
    Auth::new(&settings.public_url, client, sessions, session_keys)
        .map(|auth| auth.with_operator_role(settings.operator_role))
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

        assert_eq!(settings.identity.client_secret.expose(), "from-file");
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

    fn run_identity(
        variables: &BTreeMap<&'static str, String>,
    ) -> Result<Option<IdentitySettings>, String> {
        load_identity(&Sources {
            variable: &|name| variables.get(name).cloned(),
            file: &|_| Err(io::Error::from(io::ErrorKind::NotFound)),
        })
    }

    #[test]
    fn the_worker_needs_no_public_url_and_may_have_no_identity_at_all() {
        let mut variables = valid();
        variables.remove(ENV_PUBLIC_URL);
        assert!(run_identity(&variables).unwrap().is_some());
        assert!(run_identity(&BTreeMap::new()).unwrap().is_none());
    }

    #[test]
    fn a_partial_identity_configuration_is_an_error_for_the_worker_too() {
        for missing in [
            ENV_ISSUER,
            ENV_CLIENT_ID,
            ENV_CLIENT_SECRET,
            ENV_SESSION_KEYS,
        ] {
            let mut variables = valid();
            variables.remove(ENV_PUBLIC_URL);
            variables.remove(missing);
            let error = run_identity(&variables).err().unwrap();
            assert!(error.contains(missing), "{missing}: {error}");
        }
    }

    #[test]
    fn the_first_session_key_is_the_current_one_for_the_worker_as_well() {
        let mut variables = valid();
        let keys = format!(
            "new:{},old:{}",
            STANDARD.encode([1; 32]),
            STANDARD.encode([2; 32])
        );
        variables.insert(ENV_SESSION_KEYS, keys);
        assert!(run_identity(&variables).unwrap().is_some());
        variables.insert(ENV_SESSION_KEYS, format!("k1={}", STANDARD.encode([1; 32])));
        let error = run_identity(&variables).err().unwrap();
        assert!(error.contains(ENV_SESSION_KEYS), "{error}");
    }

    fn with_role(role: &str) -> BTreeMap<&'static str, String> {
        let mut variables = valid();
        variables.insert(ENV_OPERATOR_ROLE, role.to_owned());
        variables
    }

    #[test]
    fn the_operator_role_defaults_and_can_be_set() {
        let settings = run(Environment::Production, &valid(), None)
            .unwrap()
            .unwrap();
        assert_eq!(settings.operator_role, "chronos-operator");
        assert_eq!(settings.identity.operator_role, "chronos-operator");

        let settings = run(Environment::Production, &with_role("betrieb"), None)
            .unwrap()
            .unwrap();
        assert_eq!(settings.operator_role, "betrieb");
        assert_eq!(settings.identity.operator_role, "betrieb");
        let worker = run_identity(&with_role("betrieb")).unwrap().unwrap();
        assert_eq!(worker.operator_role, "betrieb");
    }

    #[test]
    fn an_empty_or_malformed_operator_role_is_an_error_everywhere() {
        for role in ["", "  ", "two words", "tab\there", "line\nbreak"] {
            let variables = with_role(role);
            for environment in [Environment::Production, Environment::Test] {
                let error = run(environment, &variables, None).err().unwrap();
                assert!(error.contains(ENV_OPERATOR_ROLE), "{role:?}: {error}");
            }
            let error = run_identity(&variables).err().unwrap();
            assert!(error.contains(ENV_OPERATOR_ROLE), "{role:?}: {error}");
        }
    }

    #[test]
    fn a_bad_operator_role_is_an_error_even_without_any_login_configuration() {
        let variables = BTreeMap::from([(ENV_OPERATOR_ROLE, String::new())]);
        assert!(run(Environment::Test, &variables, None).is_err());
        assert!(run_identity(&variables).is_err());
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
