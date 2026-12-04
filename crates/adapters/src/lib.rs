//! Adapter für die Nachbarsysteme (Identität, KI-Gateway, Ferien, Backup).
//!
//! Zuschnitt und erlaubte Abhängigkeiten: `docs/arc42/05-bausteine/02-crate-zuschnitt.md`.

pub mod identity;

// Placeholder until code uses the dependency (`unused_crate_dependencies`).
use chronos_core as _;
