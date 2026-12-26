---
title: Änderungsverlauf lesen (history.list)
type: code
description: "Operation `history.list`: Eingabe, Berechtigung, Inhalt für Team und Termin, Abfrage mit `UNION ALL` und Stolpersteine."
sources:
  - issue:#414
  - docs/arc42/08-konzepte/K-004-aenderungsverlauf-und-rueckgaengig.md
  - docs/req42/05-modelle/M-002-berechtigungen.md
  - crates/domain/src/history/list.rs
  - crates/chronos/tests/history_list.rs
confidence: hoch
last-verified: 2026-12-24
---

# Änderungsverlauf lesen (`history.list`)

Lesende Operation (`Mode::Read`, `Scope::Authenticated`) in `crates/domain/src/history/list.rs`. Sie schreibt weder `history` noch `outbox` (Test `reading_writes_no_history_and_no_event`). Das Schreiben des Verlaufs steht in [Operationsrahmen](operationsrahmen.md).

## Vertrag
- **Eingabe:** `subject` als Enum `{ "team": id }` oder `{ "appointment": id }` (genau eines; sonst `invalid_params`), `before` (Cursor, `i64`, die `id` des letzten gelieferten Eintrags), `limit` (Standard 50, 1 bis 100; außerhalb **`validation_error`** auf `limit`, nicht begrenzt).
- **Berechtigung:** Mitglied des lebenden Teams nach `is_member` (eigene Zeile, keine Vererbung seit #481); bei einem Termin Mitglied seines Teams. Nichtmitglied, Gast, Mitglied nur eines Oberteams, gelöschtes Team oder Termin und unbekannte Kennung ergeben `not_found` ohne Parameter. Die Prüfung läuft **vor** der Prüfung von `limit` (Muster `message.list`).
- **Inhalt:** Team: `object_kind = 'team'` und `object_id` = Team, dazu `appointment` und `response` aller Termine des Teams (auch gelöschter), nicht die der Unter-Teams. Termin: `appointment` und `response` mit `object_id` = Termin. `response`-Einträge tragen die **Terminkennung** als `object_id`.
- **Ausgabe je Eintrag:** `id`, `occurred_at` (RFC 3339, UTC), `action` (Text), `object_kind`, `object_id`, `object_name` (Teamname oder Termintitel, bei `response` der Titel; `null` nur bei nicht mehr auflösbarem Objekt), `actor { id, kind, display_name }`, `bundle_id`. Seite: `entries` (neueste zuerst), `truncated`, `next_before` (immer im Schema, `null` ohne weitere Seite).
- **Kein Zustand:** Art der Änderung ist allein `action` (K-004). `response.set` ist der Name, solange Task #440 (`response.accepted`/`declined`) nicht gemergt ist; die Operation reicht `action` als Text durch.

## Abfrage und Index
Team-Verlauf als `UNION ALL` aus Team- und Terminzweig statt `OR`: beide nutzen `history_object_idx (object_kind, object_id, id)` (Prüfung mit `EXPLAIN (ANALYZE)` bei 200 000 Zeilen: zwei Index-Only-Scans, 1 ms). Ein `limit + 1` lädt die Seite, die Namen werden nur für die Seite aufgelöst.

## Stolpersteine
- Beim Einrichten war `main` zweimal rot: `Change.bundle_id` fehlte in sechs Aufrufen (nach #34 gemergt) und die Migrationsversion `20261223000002` stand doppelt; `history_indexes` heißt seitdem `20261223000003_history_indexes.sql`.
- Die Wiederherstellung (`*.restore`) gibt es noch nicht; der Test legt den Eintrag von Hand an.
- Die zwei `match`-Zweige mit je einer `async fn` haben verschiedene Typen: einzeln mit `.await` abwarten.
