# [2026-12-04] ingest | #144 Lockdatei: yanked Crates
`cargo deny` scheiterte auf `main` an yanked `sha2 0.11.2` und `pin-project-lite 0.2.18`. Behoben mit `cargo update -p <crate>` (Patch-Updates), auf Wunsch des Nutzers im PR zu #144. Yanked-Meldungen nennen den Befehl selbst; nach dem Update erneut `cargo deny check`, weil danach die nächste yanked Crate auftauchen kann.
