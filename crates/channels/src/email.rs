//! E-Mail über ein SMTP-Relay (E-011: generisches SMTP, Anbieter austauschbar).

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use chronos_core::costs::{Billing, CostSink, Metered, MicroEur};
use lettre::message::header::{Header, HeaderName, HeaderValue};
use lettre::message::{Mailbox, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Certificate, Tls, TlsParameters};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message as Mail, Tokio1Executor};

use crate::{Channel, ChannelError, Charge, Message, Outcome, Target};

/// Anbietername für `Cost::provider`.
pub const PROVIDER: &str = "smtp";

/// Was `Billing::quantity` zählt.
const UNIT: &str = "email";

/// Ohne Zeitgrenze würde ein hängender Server den Zustelllauf blockieren.
const TIMEOUT: Duration = Duration::from_secs(30);

/// Wie die Verbindung zum Relay gesichert wird.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SmtpTls {
    /// Unverschlüsselt verbinden, dann `STARTTLS` verlangen (Port 587).
    #[default]
    StartTls,
    /// Von Beginn an TLS (Port 465).
    Implicit,
}

impl SmtpTls {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "starttls" => Some(Self::StartTls),
            "implicit" => Some(Self::Implicit),
            _ => None,
        }
    }
}

/// Zugangsdaten zum Relay. Das Passwort steht nie in `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct SmtpLogin {
    pub user: String,
    pub password: String,
}

impl fmt::Debug for SmtpLogin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SmtpLogin(..)")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub login: Option<SmtpLogin>,
    /// Absender, auch mit Anzeigenamen (`Chronos <chronos@example.org>`).
    pub from: String,
    pub tls: SmtpTls,
    /// PEM-Datei mit CA-Zertifikaten, denen der Kanal zusätzlich zu den Standard-Wurzeln traut
    /// (etwa für einen Mock-Server mit selbstsigniertem Zertifikat). Die Prüfung bleibt an.
    pub ca_file: Option<PathBuf>,
}

/// Die Konfiguration lässt sich nicht in einen Kanal umsetzen. Enthält nie das Passwort.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmailConfigError(pub String);

impl fmt::Display for EmailConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid SMTP configuration: {}", self.0)
    }
}

impl std::error::Error for EmailConfigError {}

/// Kopfzeile nach RFC 3834: Die Mail ist maschinell erzeugt, Abwesenheitsantworten unterbleiben.
#[derive(Clone)]
struct AutoSubmitted;

impl Header for AutoSubmitted {
    fn name() -> HeaderName {
        HeaderName::new_from_ascii_str("Auto-Submitted")
    }

    fn parse(_: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Self)
    }

    fn display(&self) -> HeaderValue {
        HeaderValue::new(Self::name(), "auto-generated".to_owned())
    }
}

/// Versendet Benachrichtigungen per SMTP und meldet jeden Aufruf, den der Anbieter berechnen
/// kann, über `CostSink::metered` (K-005, Regel 4).
pub struct EmailChannel<S> {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
    costs: S,
}

impl<S: CostSink> EmailChannel<S> {
    pub fn new(config: &SmtpConfig, costs: S) -> Result<Self, EmailConfigError> {
        let mut tls = TlsParameters::builder(config.host.clone());
        if let Some(path) = &config.ca_file {
            tls = tls.add_root_certificate(read_ca_file(path)?);
        }
        let tls = tls
            .build()
            .map_err(|_| EmailConfigError("host is not usable".to_owned()))?;
        let tls = match config.tls {
            SmtpTls::StartTls => Tls::Required(tls),
            SmtpTls::Implicit => Tls::Wrapper(tls),
        };
        let mut builder = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.host)
            .tls(tls)
            .port(config.port)
            .timeout(Some(TIMEOUT));
        if let Some(login) = &config.login {
            builder =
                builder.credentials(Credentials::new(login.user.clone(), login.password.clone()));
        }
        Self::with_transport(builder.build(), &config.from, costs)
    }

    /// Verbindet ohne TLS und ohne Anmeldung zu `127.0.0.1:port`, für Tests mit
    /// `testing::mock_server`.
    #[cfg(feature = "test-support")]
    pub fn plaintext_for_tests(port: u16, from: &str, costs: S) -> Result<Self, EmailConfigError> {
        let transport = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous("127.0.0.1")
            .port(port)
            .build();
        Self::with_transport(transport, from, costs)
    }

    fn with_transport(
        transport: AsyncSmtpTransport<Tokio1Executor>,
        from: &str,
        costs: S,
    ) -> Result<Self, EmailConfigError> {
        let from = from
            .parse()
            .map_err(|_| EmailConfigError("sender address is invalid".to_owned()))?;
        Ok(Self {
            transport,
            from,
            costs,
        })
    }

    fn compose(&self, message: &Message, address: &str) -> Result<Mail, ChannelError> {
        let to: Mailbox = address
            .parse()
            .map_err(|_| ChannelError::permanent("recipient address is invalid"))?;
        Mail::builder()
            .from(self.from.clone())
            .to(to)
            .subject(message.subject.clone())
            .message_id(None)
            .header(AutoSubmitted)
            .singlepart(SinglePart::plain(message.text.clone()))
            .map_err(|_| ChannelError::permanent("message cannot be composed"))
    }
}

impl<S: CostSink> Channel for EmailChannel<S> {
    fn name(&self) -> &'static str {
        "email"
    }

    async fn send(
        &self,
        message: &Message,
        target: &Target,
        charge: &Charge,
    ) -> Result<Outcome, ChannelError> {
        let Target::Address(address) = target else {
            return Err(ChannelError::permanent("target is not an email address"));
        };
        let mail = self.compose(message, address)?;
        let call = async {
            let result = self.transport.send(mail).await;
            // Der Anbieter kann nur berechnen, was den Server erreicht hat: angenommen oder mit
            // einem SMTP-Code abgelehnt. Verbindungs-, TLS- und Zeitfehler zählen nicht.
            let billing = Billing {
                quantity: 1,
                amount: MicroEur::ZERO,
            };
            match result {
                Ok(_) => Metered::Succeeded {
                    value: Outcome::Delivered,
                    billing,
                },
                Err(error) => {
                    let reached = error.is_transient() || error.is_permanent();
                    Metered::Failed {
                        error: classify(&error),
                        billing: reached.then_some(billing),
                    }
                }
            }
        };
        let settled = self.costs.metered(charge.meta(PROVIDER, UNIT), call).await;
        // Ein Fehler der Kostenerfassung darf eine zugestellte Mail nicht als fehlgeschlagen
        // zählen lassen; das Ereignis stünde sonst zweimal im Postfach.
        if let Err(error) = settled.booking {
            tracing::error!(%error, correlation_id = %charge.correlation_id, "cost of mail could not be recorded");
        }
        settled.result
    }
}

fn read_ca_file(path: &Path) -> Result<Certificate, EmailConfigError> {
    let fail = |reason: &str| EmailConfigError(format!("CA file {}: {reason}", path.display()));
    let pem = std::fs::read(path).map_err(|e| fail(&format!("cannot be read ({})", e.kind())))?;
    Certificate::from_pem(&pem).map_err(|_| fail("contains no valid PEM certificate"))
}

fn classify(error: &lettre::transport::smtp::Error) -> ChannelError {
    if error.is_permanent() {
        ChannelError::permanent("relay rejected the message")
    } else if error.is_client() {
        ChannelError::permanent("message was not accepted by the client")
    } else if error.is_transient() {
        ChannelError::retryable("relay reported a temporary failure")
    } else if error.is_timeout() {
        ChannelError::retryable("relay timed out")
    } else {
        ChannelError::retryable("relay could not be reached")
    }
}

#[cfg(test)]
mod tests;
