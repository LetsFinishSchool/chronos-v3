//! Texte der Benachrichtigungen in der Sprache und Zeitzone des Empfängers (K-007). Die
//! Domäne liefert nur Art und Parameter; hier entsteht der Text.

use chronos_channels::Message;
use chronos_core::time::{self, Timestamp};
use chronos_i18n::{Args, Catalog, Error as CatalogError};
use serde_json::Value;

/// Zeitzone, wenn die Person keine eingestellt hat (K-007: Standard Europe/Berlin).
pub const DEFAULT_TIME_ZONE: &str = "Europe/Berlin";

/// Parameter, deren Name so endet, enthalten einen UTC-Zeitpunkt (RFC 3339) und werden in der
/// Zeitzone des Empfängers formatiert.
const TIMESTAMP_SUFFIX: &str = "_at";

/// Seite, die die Nachricht öffnet, wenn die Parameter keine `url` nennen.
const DEFAULT_URL: &str = "/";

#[derive(Debug, PartialEq, Eq)]
pub enum RenderError {
    /// Für die Art gibt es keinen Katalogeintrag, auch nicht in der Rückfallsprache.
    NoTemplate,
    /// Der Eintrag ließ sich nicht formatieren, etwa weil ein Parameter fehlt.
    Format,
}

impl RenderError {
    /// Wert für `notification.last_error`.
    pub const fn reason(&self) -> &'static str {
        match self {
            Self::NoTemplate => "no_template",
            Self::Format => "render_error",
        }
    }
}

pub struct Renderer {
    catalog: Catalog,
}

impl Renderer {
    pub const fn new(catalog: Catalog) -> Self {
        Self { catalog }
    }

    /// Schlüssel `notification-<art>-title` und `-body`, die Art mit `-` statt `.` und `_`.
    pub fn render(
        &self,
        kind: &str,
        params: &Value,
        language: Option<&str>,
        time_zone: Option<&str>,
    ) -> Result<Message, RenderError> {
        let language = self.catalog.resolve(language);
        let key = kind.replace(['.', '_'], "-");
        let zone = time_zone
            .and_then(|name| time::zone(name).ok())
            .or_else(|| time::zone(DEFAULT_TIME_ZONE).ok());
        let english = language.to_string().starts_with("en");
        let args = arguments(params, zone.as_ref(), english);
        let text = |part: &str| {
            self.catalog
                .message(&language, &format!("notification-{key}-{part}"), &args)
                .map_err(|error| match error {
                    CatalogError::MessageNotFound { .. } => RenderError::NoTemplate,
                    _ => RenderError::Format,
                })
        };
        Ok(Message {
            subject: text("title")?,
            text: text("body")?,
            url: params
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or(DEFAULT_URL)
                .to_owned(),
        })
    }
}

fn arguments(params: &Value, zone: Option<&time::TimeZone>, english: bool) -> Args {
    let mut args = Args::new();
    let Some(object) = params.as_object() else {
        return args;
    };
    for (name, value) in object {
        match value {
            Value::String(text) => {
                let formatted = name
                    .ends_with(TIMESTAMP_SUFFIX)
                    .then(|| local_time(text, zone?, english))
                    .flatten();
                args = args.text(name, formatted.unwrap_or_else(|| text.clone()));
            }
            Value::Number(number) => {
                if let Some(number) = number.as_f64() {
                    args = args.number(name, number);
                }
            }
            _ => {}
        }
    }
    args
}

fn local_time(text: &str, zone: &time::TimeZone, english: bool) -> Option<String> {
    let instant: Timestamp = text.parse().ok()?;
    let format = if english {
        "%Y-%m-%d %H:%M"
    } else {
        "%d.%m.%Y, %H:%M"
    };
    Some(zone.to_datetime(instant).strftime(format).to_string())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn renderer() -> Renderer {
        Renderer::new(
            Catalog::from_sources(&[
                (
                    "de",
                    "notification-test-happened-title = Hallo { $name }\nnotification-test-happened-body = Beginn { $starts_at }\n",
                ),
                (
                    "en",
                    "notification-test-happened-title = Hello { $name }\nnotification-test-happened-body = Starts { $starts_at }\n",
                ),
            ])
            .unwrap(),
        )
    }

    fn params() -> Value {
        json!({ "name": "Ada", "starts_at": "2026-07-01T16:30:00Z", "url": "/termine/1" })
    }

    #[test]
    fn writes_in_the_language_of_the_recipient_and_the_url_of_the_params() {
        let de = renderer()
            .render(
                "test.happened",
                &params(),
                Some("de"),
                Some("Europe/Berlin"),
            )
            .unwrap();
        let en = renderer()
            .render(
                "test.happened",
                &params(),
                Some("en"),
                Some("Europe/Berlin"),
            )
            .unwrap();

        assert_eq!(de.subject, "Hallo Ada");
        assert_eq!(de.text, "Beginn 01.07.2026, 18:30");
        assert_eq!(de.url, "/termine/1");
        assert_eq!(en.subject, "Hello Ada");
        assert_eq!(en.text, "Starts 2026-07-01 18:30");
    }

    #[test]
    fn falls_back_to_german_for_missing_or_unknown_languages() {
        for language in [None, Some("fr"), Some("zz-garbage")] {
            let message = renderer()
                .render("test.happened", &params(), language, None)
                .unwrap();
            assert_eq!(message.subject, "Hallo Ada", "{language:?}");
        }
    }

    #[test]
    fn formats_times_in_the_zone_of_the_recipient_and_falls_back_to_berlin() {
        let at = |zone| {
            renderer()
                .render("test.happened", &params(), Some("en"), zone)
                .unwrap()
                .text
        };

        assert_eq!(at(Some("Asia/Tokyo")), "Starts 2026-07-02 01:30");
        assert_eq!(at(None), "Starts 2026-07-01 18:30");
        assert_eq!(at(Some("Nowhere/Land")), "Starts 2026-07-01 18:30");
    }

    #[test]
    fn a_kind_without_catalog_entry_has_no_template() {
        let error = renderer()
            .render("test.unknown", &params(), None, None)
            .unwrap_err();

        assert_eq!(error, RenderError::NoTemplate);
        assert_eq!(error.reason(), "no_template");
    }

    #[test]
    fn a_missing_parameter_is_a_format_error_and_the_url_defaults_to_the_start_page() {
        let error = renderer()
            .render("test.happened", &json!({}), None, None)
            .unwrap_err();
        assert_eq!(error, RenderError::Format);

        let message = renderer()
            .render(
                "test.happened",
                &json!({ "name": "A", "starts_at": "x" }),
                None,
                None,
            )
            .unwrap();
        assert_eq!(message.url, "/");
        assert_eq!(message.text, "Beginn x");
    }
}
