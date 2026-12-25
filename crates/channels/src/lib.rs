//! Zustellkanäle (Web Push, E-Mail) hinter einer gemeinsamen Kanalschnittstelle.
//!
//! Zuschnitt und erlaubte Abhängigkeiten: `docs/arc42/05-bausteine/02-crate-zuschnitt.md`.
//!
//! Die Kanäle versenden fertige Texte: Sprache und Übersetzung kennt dieses Crate nicht.

mod email;

#[cfg(any(test, feature = "test-support"))]
pub mod testing;

pub use email::{EmailChannel, EmailConfigError, SmtpConfig, SmtpLogin, SmtpTls};

use std::error::Error;
use std::fmt;
use std::time::Duration;

mod push;

pub use push::{PushChannel, PushConfigError, VapidKey};

use chronos_core::PersonId;
use chronos_core::costs::{Attribution, CallMeta};
use uuid::Uuid;

/// Ein fertig formulierter Text für genau einen Empfänger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// Betreff (E-Mail) beziehungsweise Titel (Push).
    pub subject: String,
    pub text: String,
    /// Seite, die die Benachrichtigung öffnet.
    pub url: String,
}

/// Wohin eine Nachricht geht. Die Zielart bestimmt, welcher Kanal sie annimmt.
#[derive(Clone, PartialEq, Eq)]
pub enum Target {
    Push(PushTarget),
    /// E-Mail-Adresse.
    Address(String),
}

/// Ein Push-Abo des Browsers.
#[derive(Clone, PartialEq, Eq)]
pub struct PushTarget {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

// Endpunkt, Schlüssel und Adresse sind personenbezogen beziehungsweise geheim und gehören
// weder in Logs noch in Fehlermeldungen (K-009); deshalb kein abgeleitetes `Debug`.
impl fmt::Debug for PushTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PushTarget(..)")
    }
}

impl fmt::Debug for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Push(_) => f.write_str("Target::Push(..)"),
            Self::Address(_) => f.write_str("Target::Address(..)"),
        }
    }
}

/// Wem ein Versand als Kosten zugerechnet wird und was ihn ausgelöst hat (K-005).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Charge {
    /// Der Empfänger.
    pub person: PersonId,
    /// Das Team, für das der Versand geschieht; `None` belastet die Person.
    pub team: Option<Uuid>,
    /// Art der Benachrichtigung, etwa `appointment.created`.
    pub trigger_name: String,
    /// Verknüpft den Posten mit Verlauf und Ereignissen (K-009).
    pub correlation_id: Uuid,
}

impl Charge {
    /// Die Angaben für `CostSink::metered`; `unit` benennt, was die Menge zählt (`email`, `push`).
    pub fn meta(&self, provider: &str, unit: &str) -> CallMeta {
        CallMeta {
            attribution: self
                .team
                .map_or(Attribution::Person(self.person), Attribution::Team),
            trigger_name: self.trigger_name.clone(),
            correlation_id: self.correlation_id,
            provider: provider.to_owned(),
            unit: unit.to_owned(),
        }
    }
}

/// Wie ein erfolgreicher Aufruf des Kanals ausging.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Delivered,
    /// Der Anbieter meldet das Ziel als dauerhaft ungültig (zum Beispiel ein abgelaufenes
    /// Push-Abo). Wiederholen ist sinnlos; der Aufrufer räumt das Ziel auf.
    TargetGone,
}

/// Ein fehlgeschlagener Versand. `reason` darf weder Adressen noch Endpunkte noch Schlüssel
/// enthalten: Der Zustelllauf speichert ihn in `notification.last_error`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelError {
    /// Ob ein weiterer Versuch Aussicht auf Erfolg hat (Netzwerkfehler, Überlast) oder nicht
    /// (abgelehnte Adresse, ungültige Daten).
    pub retryable: bool,
    /// Wartezeit, die der Anbieter verlangt (`Retry-After`); nur bei wiederholbaren Fehlern.
    pub retry_after: Option<Duration>,
    pub reason: String,
}

impl ChannelError {
    pub fn retryable(reason: impl Into<String>) -> Self {
        Self {
            retryable: true,
            retry_after: None,
            reason: reason.into(),
        }
    }

    /// Wiederholbar, aber frühestens nach `wait`.
    pub fn retryable_after(reason: impl Into<String>, wait: Duration) -> Self {
        Self {
            retry_after: Some(wait),
            ..Self::retryable(reason)
        }
    }

    pub fn permanent(reason: impl Into<String>) -> Self {
        Self {
            retryable: false,
            retry_after: None,
            reason: reason.into(),
        }
    }
}

impl fmt::Display for ChannelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = if self.retryable {
            "temporary"
        } else {
            "permanent"
        };
        write!(f, "{kind} delivery error: {}", self.reason)
    }
}

impl Error for ChannelError {}

/// Ein Zustellweg. Kostenverursachende Kanäle erreichen ihren Anbieter nur über
/// `chronos_core::costs::CostSink` (K-005, Regel 4).
pub trait Channel: Send + Sync {
    /// Kanalname wie in `notification.channel` (`push`, `email`).
    fn name(&self) -> &'static str;

    /// Stellt `message` an `target` zu. Ein Ziel der falschen Art ist ein dauerhafter Fehler.
    /// Kostenverursachende Kanäle melden den Aufruf mit `charge` an ihre `CostSink`.
    fn send(
        &self,
        message: &Message,
        target: &Target,
        charge: &Charge,
    ) -> impl Future<Output = Result<Outcome, ChannelError>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    impl Channel for Echo {
        fn name(&self) -> &'static str {
            "echo"
        }

        async fn send(
            &self,
            _: &Message,
            target: &Target,
            _: &Charge,
        ) -> Result<Outcome, ChannelError> {
            match target {
                Target::Address(_) => Ok(Outcome::Delivered),
                Target::Push(_) => Err(ChannelError::permanent("unsupported target")),
            }
        }
    }

    fn charge() -> Charge {
        Charge {
            person: PersonId::new(Uuid::nil()),
            team: None,
            trigger_name: "appointment.created".to_owned(),
            correlation_id: Uuid::nil(),
        }
    }

    fn message() -> Message {
        Message {
            subject: "Betreff".to_owned(),
            text: "Text".to_owned(),
            url: "https://example.org/t".to_owned(),
        }
    }

    #[tokio::test]
    async fn a_channel_answers_with_an_outcome_or_a_classified_error() {
        let channel = Echo;
        let sent = channel
            .send(
                &message(),
                &Target::Address("a@example.org".to_owned()),
                &charge(),
            )
            .await;
        let target = Target::Push(PushTarget {
            endpoint: "https://push.example/x".to_owned(),
            p256dh: "k".to_owned(),
            auth: "a".to_owned(),
        });
        let refused = channel.send(&message(), &target, &charge()).await;

        assert_eq!(channel.name(), "echo");
        assert_eq!(sent, Ok(Outcome::Delivered));
        assert!(!refused.unwrap_err().retryable);
        assert!(ChannelError::retryable("timeout").retryable);
        assert_eq!(ChannelError::retryable("timeout").retry_after, None);
        let waiting = ChannelError::retryable_after("busy", Duration::from_secs(30));
        assert!(waiting.retryable);
        assert_eq!(waiting.retry_after, Some(Duration::from_secs(30)));
    }

    #[test]
    fn a_charge_goes_to_the_team_if_there_is_one_and_else_to_the_person() {
        let person = charge();
        let team = Charge {
            team: Some(Uuid::from_u128(5)),
            ..charge()
        };

        assert_eq!(
            person.meta("smtp", "email").attribution,
            Attribution::Person(PersonId::new(Uuid::nil()))
        );
        assert_eq!(
            team.meta("smtp", "email").attribution,
            Attribution::Team(Uuid::from_u128(5))
        );
        assert_eq!(team.meta("smtp", "email").unit, "email");
    }

    #[test]
    fn debug_output_hides_addresses_endpoints_and_keys() {
        let address = Target::Address("geheim@example.org".to_owned());
        let push = Target::Push(PushTarget {
            endpoint: "https://push.example/geheim".to_owned(),
            p256dh: "geheim".to_owned(),
            auth: "geheim".to_owned(),
        });

        assert!(!format!("{address:?}{push:?}").contains("geheim"));
    }
}
