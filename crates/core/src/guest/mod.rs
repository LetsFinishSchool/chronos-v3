//! Gast-Sitzungen (ADR-008 Abschnitt 4, T2-B): Die erste Antwort über einen Einladungslink legt
//! eine Gast-Person an; ein Cookie-Token und ein persönlicher Rückkehr-Token weisen sie aus. Beide
//! liegen nur als Hash in der Datenbank. Der Gast gilt nur, solange sein Link gilt.
//!
//! Nur [`GuestStore::resolve`] erzeugt Gast-Principals; der Konstruktor von `Principal` bleibt
//! außerhalb des Crates unzugänglich.

mod store;
mod token;

pub use store::{GuestError, GuestStore, LinkPreview};
pub use token::GuestToken;
