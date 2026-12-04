use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use unic_langid::LanguageIdentifier;

/// Alle Sprachen des Servers. Eine neue Sprache braucht ein Verzeichnis `i18n/<sprache>/` und
/// einen Eintrag hier, sonst nichts.
const SOURCES: &[(&str, &str)] = &[
    ("de", include_str!("../../../i18n/de/notifications.ftl")),
    ("en", include_str!("../../../i18n/en/notifications.ftl")),
];

const FALLBACK: &str = "de";

/// Eine Sprache, für die es einen Katalog gibt. Nur ein [`Catalog`] erzeugt sie.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Language(LanguageIdentifier);

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Argumente einer Nachricht (Fluent-Variablen).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Args(Vec<(String, ArgValue)>);

#[derive(Clone, Debug, PartialEq)]
enum ArgValue {
    Text(String),
    Number(f64),
}

impl Args {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(mut self, name: &str, value: impl Into<String>) -> Self {
        self.0.push((name.to_owned(), ArgValue::Text(value.into())));
        self
    }

    /// Zahlen steuern auch die Mehrzahlauswahl (Fluent-Selektor).
    pub fn number(mut self, name: &str, value: impl Into<f64>) -> Self {
        self.0
            .push((name.to_owned(), ArgValue::Number(value.into())));
        self
    }

    fn to_fluent(&self) -> FluentArgs<'_> {
        let mut args = FluentArgs::new();
        for (name, value) in &self.0 {
            match value {
                ArgValue::Text(text) => args.set(name.as_str(), FluentValue::from(text.as_str())),
                ArgValue::Number(number) => args.set(name.as_str(), FluentValue::from(*number)),
            }
        }
        args
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Die Nachricht gibt es weder in der gewählten Sprache noch im Rückfall.
    MessageNotFound { id: String },
    /// Die Nachricht ließ sich nicht vollständig formatieren, etwa weil eine Variable fehlt.
    Format { id: String, details: Vec<String> },
    /// Der Katalog der Fallback-Sprache fehlt oder ein Katalog ist nicht lesbar.
    InvalidCatalog { language: String, details: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MessageNotFound { id } => write!(f, "message `{id}` not found"),
            Self::Format { id, details } => {
                write!(
                    f,
                    "message `{id}` could not be formatted: {}",
                    details.join("; ")
                )
            }
            Self::InvalidCatalog { language, details } => {
                write!(f, "catalog `{language}` is invalid: {details}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Die Fluent-Kataloge aller Sprachen. Lesen ist ohne Sperre von mehreren Tasks aus möglich.
pub struct Catalog {
    languages: Vec<Language>,
    bundles: HashMap<Language, FluentBundle<FluentResource>>,
    fallback: Language,
}

impl Catalog {
    /// Die in das Binary eingebetteten Kataloge.
    ///
    /// # Panics
    /// Wenn ein eingebetteter Katalog nicht lesbar ist; der Paritätstest verhindert das.
    pub fn new() -> Self {
        Self::from_sources(SOURCES).expect("embedded catalogs are valid")
    }

    /// Baut einen Katalog aus `(Sprach-Tag, Fluent-Text)`. Die Fallback-Sprache `de` muss dabei sein.
    pub fn from_sources(sources: &[(&str, &str)]) -> Result<Self, Error> {
        let mut languages = Vec::new();
        let mut bundles = HashMap::new();
        for (tag, source) in sources {
            let invalid = |details: String| Error::InvalidCatalog {
                language: (*tag).to_owned(),
                details,
            };
            let id = LanguageIdentifier::from_str(tag).map_err(|e| invalid(e.to_string()))?;
            let resource = FluentResource::try_new((*source).to_owned())
                .map_err(|(_, errors)| invalid(format!("{errors:?}")))?;
            let mut bundle = FluentBundle::new_concurrent(vec![id.clone()]);
            // Die Isolationszeichen um Variablen würden in E-Mails und Push-Texten als
            // unsichtbare Zeichen mitgesendet.
            bundle.set_use_isolating(false);
            bundle
                .add_resource(resource)
                .map_err(|errors| invalid(format!("{errors:?}")))?;
            let language = Language(id);
            languages.push(language.clone());
            bundles.insert(language, bundle);
        }
        let fallback =
            Language(LanguageIdentifier::from_str(FALLBACK).expect("fallback tag is valid"));
        if !bundles.contains_key(&fallback) {
            return Err(Error::InvalidCatalog {
                language: FALLBACK.to_owned(),
                details: "fallback language has no catalog".to_owned(),
            });
        }
        Ok(Self {
            languages,
            bundles,
            fallback,
        })
    }

    pub fn languages(&self) -> &[Language] {
        &self.languages
    }

    /// Wählt die Sprache für einen Wunsch (BCP-47-Tag): die beste vorhandene, sonst `de`.
    pub fn resolve(&self, requested: Option<&str>) -> Language {
        let Some(requested) = requested.and_then(|tag| LanguageIdentifier::from_str(tag).ok())
        else {
            return self.fallback.clone();
        };
        let available: Vec<&LanguageIdentifier> = self.languages.iter().map(|l| &l.0).collect();
        negotiate_languages(
            &[requested],
            &available,
            None,
            NegotiationStrategy::Filtering,
        )
        .first()
        .and_then(|best| self.languages.iter().find(|language| &language.0 == **best))
        .unwrap_or(&self.fallback)
        .clone()
    }

    /// Formatiert die Nachricht `id` in `language`. Fehlt sie dort, gilt der Katalog `de`.
    pub fn message(&self, language: &Language, id: &str, args: &Args) -> Result<String, Error> {
        let bundle = self
            .bundles
            .get(language)
            .unwrap_or(&self.bundles[&self.fallback]);
        let (bundle, pattern) = match bundle.get_message(id).and_then(|m| m.value()) {
            Some(pattern) => (bundle, pattern),
            None => {
                let fallback = &self.bundles[&self.fallback];
                let pattern = fallback
                    .get_message(id)
                    .and_then(|m| m.value())
                    .ok_or_else(|| Error::MessageNotFound { id: id.to_owned() })?;
                (fallback, pattern)
            }
        };
        let mut errors = Vec::new();
        let fluent_args = args.to_fluent();
        let text = bundle.format_pattern(pattern, Some(&fluent_args), &mut errors);
        if errors.is_empty() {
            Ok(text.into_owned())
        } else {
            Err(Error::Format {
                id: id.to_owned(),
                details: errors.iter().map(ToString::to_string).collect(),
            })
        }
    }
}

impl Default for Catalog {
    fn default() -> Self {
        Self::new()
    }
}
