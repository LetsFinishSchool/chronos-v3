//! Fachbereich „Kosten“: Auswertung der Kostenposten (F-018, K-005). Die Tabelle `cost_item`
//! und das Erfassen liegen in `chronos_core::costs`.

mod summary;

pub use summary::{Attributed, CostSummary, CostSummaryLine, CostSummaryResult, SummarizeCosts};
