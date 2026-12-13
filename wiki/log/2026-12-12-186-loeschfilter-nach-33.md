# [2026-12-12] ingest | Issue #186 nach Merge von #33

`descendants_of` filtert `deleted_at IS NULL` (gelöschter Ast fehlt samt Teilbaum), `ancestors_of` läuft über gelöschte Oberteams hinweg und filtert nur die Ausgabe. Stolperstein: Nach dem Merge fehlte der lokalen Datenbank die Migration `20261211010000`; ohne sie scheitern die `query!`-Makros, `cargo sqlx migrate run --source crates/chronos/migrations` hilft, wenn `chronos migrate` wegen des Offline-Caches nicht baut.
