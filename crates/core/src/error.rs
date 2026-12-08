//! Fehler als Codes mit Parametern; Texte entstehen erst im Client (ADR-005 Punkt 7).

use std::collections::BTreeMap;
use std::fmt;

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// Objekt fehlt **oder** liegt außerhalb des Geltungsbereichs; beides sieht gleich aus,
    /// damit die Antwort die Existenz nicht verrät.
    NotFound,
    /// Die Anfrage gehört zu keiner Sitzung und läuft auch nicht im Testmodus.
    Unauthenticated,
    UnknownOperation,
    /// Eine schreibende Anfrage trägt keinen `Origin`-Kopf der öffentlichen Adresse (CSRF-Schutz,
    /// ADR-008).
    InvalidOrigin,
    /// Der Pfad gehört zu keinem Endpunkt der API. Anders als `NotFound` meint er keinen
    /// fehlenden Gegenstand, sondern einen Fehler des Clients.
    UnknownRoute,
    /// Die Anfrage nutzt eine HTTP-Methode, die der Endpunkt nicht kennt.
    MethodNotAllowed,
    /// Der Anfragekörper überschreitet die Grenze des Web-Prozesses.
    PayloadTooLarge,
    InvalidParams,
    /// Ein Parameter ist syntaktisch gültig, verletzt aber eine fachliche Regel. Die
    /// Parameter `field` und `reason` benennen Feld und Regel.
    ValidationError,
    /// Eine lesende Operation hat zu schreiben versucht.
    ReadOnly,
    TestPrincipalForbidden,
    Database,
    /// Fehler im Rahmen selbst, etwa ein nicht darstellbares Ergebnis.
    Internal,
}

impl ErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotFound => "not_found",
            Self::Unauthenticated => "unauthenticated",
            Self::UnknownOperation => "unknown_operation",
            Self::InvalidOrigin => "invalid_origin",
            Self::UnknownRoute => "unknown_route",
            Self::MethodNotAllowed => "method_not_allowed",
            Self::PayloadTooLarge => "payload_too_large",
            Self::InvalidParams => "invalid_params",
            Self::ValidationError => "validation_error",
            Self::ReadOnly => "read_only",
            Self::TestPrincipalForbidden => "test_principal_forbidden",
            Self::Database => "database",
            Self::Internal => "internal",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Error {
    pub code: ErrorCode,
    pub params: BTreeMap<String, String>,
}

impl Error {
    pub const fn new(code: ErrorCode) -> Self {
        Self {
            code,
            params: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn with(mut self, key: &str, value: impl Into<String>) -> Self {
        self.params.insert(key.to_owned(), value.into());
        self
    }

    pub const fn not_found() -> Self {
        Self::new(ErrorCode::NotFound)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code.as_str())?;
        for (key, value) in &self.params {
            write!(f, " {key}={value}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

/// SQLSTATE `25006`: Schreibversuch in einer `READ ONLY`-Transaktion.
const READ_ONLY_SQL_TRANSACTION: &str = "25006";

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        let sqlstate = error
            .as_database_error()
            .and_then(|db| db.code())
            .map(|code| code.into_owned());
        match sqlstate.as_deref() {
            Some(READ_ONLY_SQL_TRANSACTION) => Self::new(ErrorCode::ReadOnly),
            Some(code) => Self::new(ErrorCode::Database).with("sqlstate", code),
            None => Self::new(ErrorCode::Database),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_level_errors_have_stable_codes() {
        assert_eq!(ErrorCode::UnknownRoute.as_str(), "unknown_route");
        assert_eq!(ErrorCode::MethodNotAllowed.as_str(), "method_not_allowed");
        assert_eq!(ErrorCode::PayloadTooLarge.as_str(), "payload_too_large");
        assert_eq!(
            serde_json::to_value(ErrorCode::PayloadTooLarge).unwrap(),
            serde_json::json!("payload_too_large")
        );
    }

    #[test]
    fn unauthenticated_has_a_stable_code() {
        assert_eq!(ErrorCode::Unauthenticated.as_str(), "unauthenticated");
        assert_eq!(
            serde_json::to_value(Error::new(ErrorCode::Unauthenticated)).unwrap(),
            serde_json::json!({ "code": "unauthenticated", "params": {} })
        );
    }

    #[test]
    fn validation_error_serializes_with_stable_code_and_params() {
        let error = Error::new(ErrorCode::ValidationError)
            .with("field", "name")
            .with("reason", "empty");

        assert_eq!(error.code.as_str(), "validation_error");
        assert_eq!(
            serde_json::to_value(&error).unwrap(),
            serde_json::json!({
                "code": "validation_error",
                "params": { "field": "name", "reason": "empty" }
            })
        );
    }
}
