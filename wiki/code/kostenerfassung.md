---
title: Kostenerfassung (Tabelle und Typen)
type: code
description: "Tabelle `cost_item` (Mikro-Euro), `chronos_core::costs` mit `CostRecorder` und die Kostenoperationen."
sources:
  - issue:#314
  - issue:#316
  - issue:#322
  - issue:#324
  - issue:#504
  - docs/arc42/08-konzepte/K-005-kostenerfassung.md
  - docs/req42/07-randbedingungen/RB-010-kostenzuordnung.md
  - docs/req42/06-qualitaet/QA-009-kostentransparenz.md
  - crates/chronos/migrations/20261218000000_cost_item.sql
  - crates/core/src/costs.rs
  - crates/chronos/tests/cost_item.rs
  - crates/chronos/tests/cost_metered.rs
  - crates/chronos/tests/architecture.rs
  - crates/domain/src/costs/summary.rs
  - crates/chronos/tests/cost_summary.rs
  - crates/domain/src/costs/list.rs
  - crates/domain/src/costs/trace.rs
  - crates/chronos/tests/cost_list.rs
  - crates/chronos/tests/cost_trace.rs
  - crates/chronos/tests/cost_sample.rs
  - crates/chronos/tests/cost_sink.rs
  - crates/chronos/src/cost_config.rs
confidence: hoch
last-verified: 2026-12-24
---

# Kostenerfassung (#314)

Grundlage für F-018: ein Einzelposten je kostenverursachendem Aufruf. Nicht Teil von #314 (Hülle: siehe unten, #316): Auswertung, Berechtigung „Betreiber“, Limits, Tarife.

## Tabelle `cost_item`
- Spalten: `person_id`/`team_id` (genau eine gesetzt, `CHECK cost_item_attribution` mit `num_nonnulls(...) = 1`), `trigger_name`, `correlation_id` (K-009), `provider`, `unit`, `quantity`, `amount_micro_eur`, `outcome` (`succeeded`/`failed`), `occurred_at`. Mengen und Beträge `>= 0`.
- **Mikro-Euro:** 1 € = 1.000.000, nur EUR (PO 2026-12-18). Fremdwährungen rechnet der Aufrufer vorher um.
- **Kein Fremdschlüssel** auf `person`/`team`: Posten belegen die Anbieterrechnung auch nach `team.purge_expired`.
- **Nur anhängen:** Die Migration entzieht `chronos_app` `UPDATE` und `DELETE` (`REVOKE`). `history` macht das **nicht**; dort gelten die Standardrechte aus `schema_grundlage` (alles). Ein Test belegt den Entzug (SQLSTATE `42501`).

## Typen (`chronos_core::costs`)
- `MicroEur` (nicht negativ, `new` prüft, `checked_add` gibt bei Überlauf `None`), `Attribution::{Person(PersonId), Team(Uuid)}` (kein Standardwert, keine Variante „keine“), `Outcome`, `CostItem`, `CostItemId`, `CostError`.
- `CostRecorder::record` nimmt eine **eigene** Verbindung aus dem Pool, nie die Transaktion einer Operation: Der Anbieteraufruf ist berechnet, auch wenn die Operation zurückrollt. `occurred_at` setzt die Datenbank (`now()`). `Outcome` steht nur im Modul, nicht an der Wurzel (Namenskollision mit `frame::Outcome`).

## Hülle `CostRecorder::metered` (#316)
- `metered(meta, call)`: `call` ist ein Future, das `Metered<T, E>` liefert: `Succeeded { value, billing }` (immer berechnet) oder `Failed { error, billing: Option<Billing> }` (`None` = nicht berechnet, kein Posten). Gebucht wird als `Succeeded` oder `Failed`.
- Rückgabe `Settled { result, booking }`: Ergebnis des Aufrufs unverändert, daneben `booking: Result<Option<CostItemId>, CostError>`. Scheitert das Buchen, steht `tracing::error!` mit `correlation_id` im Log und der Aufrufer bekommt beides.
- `CallMeta` hat keinen Standardwert, `attribution` ist Pflichtfeld (`compile_fail,E0063`-Doctest). `Billing` trägt Menge und `MicroEur`; Fremdwährung rechnet der Aufrufer um.
- **Architekturtest** `cost_causing_clients_are_only_used_through_the_hull`: In `crates/channels/src` und `crates/adapters/src/ai` (fehlende Verzeichnisse werden übersprungen) darf eine Datei `reqwest::`, `lettre::`, `web_push` nur nutzen, wenn sie selbst `metered(` aufruft. Reine Textsuche nach Entfernen der Kommentare, kein Beweis (erkennt nicht, ob der Client wirklich innerhalb der Hülle läuft). Gegenprobe: `reqwest::`-Aufruf in `channels/src` eingebaut, Test schlug fehl.
- Den Test des Buchungsfehlers löst `quantity: u64::MAX` aus (`QuantityOutOfRange`), ohne die Datenbank zu manipulieren.

## Operation `cost.summary` (#322)
- `crates/domain/src/costs/summary.rs`, `MODE` `Read`, `Scope::Operator` (Nicht-Betreiber, Gast, Regel: `not_found`; über HTTP 404, ohne Sitzung 401).
- Parameter `from`, `to` (RFC 3339, halboffen `[from, to)`, `to` vor `from` oder unlesbar: `validation_error` mit `field`), optional `provider`. Ausgabe `lines` (`kind` `person`/`team`, `id`, `count`, `total_micro_eur`; Betrag absteigend) und `total_micro_eur`. Alle Posten zählen, auch `failed`.
- Summe je Zeile in SQL (`sum(...)::bigint`): Überlauf wirft SQLSTATE `22003`, den die Operation auf `internal` abbildet; die Gesamtsumme läuft über `MicroEur::checked_add`.
- Zeitgrenzen gehen als Mikrosekunden mit der exakten SQL-Form aus [Zeitgrundlage](zeit.md) an die Abfrage; die Parameter brauchen `$n::bigint`, sonst leitet sqlx `int4` ab.
- Über HTTP ist ein Betreiber im Test-Modus nicht erreichbar (`test_operator` gibt es nur im Rahmen); der HTTP-Test belegt nur 404/401. Betreiber über HTTP folgt mit dem Login-Pfad (#320).
- Tests: `crates/chronos/tests/cost_summary.rs`. Nicht Teil: Einzelposten, Oberfläche, Limits.

## Operationen `cost.list` und `cost.trace` (#324)
- **`cost.list`** (`Read`, `Scope::Operator`, `list.rs`): `from`/`to` Pflicht wie bei `cost.summary`, optional `kind`+`id` (nur zusammen, sonst `validation_error` mit `field` `kind`/`id`), `provider`, `limit` (Standard 50, 1 bis 200, sonst `validation_error` `limit`), `cursor`. Sortierung `occurred_at DESC, id DESC`; der Cursor ist `{occurred_at, id}` (Zeile der letzten Seite, Zeilenvergleich `(occurred_at, id) < (...)` in SQL), `next_cursor` fehlt auf der letzten Seite (es werden `limit + 1` Zeilen geholt). Eine Zeile: `CostEntry` (`entry.rs`) mit `attribution {kind, id}`, `outcome`, `occurred_at` als RFC 3339 mit Mikrosekunden.
- **`cost.trace`** (`trace.rs`): Parameter `id`; unbekannt `not_found`. Ausgabe `item`, `history` (Aktion, Objektart, Objekt, Akteur, Zeit) und `events` (Name, Zeit, **ohne** Nutzlast), beide mit derselben `correlation_id`, älteste zuerst; leere Listen, wenn nichts passt.
- **Stichprobe QA-009:** `crates/chronos/tests/cost_sample.rs` führt zehn echte `appointment.create` aus, bucht je einen Posten über `CostRecorder` (einer `Failed`) und prüft Rückführung und Summe über mehrere Seiten von `cost.list`.
- Neue Operationen stehen in `tests/cli.rs` (`schema_lists_the_registered_operations`) sortiert in der Namensliste.

## Stolpersteine
- `quantity` ist `u64`, die Spalte `bigint`: Werte über `i64::MAX` ergeben `CostError::QuantityOutOfRange`.
- Der Test „bleibt nach Rollback“ hält eine offene Transaktion des Testpools und schreibt über einen zweiten Pool-Zugriff.
- Lokal lief die gemeinsame Datenbank auf Port 54329 mehrerer Worktrees (Absturz „recovery mode“ durch parallele Tests). Eigener Container mit eigenem Port ist sicherer; `cargo run -- migrate` vor `clippy`, sonst scheitert `query_scalar!` in `db.rs`.
- **`CostSink` (#321, #504):** Kanäle melden kostenverursachende Aufrufe über den Trait `CostSink` (`metered`, dieselbe Form wie `CostRecorder::metered`), nicht über `CostRecorder`. `NoopCostSink` führt den Aufruf aus, loggt und bucht nichts; er dient nur noch Tests ohne Datenbank.

## Senke und Tarif im Worker (#504)
- **`RecordingCostSink`** (`core::costs`): umhüllt `CostRecorder` und `Tariffs`, setzt den Betrag der Kanalmeldung (Menge 1, Betrag 0) aus dem Tarif ein und ruft `CostRecorder::metered`. `Failed { billing: None }` (Verbindungs-/Zeitfehler) wird nicht gebucht; Buchungsfehler loggt die Hülle, die Zustellung bleibt `delivered`.
- **`Tariffs`:** Zuordnung `(Anbieter, Einheit) → MicroEur`, `FromStr` für `smtp/email=1000,web-push/push=0`. Fehlender Eintrag zählt 0 (es wird trotzdem gebucht). Doppelte Paare, negative oder nicht ganzzahlige Preise, leerer Anbieter/leere Einheit sind Fehler; `InvalidTariffs` enthält nie die Eingabe.
- **Konfiguration:** `CHRONOS_COST_TARIFFS` (`chronos/src/cost_config.rs`, Fehler nennt die Variable, nie den Wert). Anbieternamen wie in den Kanälen: `smtp`/`email`, `web-push`/`push` (nicht `webpush`).
- **Verdrahtung:** `worker()` legt den Pool jetzt **vor** den Kanälen an (`ensure_schema`), weil die Senke ihn braucht; `email_channel` und `push_config::load` sind generisch über `CostSink`. Zuordnung bleibt der Empfänger (`Charge::team = None`).
- **Helm:** `costs.tariffs` (Karte `anbieter/einheit: mikroeuro`, Standard leer) rendert `CHRONOS_COST_TARIFFS` in `templates/worker.yaml` nur bei gesetztem Wert. Staging und prod tragen nichts ein (PO 2026-12-24: E-Mail bleibt auf staging bei 0, ein echter Wert kommt mit prod).
- **Test:** `crates/chronos/tests/cost_sink.rs` mit dem echten `EmailChannel` gegen den SMTP-Mock (`test-support`): Erfolg, 4xx/5xx als `failed`, Verbindungsfehler ohne Posten, nicht erreichbare Datenbank, `cost.list`/`cost.trace`.
