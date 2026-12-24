---
title: Nachrichten (Datenmodell und Systemnachrichten)
type: code
sources:
  - issue:#138
  - issue:#426
  - crates/domain/src/messages/record_system.rs
  - crates/worker/src/system_message_consumer.rs
  - crates/chronos/tests/message_system.rs
  - crates/chronos/tests/worker/system_message.rs
  - crates/chronos/migrations/20261224000000_message.sql
  - crates/domain/src/messages/mod.rs
  - crates/chronos/tests/messages_schema.rs
  - crates/chronos/tests/messages.rs
  - crates/domain/src/teams/purge.rs
  - docs/req42/05-modelle/M-001-fachdatenmodell.md
confidence: hoch
last-verified: 2026-12-24
---

# Nachrichten (Tabelle `message`, Modul `messages`)

Datenmodell (#138) und Systemnachrichten (#426, siehe unten); die übrigen Operationen und die Oberfläche folgen mit F-010 (#72, #73, #74, #419, #420). Entscheidung PO 2026-11-27 (Option A) und 2026-12-23. Geräteabos und Übernahme der Bestandsnachrichten (#45, #23) gehören nicht dazu.

- **Tabelle** (Migration `20261224000000_message.sql`): `message (id, appointment_id → appointment, author_id → person, kind, body NULL, params jsonb NULL, event_id bigint NULL, created_at, deleted_at NULL)`. Index `message_appointment_created (appointment_id, created_at, id)` für das seitenweise Lesen. Keine eigenen Löschgruppen-Spalten: Die Bereinigung entfernt die Zeilen mit dem Termin (wie bei [Antworten](antworten.md)).
- **Bedingungen** (`23514`): `message_kind_known` (`user`, `system`); `message_body_length`: Nutzernachricht hat `body` mit 1 bis 2000 Zeichen (`char_length`) **oder** `body IS NULL` bei gesetztem `deleted_at` (Löschen entfernt den Text, der Platzhalter bleibt); `message_system_shape`: Systemnachricht hat `body IS NULL` und `params` als JSON-Objekt (`jsonb_typeof`); `message_deleted_only_user`.
- **Stolperstein CHECK und NULL:** wie bei [Termine](termine.md) verwirft ein CHECK nur `FALSE`. Deshalb steht überall ausdrücklich `IS NOT NULL`/`IS NULL`; ein gelöschter Text zusammen mit `deleted_at IS NULL` fällt sonst durch.
- **`event_id` ist `bigint`, nicht `uuid`** (Abweichung vom Vorschlag im Issue): `outbox.id` ist `bigint`, wie bei `notification.event_id`. Kein Fremdschlüssel; partieller `UNIQUE`-Index `message_event_id_key WHERE event_id IS NOT NULL` (`23505`), damit die Systemnachricht je Ereignis nur einmal entsteht. Importierte Nachrichten (#45) haben `NULL`.
- **Code:** `chronos_domain::messages` mit `MessageId`, `MessageKind`, `Message`, `NewMessage` (Enum `User`/`System`), `MessageCursor`, `insert_message` (`Option<Message>`: `None`, wenn `ON CONFLICT (event_id) WHERE event_id IS NOT NULL DO NOTHING` griff), `find_message` (auch gelöschte, ohne Filter auf den Termin), `list_messages_of_appointment(appointment, before, limit)` (die neuesten `limit` vor dem Cursor `(created_at, id)`, aufsteigend ausgegeben; nächste Seite = erste Nachricht der Seite als Cursor), `BODY_MAX_CHARS`, `validate_body` (trimmt, zählt Unicode-Zeichen, `ValidationError` mit `field = body`, `reason` `empty`/`too_long`, `max`). `insert_message` prüft nicht, die Datenbank schützt.
- **Bereinigung:** `purge_appointments` löscht `message` vor dem Termin; ohne das scheitert der Fremdschlüssel (`23503`) und rollt die ganze Bereinigung zurück. Test in `team_purge.rs`. Verlauf zu Nachrichten gibt es noch nicht; schreibt eine spätere Operation welchen, muss die Bereinigung ihn mit entfernen.
- **Tests:** `messages_schema.rs` (alle Bedingungen, Eindeutigkeit, Fremdschlüssel, Mehrbyte-Text mit genau 2000 Zeichen, gelöschter Text, Systemnachricht ohne `params`, Rechte), `messages.rs` (Kreis, `ON CONFLICT`, Sortierung bei gleicher `created_at`, Cursor-Seiten), Unit-Tests von `validate_body`.

## Systemnachrichten (#426)

Entscheidung PO 2026-12-23: Systemnachrichten entstehen im **Worker aus dem Ereignis**, nicht in der Transaktion der Termin-Operation.

- **Operation** `message.record_system` (`messages/record_system.rs`, `Mode::Write`, `Scope::Rule`, Eingabe `event_id`, Ausgabe `{ recorded }`). Liest das Ereignis aus `outbox` (unbekannt → `not_found`; Art nicht in `SYSTEM_MESSAGE_EVENTS` → `validation_error`, `field = event_id`, `reason = unsupported_event`; Nutzlast ohne `id` → `malformed_payload`) und den Termin **ohne Löschfilter**. Nur eine entfernte Zeile (Bereinigung) ergibt `recorded: false`; ein weich gelöschter Termin bekommt die Nachricht (sie ist nach Wiederherstellen sichtbar). Je Ereignis höchstens eine Zeile: `insert_message` mit `ON CONFLICT (event_id) DO NOTHING`, die Wiederholung liefert `recorded: false` und schreibt keinen Verlauf.
- **`created_at` ist `outbox.created_at`** (`NewMessage::System` hat dafür das Feld `created_at`), damit die Reihenfolge im Termin nicht von der Verarbeitung im Worker abhängt.
- **Parameter** (JSON-Objekt, keine Texte; die Oberfläche übersetzt): `type` = `updated` | `cancelled` | `reinstated`. Bei `updated` `time` (`starts_at`, `ends_at`, `previous_starts_at`, `previous_ends_at`, `time_zone`; RFC 3339 UTC, Ende `null` bei Zeitpunkt) und/oder `location` (`location`, `previous_location`, leer = `null`); beides zugleich in **einer** Nachricht. Auslöser sind `starts_at`/`ends_at` (`TIME_FIELDS`) und `location` (`LOCATION_FIELDS`); Titel, Beschreibung und Art erzeugen nichts (`recorded: false`). Wer ausgelöst hat, steht nicht darin.
- **Stolperstein Stand statt Ereignis:** Die neuen Werte kommen aus dem Termin beim Verarbeiten, das Ereignis nennt nur die alten. Wurde der Termin dazwischen erneut geändert, zeigen zwei Nachrichten denselben neuen Wert. Dafür fügte #426 `previous_location` in die Nutzlast von `appointment.updated` ein (nur bei geändertem Ort). Ältere Ereignisse ohne das Feld bekommen `previous_location: null`, damit sie nicht dauerhaft in der Outbox hängen.
- **Verlauf:** Aktion `message.record_system`, Objekt `message`, Akteur Regel, Korrelations-ID des Ereignisses. Kein Ereignis, daher keine Benachrichtigung (Test zählt `outbox` und `notification`).
- **Worker:** `SystemMessageConsumer` (`crates/worker/src/system_message_consumer.rs`) wie `PlanConsumer`, in `chronos worker` für `SYSTEM_MESSAGE_EVENTS` registriert, neben dem `PlanConsumer`. Schlägt die Operation fehl, bleibt das Ereignis unverarbeitet.
- **Tests:** `message_system.rs` (je Ereignisart, Zeit/Ort/beides, nur Titel/Beschreibung, Wiederholung, Verlauf, gelöschter und entfernter Termin, Reihenfolge nach Ereigniszeit, Fehlerfälle, Schema-Snapshot), `worker/system_message.rs` (Ende-zu-Ende `appointment.cancel` → Nachricht). `message.list` gibt es noch nicht (#422); gelesen wird über `list_messages_of_appointment`.
- **Lokaler Stolperstein:** Läuft schon ein Postgres eines anderen Worktrees auf Port 54329, scheitert `docker compose up`. Er nimmt dieselben Zugangsdaten an; eine eigene Datenbank (`create database …`, `cargo sqlx database setup --source crates/chronos/migrations`) vermeidet, dass fremde Migrationsstände kollidieren.
