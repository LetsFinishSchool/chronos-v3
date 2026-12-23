//! E-Mail über ein SMTP-Relay (E-011: generisches SMTP, Anbieter austauschbar).

use std::fmt;
use std::time::Duration;

use chronos_core::costs::{Cost, CostSink};
use lettre::message::header::{Header, HeaderName, HeaderValue};
use lettre::message::{Mailbox, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message as Mail, Tokio1Executor};

use crate::{Channel, ChannelError, Charge, Message, Outcome, Target};

/// Anbietername für `Cost::provider`.
pub const PROVIDER: &str = "smtp";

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
/// kann, an die `CostSink` (K-005, Regel 4).
pub struct EmailChannel<S> {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
    costs: S,
}

impl<S: CostSink> EmailChannel<S> {
    pub fn new(config: &SmtpConfig, costs: S) -> Result<Self, EmailConfigError> {
        let builder = match config.tls {
            SmtpTls::StartTls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host),
            SmtpTls::Implicit => AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host),
        }
        .map_err(|_| EmailConfigError("host is not usable".to_owned()))?;
        let mut builder = builder.port(config.port).timeout(Some(TIMEOUT));
        if let Some(login) = &config.login {
            builder =
                builder.credentials(Credentials::new(login.user.clone(), login.password.clone()));
        }
        Self::with_transport(builder.build(), &config.from, costs)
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

    async fn record(&self, charge: &Charge) {
        let cost = Cost {
            person: charge.person,
            team: charge.team,
            trigger_event_id: charge.trigger_event_id,
            provider: PROVIDER.to_owned(),
            quantity: 1,
        };
        // Ein Fehler der Kostenerfassung darf eine zugestellte Mail nicht als fehlgeschlagen
        // zählen lassen; das Ereignis stünde sonst zweimal im Postfach.
        if let Err(error) = self.costs.record(&cost).await {
            tracing::error!(%error, trigger_event_id = charge.trigger_event_id, "cost of mail could not be recorded");
        }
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
        let result = self.transport.send(mail).await;
        // Der Anbieter kann nur berechnen, was den Server erreicht hat: angenommen oder mit
        // einem SMTP-Code abgelehnt. Verbindungs-, TLS- und Zeitfehler zählen nicht.
        let reached = match &result {
            Ok(_) => true,
            Err(error) => error.is_transient() || error.is_permanent(),
        };
        if reached {
            self.record(charge).await;
        }
        match result {
            Ok(_) => Ok(Outcome::Delivered),
            Err(error) if error.is_permanent() => {
                Err(ChannelError::permanent("relay rejected the message"))
            }
            Err(error) if error.is_client() => Err(ChannelError::permanent(
                "message was not accepted by the client",
            )),
            Err(error) if error.is_transient() => Err(ChannelError::retryable(
                "relay reported a temporary failure",
            )),
            Err(error) if error.is_timeout() => Err(ChannelError::retryable("relay timed out")),
            Err(_) => Err(ChannelError::retryable("relay could not be reached")),
        }
    }
}

#[cfg(test)]
mod tests;
