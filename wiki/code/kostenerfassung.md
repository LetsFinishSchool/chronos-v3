---
title: Kostenerfassung (Tabelle und Typen)
type: code
sources:
  - issue:#314
  - docs/arc42/08-konzepte/K-005-kostenerfassung.md
  - docs/req42/07-randbedingungen/RB-010-kostenzuordnung.md
  - docs/req42/06-qualitaet/QA-009-kostentransparenz.md
  - crates/chronos/migrations/20261218000000_cost_item.sql
  - crates/core/src/costs.rs
  - crates/chronos/tests/cost_item.rs
confidence: hoch
last-verified: 2026-12-18
---

# Kostenerfassung (#314)

Grundlage für F-018: ein Einzelposten je kostenverursachendem Aufruf. Nicht Teil von #314: die Hülle für Adapteraufrufe samt Architekturtest zu Regel 4, Auswertung, Berechtigung „Betreiber“, Limits, Tarife.

## Tabelle `cost_item`
- Spalten: `person_id`/`team_id` (genau eine gesetzt, `CHECK cost_item_attribution` mit `num_nonnulls(...) = 1`), `trigger_name`, `correlation_id` (K-009), `provider`, `unit`, `quantity`, `amount_micro_eur`, `outcome` (`succeeded`/`failed`), `occurred_at`. Mengen und Beträge `>= 0`.
- **Mikro-Euro:** 1 € = 1.000.000, nur EUR (PO 2026-12-18). Fremdwährungen rechnet der Aufrufer vorher um.
- **Kein Fremdschlüssel** auf `person`/`team`: Posten belegen die Anbieterrechnung auch nach `team.purge_expired`.
- **Nur anhängen:** Die Migration entzieht `chronos_app` `UPDATE` und `DELETE` (`REVOKE`). `history` macht das **nicht**; dort gelten die Standardrechte aus `schema_grundlage` (alles). Ein Test belegt den Entzug (SQLSTATE `42501`).

## Typen (`chronos_core::costs`)
- `MicroEur` (nicht negativ, `new` prüft, `checked_add` gibt bei Überlauf `None`), `Attribution::{Person(PersonId), Team(Uuid)}` (kein Standardwert, keine Variante „keine“), `Outcome`, `CostItem`, `CostItemId`, `CostError`.
- `CostRecorder::record` nimmt eine **eigene** Verbindung aus dem Pool, nie die Transaktion einer Operation: Der Anbieteraufruf ist berechnet, auch wenn die Operation zurückrollt. `occurred_at` setzt die Datenbank (`now()`). `Outcome` steht nur im Modul, nicht an der Wurzel (Namenskollision mit `frame::Outcome`).

## Stolpersteine
- `quantity` ist `u64`, die Spalte `bigint`: Werte über `i64::MAX` ergeben `CostError::QuantityOutOfRange`.
- Der Test „bleibt nach Rollback“ hält eine offene Transaktion des Testpools und schreibt über einen zweiten Pool-Zugriff.
- Lokal lief die gemeinsame Datenbank auf Port 54329 mehrerer Worktrees (Absturz „recovery mode“ durch parallele Tests). Eigener Container mit eigenem Port ist sicherer; `cargo run -- migrate` vor `clippy`, sonst scheitert `query_scalar!` in `db.rs`.
- **`CostSink`/`NoopCostSink` (#321):** Kanäle melden kostenverursachende Aufrufe über den Trait `CostSink` (`Cost` ohne Betrag), nicht über `CostRecorder`; der Noop loggt nur, die echte Umsetzung auf `CostRecorder` kommt mit #40.
