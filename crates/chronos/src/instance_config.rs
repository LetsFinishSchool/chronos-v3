//! Instanzkennzeichnung (#224) und öffentlicher VAPID-Schlüssel (#328) aus der Umgebung beim
//! Start von `serve`.
//!
//! Bewusst getrennt von `CHRONOS_ENV`: Staging läuft als Produktion.

use std::env::VarError;

use chronos_web::{Instance, InstanceLabel};

const ENV_INSTANCE_LABEL: &str = "CHRONOS_INSTANCE_LABEL";
const ENV_VAPID_PUBLIC_KEY: &str = "CHRONOS_VAPID_PUBLIC_KEY";

/// Ohne Variablen die Voreinstellung (Produktion, kein Push); ein ungültiger Wert verhindert
/// den Start, damit ein Tippfehler nicht still ein fehlendes Band oder einen fehlenden
/// Schlüssel bedeutet.
pub(crate) fn load(read: impl Fn(&str) -> Result<String, VarError>) -> Result<Instance, String> {
    Ok(Instance {
        label: load_label(&read)?,
        vapid_public_key: load_vapid_public_key(&read)?,
    })
}

fn optional(
    read: &impl Fn(&str) -> Result<String, VarError>,
    name: &str,
) -> Result<Option<String>, String> {
    match read(name) {
        Err(VarError::NotPresent) => Ok(None),
        Err(VarError::NotUnicode(_)) => Err(format!("{name} must be valid UTF-8")),
        Ok(value) => Ok(Some(value)),
    }
}

fn load_label(
    read: &impl Fn(&str) -> Result<String, VarError>,
) -> Result<Option<InstanceLabel>, String> {
    optional(read, ENV_INSTANCE_LABEL)?
        .map(|value| {
            InstanceLabel::parse(&value).map_err(|error| format!("{ENV_INSTANCE_LABEL}: {error}"))
        })
        .transpose()
}

/// Der öffentliche Schlüssel ist ein base64url-Text (VAPID, RFC 8292). Leer zählt wie nicht
/// gesetzt, damit ein leerer Helm-Wert kein Push vortäuscht.
fn load_vapid_public_key(
    read: &impl Fn(&str) -> Result<String, VarError>,
) -> Result<Option<String>, String> {
    let Some(value) = optional(read, ENV_VAPID_PUBLIC_KEY)? else {
        return Ok(None);
    };
    let key = value.trim();
    if key.is_empty() {
        return Ok(None);
    }
    if !key
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '=')
    {
        return Err(format!("{ENV_VAPID_PUBLIC_KEY} must be base64url text"));
    }
    Ok(Some(key.to_owned()))
}

#[cfg(test)]
mod tests {
    use std::env::VarError;
    use std::ffi::OsString;

    use chronos_web::{Instance, InstanceLabel};

    use super::load;

    fn only(name: &'static str, text: &str) -> impl Fn(&str) -> Result<String, VarError> {
        let text = text.to_owned();
        move |asked| {
            if asked == name {
                Ok(text.clone())
            } else {
                Err(VarError::NotPresent)
            }
        }
    }

    #[test]
    fn without_the_variables_there_is_nothing() {
        assert_eq!(load(|_| Err(VarError::NotPresent)), Ok(Instance::default()));
    }

    #[test]
    fn staging_is_read() {
        let instance = load(only("CHRONOS_INSTANCE_LABEL", "staging")).unwrap();
        assert_eq!(instance.label, Some(InstanceLabel::Staging));
        assert_eq!(instance.vapid_public_key, None);
    }

    #[test]
    fn every_other_label_is_an_error_naming_the_variable() {
        for other in ["", "Staging", "production", "test"] {
            let message = load(only("CHRONOS_INSTANCE_LABEL", other)).unwrap_err();
            assert!(message.starts_with("CHRONOS_INSTANCE_LABEL"), "{message}");
            assert!(message.contains("unknown_instance_label"), "{message}");
        }
    }

    #[test]
    fn a_value_that_is_not_text_is_an_error() {
        let message = load(|_| Err(VarError::NotUnicode(OsString::from("x")))).unwrap_err();
        assert!(message.contains("UTF-8"), "{message}");
    }

    #[test]
    fn the_public_key_is_read_and_trimmed() {
        let instance = load(only("CHRONOS_VAPID_PUBLIC_KEY", " BAbc-_123 \n")).unwrap();
        assert_eq!(instance.vapid_public_key.as_deref(), Some("BAbc-_123"));
    }

    #[test]
    fn an_empty_public_key_counts_as_not_set() {
        for empty in ["", "  "] {
            let instance = load(only("CHRONOS_VAPID_PUBLIC_KEY", empty)).unwrap();
            assert_eq!(instance.vapid_public_key, None);
        }
    }

    #[test]
    fn a_public_key_that_is_not_base64url_is_an_error_naming_the_variable() {
        for bad in ["a b", "a+b", "ä", "x/y"] {
            let message = load(only("CHRONOS_VAPID_PUBLIC_KEY", bad)).unwrap_err();
            assert!(message.starts_with("CHRONOS_VAPID_PUBLIC_KEY"), "{message}");
        }
    }
}
