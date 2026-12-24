---
title: Nachrichten (Datenmodell)
type: code
sources:
  - issue:#138
  - crates/chronos/migrations/20261224000000_message.sql
  - crates/domain/src/messages/mod.rs
  - crates/chronos/tests/messages_schema.rs
  - crates/chronos/tests/messages.rs
  - crates/domain/src/teams/purge.rs
  - docs/req42/05-modelle/M-001-fachdatenmodell.md
confidence: hoch
last-verified: 2026-12-23
---

# Nachrichten (Tabelle `message`, Modul `messages`)

Nur Datenmodell; Operationen und Oberfläche folgen mit F-010 (#72, #73, #74, #419, #420). Entscheidung PO 2026-11-27 (Option A) und 2026-12-23. Geräteabos und Übernahme der Bestandsnachrichten (#45, #23) gehören nicht dazu.

- **Tabelle** (Migration `20261224000000_message.sql`): `message (id, appointment_id → appointment, author_id → person, kind, body NULL, params jsonb NULL, event_id bigint NULL, created_at, deleted_at NULL)`. Index `message_appointment_created (appointment_id, created_at, id)` für das seitenweise Lesen. Keine eigenen Löschgruppen-Spalten: Die Bereinigung entfernt die Zeilen mit dem Termin (wie bei [Antworten](antworten.md)).
- **Bedingungen** (`23514`): `message_kind_known` (`user`, `system`); `message_body_length`: Nutzernachricht hat `body` mit 1 bis 2000 Zeichen (`char_length`) **oder** `body IS NULL` bei gesetztem `deleted_at` (Löschen entfernt den Text, der Platzhalter bleibt); `message_system_shape`: Systemnachricht hat `body IS NULL` und `params` als JSON-Objekt (`jsonb_typeof`); `message_deleted_only_user`.
- **Stolperstein CHECK und NULL:** wie bei [Termine](termine.md) verwirft ein CHECK nur `FALSE`. Deshalb steht überall ausdrücklich `IS NOT NULL`/`IS NULL`; ein gelöschter Text zusammen mit `deleted_at IS NULL` fällt sonst durch.
- **`event_id` ist `bigint`, nicht `uuid`** (Abweichung vom Vorschlag im Issue): `outbox.id` ist `bigint`, wie bei `notification.event_id`. Kein Fremdschlüssel; partieller `UNIQUE`-Index `message_event_id_key WHERE event_id IS NOT NULL` (`23505`), damit die Systemnachricht je Ereignis nur einmal entsteht. Importierte Nachrichten (#45) haben `NULL`.
- **Code:** `chronos_domain::messages` mit `MessageId`, `MessageKind`, `Message`, `NewMessage` (Enum `User`/`System`), `MessageCursor`, `insert_message` (`Option<Message>`: `None`, wenn `ON CONFLICT (event_id) WHERE event_id IS NOT NULL DO NOTHING` griff), `find_message` (auch gelöschte, ohne Filter auf den Termin), `list_messages_of_appointment(appointment, before, limit)` (die neuesten `limit` vor dem Cursor `(created_at, id)`, aufsteigend ausgegeben; nächste Seite = erste Nachricht der Seite als Cursor), `BODY_MAX_CHARS`, `validate_body` (trimmt, zählt Unicode-Zeichen, `ValidationError` mit `field = body`, `reason` `empty`/`too_long`, `max`). `insert_message` prüft nicht, die Datenbank schützt.
- **Bereinigung:** `purge_appointments` löscht `message` vor dem Termin; ohne das scheitert der Fremdschlüssel (`23503`) und rollt die ganze Bereinigung zurück. Test in `team_purge.rs`. Verlauf zu Nachrichten gibt es noch nicht; schreibt eine spätere Operation welchen, muss die Bereinigung ihn mit entfernen.
- **Tests:** `messages_schema.rs` (alle Bedingungen, Eindeutigkeit, Fremdschlüssel, Mehrbyte-Text mit genau 2000 Zeichen, gelöschter Text, Systemnachricht ohne `params`, Rechte), `messages.rs` (Kreis, `ON CONFLICT`, Sortierung bei gleicher `created_at`, Cursor-Seiten), Unit-Tests von `validate_body`.
