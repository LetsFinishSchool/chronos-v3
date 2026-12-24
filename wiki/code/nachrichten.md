---
title: Nachrichten (Datenmodell)
type: code
sources:
  - issue:#138
  - issue:#423
  - crates/domain/src/messages/post.rs
  - crates/domain/src/messages/entry.rs
  - crates/chronos/tests/message_post.rs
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

Nur Datenmodell; Operationen und Oberfläche folgen mit F-010 (#72, #73, #74, #419, #420). Entscheidung PO 2026-11-27 (Option A) und 2026-12-23. Geräteabos und Übernahme der Bestandsnachrichten (#45, #23) gehören nicht dazu.

- **Tabelle** (Migration `20261224000000_message.sql`): `message (id, appointment_id → appointment, author_id → person, kind, body NULL, params jsonb NULL, event_id bigint NULL, created_at, deleted_at NULL)`. Index `message_appointment_created (appointment_id, created_at, id)` für das seitenweise Lesen. Keine eigenen Löschgruppen-Spalten: Die Bereinigung entfernt die Zeilen mit dem Termin (wie bei [Antworten](antworten.md)).
- **Bedingungen** (`23514`): `message_kind_known` (`user`, `system`); `message_body_length`: Nutzernachricht hat `body` mit 1 bis 2000 Zeichen (`char_length`) **oder** `body IS NULL` bei gesetztem `deleted_at` (Löschen entfernt den Text, der Platzhalter bleibt); `message_system_shape`: Systemnachricht hat `body IS NULL` und `params` als JSON-Objekt (`jsonb_typeof`); `message_deleted_only_user`.
- **Stolperstein CHECK und NULL:** wie bei [Termine](termine.md) verwirft ein CHECK nur `FALSE`. Deshalb steht überall ausdrücklich `IS NOT NULL`/`IS NULL`; ein gelöschter Text zusammen mit `deleted_at IS NULL` fällt sonst durch.
- **`event_id` ist `bigint`, nicht `uuid`** (Abweichung vom Vorschlag im Issue): `outbox.id` ist `bigint`, wie bei `notification.event_id`. Kein Fremdschlüssel; partieller `UNIQUE`-Index `message_event_id_key WHERE event_id IS NOT NULL` (`23505`), damit die Systemnachricht je Ereignis nur einmal entsteht. Importierte Nachrichten (#45) haben `NULL`.
- **Code:** `chronos_domain::messages` mit `MessageId`, `MessageKind`, `Message`, `NewMessage` (Enum `User`/`System`), `MessageCursor`, `insert_message` (`Option<Message>`: `None`, wenn `ON CONFLICT (event_id) WHERE event_id IS NOT NULL DO NOTHING` griff), `find_message` (auch gelöschte, ohne Filter auf den Termin), `list_messages_of_appointment(appointment, before, limit)` (die neuesten `limit` vor dem Cursor `(created_at, id)`, aufsteigend ausgegeben; nächste Seite = erste Nachricht der Seite als Cursor), `BODY_MAX_CHARS`, `validate_body` (trimmt, zählt Unicode-Zeichen, `ValidationError` mit `field = body`, `reason` `empty`/`too_long`, `max`). `insert_message` prüft nicht, die Datenbank schützt.
- **Bereinigung:** `purge_appointments` löscht `message` vor dem Termin; ohne das scheitert der Fremdschlüssel (`23503`) und rollt die ganze Bereinigung zurück. Test in `team_purge.rs`. Den Verlauf der Nachrichten (`object_kind = 'message'`, Objekt = Nachricht) löscht die Bereinigung vor den Nachrichten (#423); jede weitere Operation mit Verlauf zu Nachrichten bleibt damit abgedeckt, solange sie die Nachricht als Objekt nimmt.
- **Tests:** `messages_schema.rs` (alle Bedingungen, Eindeutigkeit, Fremdschlüssel, Mehrbyte-Text mit genau 2000 Zeichen, gelöschter Text, Systemnachricht ohne `params`, Rechte), `messages.rs` (Kreis, `ON CONFLICT`, Sortierung bei gleicher `created_at`, Cursor-Seiten), Unit-Tests von `validate_body`.

## Operation `message.post` (#423)

- **Code:** `messages/post.rs` (`MessagePost`, `Mode::Write`, Scope `Authenticated`), Eingabe `appointment_id`, `body`; Ausgabe `MessageEntry` aus `messages/entry.rs` (`id`, `kind`, `author` `{id, display_name}` nullable, `body`, `params`, `created_at`, `deleted`, `mine`). `MessageEntry::new(message, author_name, caller)` ist für `message.list` (#422) gedacht; wer zuerst merged, legt den Typ an, der andere gleicht an.
- **Ablauf:** Team des lebenden Termins lesen, `lock_member_team_shared` (sonst `not_found`, auch für Gäste, Geschwister-Team, gelöschte Termine und Teams), `SELECT … FOR SHARE` auf den Termin, dann Regeln, dann `validate_body`. Die Reihenfolge Berechtigung, Termin-Zustand, Text ist getestet (ungültiger Text bei Fremden bleibt `not_found`, bei abgesagtem Termin `cancelled`).
- **Regeln:** `status = 'cancelled'` → `validation_error` `field: appointment`, `reason: cancelled`; `COALESCE(ends_at, starts_at) < now()` → `ended` (`now()` je Transaktion, ein laufendes Treffen nimmt noch an, eine Frist nur bis zu ihrem Zeitpunkt). Abgesagt geht vor vorbei.
- **Verlauf und Ereignis:** `record_change` Aktion `message.post`, Objekt `message` mit der Kennung der Nachricht. Der Verlauf speichert seit #173 keinen Zustand, die Zuordnung zum Termin steht in `message`. Ereignis `message.posted` mit `id`, `appointment_id`, `team_id`, **kein Text** in beiden (Test sucht den Text in `history` und `outbox`). Kein Verbraucher: Benachrichtigung ist ein eigener Task.
- **Tests:** `message_post.rs` (Anlegen, Unter-Team, `not_found`-Fälle mit gültigem und ungültigem Text, `cancelled`/`ended`, laufend und Frist, 2000/2001 Zeichen mit Mehrbyte, leer, Rollback über Trigger auf `outbox`, Probelauf, Warten auf festgehaltenes Absagen/Löschen, parallel mit `appointment.cancel|delete` und `team.delete`, Schema-Snapshot), `cli.rs`, `team_purge.rs` (Verlauf der Nachrichten).
