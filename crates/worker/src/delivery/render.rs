//! Texte der Benachrichtigungen in der Sprache und Zeitzone des Empfängers (K-007). Die
//! Domäne liefert nur Art und Parameter; hier entsteht der Text.

use chronos_channels::Message;
use chronos_core::time::{self, Timestamp};
use chronos_i18n::{Args, Catalog, Error as CatalogError};
use serde_json::Value;

/// Zeitzone, wenn die Person keine eingestellt hat (K-007: Standard Europe/Berlin).
pub const DEFAULT_TIME_ZONE: &str = "Europe/Berlin";

/// Parameter, deren Name so endet, enthalten einen UTC-Zeitpunkt (RFC 3339) und werden
/// formatiert: in der Zone, die der Parameter `time_zone` nennt (mit Zonenkürzel), sonst in der
/// Zeitzone des Empfängers. Ein Zähler dahinter (`starts_at_2`) gilt ebenso: Fluent kennt keine
/// Listen, eine Nachricht über mehrere Termine nummeriert ihre Parameter.
const TIMESTAMP_SUFFIX: &str = "_at";

/// Name des Parameters mit der Zone, in der die Zeitpunkte der Nachricht zu lesen sind. Ein
/// Termin nennt so seine eigene Zone: Der Server kennt die Zone der Person nicht, nur der
/// Browser (K-007).
const EVENT_ZONE_PARAM: &str = "time_zone";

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
    /// Öffentliche Adresse der Instanz ohne Schrägstrich am Ende, als Argument `public_url` für
    /// Links in Mails (die `url` der Parameter ist ein Pfad). Leer, wenn sie nicht bekannt ist.
    public_url: String,
}

impl Renderer {
    pub const fn new(catalog: Catalog) -> Self {
        Self {
            catalog,
            public_url: String::new(),
        }
    }

    #[must_use]
    pub fn with_public_url(mut self, public_url: &str) -> Self {
        self.public_url = public_url.trim_end_matches('/').to_owned();
        self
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
        let zone = params
            .get(EVENT_ZONE_PARAM)
            .and_then(Value::as_str)
            .and_then(|name| time::zone(name).ok())
            .map(|zone| (zone, true))
            .or_else(|| {
                time_zone
                    .and_then(|name| time::zone(name).ok())
                    .or_else(|| time::zone(DEFAULT_TIME_ZONE).ok())
                    .map(|zone| (zone, false))
            });
        let english = language.to_string().starts_with("en");
        let args =
            arguments(params, zone.as_ref(), english).text("public_url", self.public_url.clone());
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
                .filter(|url| is_relative_path(url))
                .unwrap_or(DEFAULT_URL)
                .to_owned(),
        })
    }
}

/// Nur Pfade der eigenen Seite: `//host` und `https://…` würden aus der App hinausführen.
fn is_relative_path(url: &str) -> bool {
    url.starts_with('/') && !url.starts_with("//") && !url.contains('\\')
}

/// Zone und Angabe, ob das Zonenkürzel angehängt wird.
type FormatZone = (time::TimeZone, bool);

fn arguments(params: &Value, zone: Option<&FormatZone>, english: bool) -> Args {
    let mut args = Args::new();
    let Some(object) = params.as_object() else {
        return args;
    };
    for (name, value) in object {
        match value {
            Value::String(text) => {
                let formatted = is_timestamp_name(name)
                    .then(|| local_time(text, zone?, english))
                    .flatten();
                args = args.text(name, formatted.unwrap_or_else(|| text.clone()));
            }
            Value::Bool(flag) => args = args.text(name, flag.to_string()),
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

fn is_timestamp_name(name: &str) -> bool {
    let without_counter = name
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .trim_end_matches('_');
    without_counter.ends_with(TIMESTAMP_SUFFIX)
}

fn local_time(text: &str, (zone, with_abbreviation): &FormatZone, english: bool) -> Option<String> {
    let instant: Timestamp = text.parse().ok()?;
    let format = match (english, with_abbreviation) {
        (true, false) => "%Y-%m-%d %H:%M",
        (true, true) => "%Y-%m-%d %H:%M %Z",
        (false, false) => "%d.%m.%Y, %H:%M",
        (false, true) => "%d.%m.%Y, %H:%M %Z",
    };
    Some(
        instant
            .to_zoned_datetime(zone.clone())
            .strftime(format)
            .to_string(),
    )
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
    fn a_time_zone_parameter_wins_over_the_recipient_and_adds_the_abbreviation() {
        let params = json!({
            "name": "Ada",
            "starts_at": "2026-07-01T16:30:00Z",
            "time_zone": "America/New_York",
        });
        let text = |language, zone| {
            renderer()
                .render("test.happened", &params, Some(language), zone)
                .unwrap()
                .text
        };

        assert_eq!(
            text("en", Some("Asia/Tokyo")),
            "Starts 2026-07-01 12:30 EDT"
        );
        assert_eq!(text("de", None), "Beginn 01.07.2026, 12:30 EDT");
    }

    #[test]
    fn only_paths_of_the_own_site_are_accepted_as_url() {
        let url = |url: &str| {
            renderer()
                .render(
                    "test.happened",
                    &json!({ "name": "A", "starts_at": "x", "url": url }),
                    None,
                    None,
                )
                .unwrap()
                .url
        };

        assert_eq!(url("/termine/1"), "/termine/1");
        for foreign in [
            "https://evil.example/",
            "//evil.example",
            "termine/1",
            "/\\evil",
        ] {
            assert_eq!(url(foreign), "/", "{foreign}");
        }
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

    fn reminder(count: u64, stage: &str) -> Value {
        let mut params = json!({
            "count": count,
            "more": count.saturating_sub(3),
            "stage": stage,
            "url": "/termine",
        });
        for index in 1..=count.min(3) {
            params[format!("title_{index}")] = json!(format!("Probe {index}"));
            params[format!("starts_at_{index}")] = json!("2027-03-10T17:00:00Z");
        }
        params
    }

    fn reminder_text(count: u64, stage: &str, language: &str) -> (String, String) {
        let message = Renderer::new(Catalog::new())
            .render(
                "response.reminder",
                &reminder(count, stage),
                Some(language),
                Some("Europe/Berlin"),
            )
            .unwrap();
        (message.subject, message.text)
    }

    #[test]
    fn a_reminder_for_one_appointment_names_it_and_the_time_in_the_zone_of_the_recipient() {
        let (title, body) = reminder_text(1, "week", "de");

        assert_eq!(title, "Bitte antworten: Probe 1");
        assert!(body.contains("„Probe 1“"), "{body}");
        assert!(body.contains("10.03.2027, 18:00"), "{body}");
        assert!(body.contains("innerhalb der nächsten Woche"), "{body}");
        let (title, body) = reminder_text(1, "days3", "en");
        assert_eq!(title, "Please reply: Probe 1");
        assert!(body.contains("2027-03-10 18:00"), "{body}");
        assert!(body.contains("within the next three days"), "{body}");
    }

    #[test]
    fn a_reminder_for_several_appointments_lists_up_to_three_and_counts_the_rest() {
        let (title, two) = reminder_text(2, "week", "de");
        assert_eq!(title, "2 Termine warten auf deine Antwort");
        assert!(
            two.contains("„Probe 2“") && !two.contains("Probe 3"),
            "{two}"
        );

        let (_, three) = reminder_text(3, "week", "de");
        assert!(
            three.contains("„Probe 3“") && !three.contains("weitere"),
            "{three}"
        );

        let (_, four) = reminder_text(4, "days3", "de");
        assert!(four.contains("und ein weiterer Termin."), "{four}");
        assert!(four.contains("in den nächsten drei Tagen"), "{four}");

        let (_, six) = reminder_text(6, "week", "de");
        assert!(six.contains("und 3 weitere Termine."), "{six}");
        let (title, six) = reminder_text(6, "week", "en");
        assert_eq!(title, "6 appointments are waiting for your reply");
        assert!(six.contains("and 3 more appointments."), "{six}");
        let (_, four) = reminder_text(4, "week", "en");
        assert!(four.contains("and one more appointment."), "{four}");
    }

    #[test]
    fn a_counter_behind_the_suffix_still_marks_a_time() {
        assert!(is_timestamp_name("starts_at"));
        assert!(is_timestamp_name("starts_at_2"));
        assert!(!is_timestamp_name("title_2"));
        assert!(!is_timestamp_name("stage"));
    }
}
