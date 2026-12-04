//! Fluent-Kataloge des Servers und Sprachaushandlung.
//!
//! Zuschnitt und erlaubte Abhängigkeiten: `docs/arc42/05-bausteine/02-crate-zuschnitt.md`.

mod catalog;

pub use catalog::{Args, Catalog, Error, Language};
