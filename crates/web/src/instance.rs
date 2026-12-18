//! Instanzkennzeichnung: sagt dem Frontend, ob es auf einer Vorab-Instanz läuft (Staging-Band).
//!
//! Sie hat nichts mit `CHRONOS_ENV` zu tun: Staging läuft als Produktion, nur ohne dieses Band
//! ist die Oberfläche von echter Produktion nicht zu unterscheiden.

use std::fmt;

/// Was `GET /api/v1/instance` über diese Instanz verrät. Alles darin ist öffentlich.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Instance {
    /// `None` für Produktion.
    pub label: Option<InstanceLabel>,
    /// Öffentlicher VAPID-Schlüssel für Web-Push; `None`, solange Push nicht eingerichtet ist.
    pub vapid_public_key: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstanceLabel {
    Staging,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UnknownInstanceLabel(pub String);

impl fmt::Display for UnknownInstanceLabel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown_instance_label value={}", self.0)
    }
}

impl std::error::Error for UnknownInstanceLabel {}

impl InstanceLabel {
    /// Nur `staging` ist gültig; alles andere ist ein Fehler statt einer stillen Kennzeichnung.
    pub fn parse(name: &str) -> Result<Self, UnknownInstanceLabel> {
        match name {
            "staging" => Ok(Self::Staging),
            other => Err(UnknownInstanceLabel(other.to_owned())),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Staging => "staging",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{InstanceLabel, UnknownInstanceLabel};

    #[test]
    fn staging_is_the_only_valid_name() {
        assert_eq!(InstanceLabel::parse("staging"), Ok(InstanceLabel::Staging));
        for other in ["", "Staging", " staging", "production", "prod"] {
            assert_eq!(
                InstanceLabel::parse(other),
                Err(UnknownInstanceLabel(other.to_owned())),
                "{other:?}"
            );
        }
    }

    #[test]
    fn the_name_round_trips() {
        assert_eq!(
            InstanceLabel::parse(InstanceLabel::Staging.as_str()),
            Ok(InstanceLabel::Staging)
        );
    }
}
