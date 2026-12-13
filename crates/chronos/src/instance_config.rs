//! Instanzkennzeichnung aus der Umgebung beim Start von `serve` (#224).
//!
//! Bewusst getrennt von `CHRONOS_ENV`: Staging läuft als Produktion.

use std::env::VarError;

use chronos_web::InstanceLabel;

const ENV_INSTANCE_LABEL: &str = "CHRONOS_INSTANCE_LABEL";

/// Ohne Variable keine Kennzeichnung (Produktion); ein ungültiger Wert verhindert den Start,
/// damit ein Tippfehler nicht still ein fehlendes Band bedeutet.
pub(crate) fn load(
    read: impl Fn(&str) -> Result<String, VarError>,
) -> Result<Option<InstanceLabel>, String> {
    match read(ENV_INSTANCE_LABEL) {
        Err(VarError::NotPresent) => Ok(None),
        Err(VarError::NotUnicode(_)) => Err(format!("{ENV_INSTANCE_LABEL} must be valid UTF-8")),
        Ok(value) => InstanceLabel::parse(&value)
            .map(Some)
            .map_err(|error| format!("{ENV_INSTANCE_LABEL}: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use std::env::VarError;
    use std::ffi::OsString;

    use chronos_web::InstanceLabel;

    use super::load;

    fn value(text: &str) -> impl Fn(&str) -> Result<String, VarError> {
        let text = text.to_owned();
        move |_| Ok(text.clone())
    }

    #[test]
    fn without_the_variable_there_is_no_label() {
        assert_eq!(load(|_| Err(VarError::NotPresent)), Ok(None));
    }

    #[test]
    fn staging_is_read() {
        assert_eq!(load(value("staging")), Ok(Some(InstanceLabel::Staging)));
    }

    #[test]
    fn every_other_value_is_an_error_naming_the_variable() {
        for other in ["", "Staging", "production", "test"] {
            let message = load(value(other)).unwrap_err();
            assert!(message.starts_with("CHRONOS_INSTANCE_LABEL"), "{message}");
            assert!(message.contains("unknown_instance_label"), "{message}");
        }
    }

    #[test]
    fn a_value_that_is_not_text_is_an_error() {
        let message = load(|_| Err(VarError::NotUnicode(OsString::from("x")))).unwrap_err();
        assert!(message.contains("UTF-8"), "{message}");
    }
}
