//! Fachbereich „Änderungsverlauf“: Lesen des Verlaufs je Team und Termin (K-004). Geschrieben
//! wird er vom Rahmen (`record_change`), nicht von diesem Modul.

mod list;

pub use list::{
    HistoryActor, HistoryActorKind, HistoryEntry, HistoryList, HistoryPage, HistorySubject,
    ListHistory,
};
