//! Zugang zum SMTP-Relay für den E-Mail-Kanal von `chronos worker` aus der Umgebung (#325).

use std::path::PathBuf;

use chronos_channels::{SmtpConfig, SmtpLogin, SmtpTls};

pub const ENV_HOST: &str = "CHRONOS_SMTP_HOST";
pub const ENV_PORT: &str = "CHRONOS_SMTP_PORT";
pub const ENV_USER: &str = "CHRONOS_SMTP_USER";
pub const ENV_PASSWORD: &str = "CHRONOS_SMTP_PASSWORD";
pub const ENV_FROM: &str = "CHRONOS_SMTP_FROM";
pub const ENV_TLS: &str = "CHRONOS_SMTP_TLS";
pub const ENV_CA_FILE: &str = "CHRONOS_SMTP_CA_FILE";

const PORT_STARTTLS: u16 = 587;
const PORT_IMPLICIT: u16 = 465;

/// `None`, wenn `CHRONOS_SMTP_HOST` fehlt oder leer ist: Dann gibt es keinen E-Mail-Kanal.
/// Fehlermeldungen nennen die Variable, nie den Wert (das Passwort steckt in der Umgebung).
pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Result<Option<SmtpConfig>, String> {
    let value = |name: &str| {
        get(name)
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
    };
    let Some(host) = value(ENV_HOST) else {
        return Ok(None);
    };
    let tls = match value(ENV_TLS) {
        None => SmtpTls::default(),
        Some(mode) => SmtpTls::parse(&mode)
            .ok_or_else(|| format!("{ENV_TLS} must be `starttls` or `implicit`"))?,
    };
    let port = match value(ENV_PORT) {
        None => match tls {
            SmtpTls::StartTls => PORT_STARTTLS,
            SmtpTls::Implicit => PORT_IMPLICIT,
        },
        Some(port) => port
            .parse()
            .ok()
            .filter(|port| *port > 0)
            .ok_or_else(|| format!("{ENV_PORT} must be a port number"))?,
    };
    let from = value(ENV_FROM).ok_or_else(|| format!("{ENV_FROM} is required with {ENV_HOST}"))?;
    // Das Passwort wird nicht gekürzt: Leerzeichen am Rand können zu ihm gehören.
    let login = match (value(ENV_USER), get(ENV_PASSWORD).filter(|p| !p.is_empty())) {
        (Some(user), Some(password)) => Some(SmtpLogin { user, password }),
        (None, None) => None,
        _ => {
            return Err(format!(
                "{ENV_USER} and {ENV_PASSWORD} must be set together"
            ));
        }
    };
    Ok(Some(SmtpConfig {
        host,
        port,
        login,
        from,
        tls,
        ca_file: value(ENV_CA_FILE).map(PathBuf::from),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(pairs: &[(&str, &str)]) -> Result<Option<SmtpConfig>, String> {
        from_env(|name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    const MINIMAL: [(&str, &str); 2] = [
        (ENV_HOST, "smtp.example.org"),
        (ENV_FROM, "chronos@example.org"),
    ];

    #[test]
    fn without_a_host_there_is_no_email_channel() {
        assert_eq!(config(&[]).unwrap(), None);
        assert_eq!(config(&[(ENV_HOST, "  ")]).unwrap(), None);
        assert_eq!(config(&[(ENV_FROM, "chronos@example.org")]).unwrap(), None);
    }

    #[test]
    fn defaults_are_starttls_on_587_without_login() {
        let config = config(&MINIMAL).unwrap().unwrap();

        assert_eq!(config.host, "smtp.example.org");
        assert_eq!(config.port, 587);
        assert_eq!(config.tls, SmtpTls::StartTls);
        assert_eq!(config.login, None);
    }

    #[test]
    fn implicit_tls_defaults_to_port_465_and_all_values_are_read() {
        let config = config(&[
            (ENV_HOST, "smtp.example.org"),
            (ENV_FROM, "Chronos <chronos@example.org>"),
            (ENV_TLS, "implicit"),
            (ENV_USER, "chronos"),
            (ENV_PASSWORD, "geheim"),
        ])
        .unwrap()
        .unwrap();

        assert_eq!(config.port, 465);
        assert_eq!(config.tls, SmtpTls::Implicit);
        assert_eq!(config.from, "Chronos <chronos@example.org>");
        assert_eq!(
            config.login,
            Some(SmtpLogin {
                user: "chronos".to_owned(),
                password: "geheim".to_owned()
            })
        );
        assert_eq!(
            self::config(&[(ENV_HOST, "h"), (ENV_FROM, "a@b.c"), (ENV_PORT, "2525")])
                .unwrap()
                .unwrap()
                .port,
            2525
        );
    }

    #[test]
    fn invalid_values_are_refused_without_echoing_them() {
        let cases = [
            (ENV_TLS, "tls-ohne-s"),
            (ENV_PORT, "zwei"),
            (ENV_PORT, "0"),
            (ENV_PORT, "70000"),
        ];
        for (name, value) in cases {
            let mut pairs = MINIMAL.to_vec();
            pairs.push((name, value));
            let error = config(&pairs).expect_err("refused");
            assert!(error.contains(name), "{error}");
            assert!(!error.contains(value), "{error}");
        }
    }

    #[test]
    fn the_ca_file_is_optional_and_empty_means_unset() {
        assert_eq!(config(&MINIMAL).unwrap().unwrap().ca_file, None);

        let mut pairs = MINIMAL.to_vec();
        pairs.push((ENV_CA_FILE, "  "));
        assert_eq!(config(&pairs).unwrap().unwrap().ca_file, None);

        pairs.pop();
        pairs.push((ENV_CA_FILE, "/etc/chronos/smtp-ca/ca.crt"));
        assert_eq!(
            config(&pairs).unwrap().unwrap().ca_file,
            Some(PathBuf::from("/etc/chronos/smtp-ca/ca.crt"))
        );
    }

    #[test]
    fn a_sender_is_required_with_a_host() {
        assert!(config(&[(ENV_HOST, "smtp.example.org")]).is_err());
    }

    #[test]
    fn user_and_password_come_together_and_the_password_is_never_echoed() {
        for pair in [(ENV_USER, "chronos"), (ENV_PASSWORD, "geheim")] {
            let mut pairs = MINIMAL.to_vec();
            pairs.push(pair);
            let error = config(&pairs).expect_err("refused");
            assert!(!error.contains("geheim"), "{error}");
        }
    }
}
