---
title: Nachrichten (Datenmodell, Lesen und Systemnachrichten)
type: code
description: "Tabellen `message` und `message_report` mit den Operationen zum Schreiben, Lesen, Löschen und Melden sowie Systemnachrichten."
sources:
  - issue:#138
  - issue:#423
  - issue:#201
  - issue:#426
  - crates/domain/src/messages/record_system.rs
  - crates/worker/src/system_message_consumer.rs
  - crates/chronos/tests/message_system.rs
  - crates/chronos/tests/worker/system_message.rs
  - crates/domain/src/messages/post.rs
  - crates/chronos/tests/message_post.rs
  - crates/chronos/migrations/20261224000000_message.sql
  - crates/domain/src/messages/mod.rs
  - crates/domain/src/messages/list.rs
  - crates/chronos/tests/message_list.rs
  - issue:#422
  - issue:#428
  - issue:#424
  - crates/domain/src/messages/delete.rs
  - crates/chronos/tests/message_delete.rs
  - issue:#427
  - crates/chronos/migrations/20261224010000_message_report.sql
  - crates/domain/src/messages/report.rs
  - crates/chronos/tests/message_report.rs
  - crates/chronos/tests/message_report_schema.rs
  - crates/chronos/tests/messages_schema.rs
  - crates/chronos/tests/messages.rs
  - crates/domain/src/teams/purge.rs
  - docs/req42/05-modelle/M-001-fachdatenmodell.md
confidence: hoch
last-verified: 2026-12-25
---

# Nachrichten (Tabelle `message`, Modul `messages`)

Gesamtbild: Datenmodell (#138), Lesen mit `message.list` (#422), Löschen mit `message.delete` (#428) und Systemnachrichten aus Termin-Ereignissen (#426, unten); Schreiben, Melden und Oberfläche folgen mit F-010 (#72, #73, #74, #419, #420). Entscheidung PO 2026-11-27 (Option A) und 2026-12-23. Geräteabos und Übernahme der Bestandsnachrichten (#45, #23) gehören nicht dazu.

- **Tabelle** (Migration `20261224000000_message.sql`): `message (id, appointment_id → appointment, author_id → person, kind, body NULL, params jsonb NULL, event_id bigint NULL, created_at, deleted_at NULL)`. Index `message_appointment_created (appointment_id, created_at, id)` für das seitenweise Lesen. Keine eigenen Löschgruppen-Spalten: Die Bereinigung entfernt die Zeilen mit dem Termin (wie bei [Antworten](antworten.md)).
- **Bedingungen** (`23514`): `message_kind_known` (`user`, `system`); `message_body_length`: Nutzernachricht hat `body` mit 1 bis 2000 Zeichen (`char_length`) **oder** `body IS NULL` bei gesetztem `deleted_at` (Löschen entfernt den Text, der Platzhalter bleibt); `message_system_shape`: Systemnachricht hat `body IS NULL` und `params` als JSON-Objekt (`jsonb_typeof`); `message_deleted_only_user`.
- **Stolperstein CHECK und NULL:** wie bei [Termine](termine.md) verwirft ein CHECK nur `FALSE`. Deshalb steht überall ausdrücklich `IS NOT NULL`/`IS NULL`; ein gelöschter Text zusammen mit `deleted_at IS NULL` fällt sonst durch.
- **`event_id` ist `bigint`, nicht `uuid`** (Abweichung vom Vorschlag im Issue): `outbox.id` ist `bigint`, wie bei `notification.event_id`. Kein Fremdschlüssel; partieller `UNIQUE`-Index `message_event_id_key WHERE event_id IS NOT NULL` (`23505`), damit die Systemnachricht je Ereignis nur einmal entsteht. Importierte Nachrichten (#45) haben `NULL`.
- **Code:** `chronos_domain::messages` mit `MessageId`, `MessageKind`, `Message`, `NewMessage` (Enum `User`/`System`), `MessageCursor`, `insert_message` (`Option<Message>`: `None`, wenn `ON CONFLICT (event_id) WHERE event_id IS NOT NULL DO NOTHING` griff), `find_message` (auch gelöschte, ohne Filter auf den Termin), `list_messages_of_appointment(appointment, before, limit)` (die neuesten `limit` vor dem Cursor `(created_at, id)`, aufsteigend ausgegeben; nächste Seite = erste Nachricht der Seite als Cursor), `BODY_MAX_CHARS`, `validate_body` (trimmt, zählt Unicode-Zeichen, `ValidationError` mit `field = body`, `reason` `empty`/`too_long`, `max`). `insert_message` prüft nicht, die Datenbank schützt.
- **Bereinigung:** `purge_appointments` löscht `message` vor dem Termin; ohne das scheitert der Fremdschlüssel (`23503`) und rollt die ganze Bereinigung zurück. Test in `team_purge.rs`. Den Verlauf der Nachrichten (`object_kind = 'message'`, Objekt = Nachricht) löscht die Bereinigung vor den Nachrichten (#423); jede weitere Operation mit Verlauf zu Nachrichten bleibt damit abgedeckt, solange sie die Nachricht als Objekt nimmt.
- **Tests:** `messages_schema.rs` (alle Bedingungen, Eindeutigkeit, Fremdschlüssel, Mehrbyte-Text mit genau 2000 Zeichen, gelöschter Text, Systemnachricht ohne `params`, Rechte), `messages.rs` (Kreis, `ON CONFLICT`, Sortierung bei gleicher `created_at`, Cursor-Seiten), Unit-Tests von `validate_body`.

## Lesen: `message.list` (#422)

- **Operation** in `messages/list.rs`: `Mode::Read`, `Scope::Public` wie `appointment.get`. Parameter `appointment_id`, `before` (Cursor), `limit` (Standard 50, 1 bis 100, sonst `validation_error` mit `field = limit`).
- **Berechtigung zuerst:** Termin samt Team laden (gelöscht = nicht da), dann `is_member`; erst danach werden `limit` und `before` geprüft. Fremd, unbekannt, Termin gelöscht und Team gelöscht ergeben dasselbe `not_found` ohne Parameter. Ein Gast, der Mitglied des Teams ist, liest wie ein Mitglied (nur eigenes Team; Gäste mit Link kommen mit F-002).
- **Seiten:** `list_messages_of_appointment(limit + 1)`; ist das Ergebnis länger als `limit`, wird die älteste Zeile entfernt und `has_older = true`. Der Cursor ist base64url (ohne Füllzeichen) von `<Mikrosekunden>.<id>` der ersten Nachricht der Seite; die Antwort trägt ihn als `older` (`null` ohne ältere Seite), den der Client als `before` zurückgibt. Ungültiger Cursor: `validation_error`, `field = before`. Der Issue-Text nennt `has_older`, aber nicht, woher der Client den Cursor nimmt; `older` ist die Ergänzung dafür.
- **`MessageEntry`:** `id`, `kind`, `author` (`{ id, display_name }`, bei Systemnachrichten `null`; `display_name` erforderlich und nullable), `body`, `params` (nur System), `created_at` (RFC 3339 UTC), `deleted`, `mine`. Anzeigenamen kommen mit einer zweiten Abfrage `person WHERE id = ANY(...)`. Nullable-Felder mit `schema_with` wie bei `response.summary`.
- **Frontend-Schema:** `chronos schema > frontend/packages/api/schema.json` und `npm -w @chronos/api run generate` sind Pflicht bei jeder neuen Operation (sonst fällt die CI-Prüfung auf).
- **Tests** `message_list.rs`: Reihenfolge, Seiten am Rand (`limit` und `limit + 1`, Seiten zu 2, 2 und 1), Platzhalter, Systemnachricht, `mine`, Autor ohne Namen, Unter-Team, Gast, alle `not_found`-Fälle, kein Verlauf, Schema-Snapshot. Stolperstein: Soft-Delete per SQL braucht `deletion_group_id` (CHECK `*_deletion_state`).
- **Lokaler Lauf:** Ist Port 54329 durch einen anderen Worktree belegt, eine eigene Datenbank (`postgres:19`, `tools/db/init-roles.sql`, anderer Port) starten und mit `cargo sqlx migrate run --source crates/chronos/migrations` migrieren; `cargo sqlx prepare` bricht sonst halb ab und löscht `.sqlx/*.json` (mit `git checkout -- .sqlx` zurückholen).

## Löschen: `message.delete` (#428)

- **Operation** in `messages/delete.rs`: `Mode::Write`, `Scope::Authenticated`, Eingabe `message_id`, Ergebnis `{ id }`.
- **Ablauf:** Nachricht samt lebendem Termin lesen (unbekannt oder Termin gelöscht → `not_found`), `lock_member_team_shared` (Nichtmitglied, gelöschtes Team → `not_found`), dann `SELECT … FOR UPDATE OF message`. Reihenfolge der Prüfungen: Systemnachricht → `validation_error` (`field = message`, `reason = system`), dann fremde Nachricht → `not_found`. Löschen geht auch nach Absage und Ende des Termins (Datenschutz, PO 2026-12-23).
- **Wirkung:** `UPDATE message SET body = NULL, deleted_at = now()`. Bereits gelöscht: nichts schreiben, gleiches Ergebnis, kein neuer Verlauf. Verlauf (`message.delete`, Objekt `message`) und Ereignis `message.deleted` (`id`, `appointment_id`) tragen keinen Text; kein Verbraucher. Textkopien in Meldungen (#420) bleiben bewusst unberührt.
- **Stolpersteine:** `history` speichert keine Zustände (`previous_state` entfiel mit Migration `20261206000000`); `Change.new_state` dient nur der Vorschau im Probelauf. `MessageId` ist jetzt auch `Deserialize`, `MessageKind::from_db` `pub(crate)`. Die Benachrichtigungsfreiheit belegt der Test über eine leere Tabelle `notification`.
- **Tests** `message_delete.rs`: Löschen mit Platzhalter in `message.list`, Text per SQL nirgends (message, history, outbox), Idempotenz, fremde und Systemnachricht, nach Absage und Ende, Unter-Team, `not_found`-Fälle, Probelauf, Rollback per Trigger auf `outbox`, Nebenläufigkeit (zweimal Löschen, `team.delete`), Schema-Snapshot, `cli.rs`.

## Operation `message.post` (#423)

- **Code:** `messages/post.rs` (`MessagePost`, `Mode::Write`, Scope `Authenticated`), Eingabe `appointment_id`, `body`; Ausgabe `MessageEntry` aus `messages/list.rs` (siehe oben), gebaut mit derselben Funktion `entry` wie `message.list` (Anzeigename des Autors per Abfrage auf `person`; `mine = true`).
- **Ablauf:** Team des lebenden Termins lesen, `lock_member_team_shared` (sonst `not_found`, auch für Gäste, Geschwister-Team, gelöschte Termine und Teams), `SELECT … FOR SHARE` auf den Termin, dann Regeln, dann `validate_body`. Die Reihenfolge Berechtigung, Termin-Zustand, Text ist getestet (ungültiger Text bei Fremden bleibt `not_found`, bei abgesagtem Termin `cancelled`).
- **Regeln:** `status = 'cancelled'` → `validation_error` `field: appointment`, `reason: cancelled`; `COALESCE(ends_at, starts_at) < now()` → `ended` (`now()` je Transaktion, ein laufendes Treffen nimmt noch an, eine Frist nur bis zu ihrem Zeitpunkt). Abgesagt geht vor vorbei.
- **Verlauf und Ereignis:** `record_change` Aktion `message.post`, Objekt `message` mit der Kennung der Nachricht. Der Verlauf speichert seit #173 keinen Zustand, die Zuordnung zum Termin steht in `message`. Ereignis `message.posted` mit `id`, `appointment_id`, `team_id`, **kein Text** in beiden (Test sucht den Text in `history` und `outbox`). Verbraucher ist seit #424 der Planer `message.posted` (siehe unten).
- **Tests:** `message_post.rs` (Anlegen, Unter-Team, `not_found`-Fälle mit gültigem und ungültigem Text, `cancelled`/`ended`, laufend und Frist, 2000/2001 Zeichen mit Mehrbyte, leer, Rollback über Trigger auf `outbox`, Probelauf, Warten auf festgehaltenes Absagen/Löschen, parallel mit `appointment.cancel|delete` und `team.delete`, Schema-Snapshot), `cli.rs`, `team_purge.rs` (Verlauf der Nachrichten).

## Melden: `message.report` und `message_report` (#427)

- **Tabelle** (Migration `20261224010000_message_report.sql`): `message_report (id, message_id → message, reporter_id → person, reason, body_copy, created_at)`; `message_report_reason_length` (1 bis 500, `char_length`), `UNIQUE (message_id, reporter_id)`, Index auf `message_id`. `body_copy` ist der Text zum Zeitpunkt der Meldung und bleibt, wenn `message.body` beim Löschen auf `NULL` geht. `chronos_app` darf nicht ändern (`REVOKE UPDATE`), aber **löschen**: Die Bereinigung läuft als `chronos_app` (eine eigene Rolle gibt es nicht), ein `REVOKE DELETE` bräche sie.
- **Operation** `messages/report.rs`, `Mode::Write`, `Scope::Authenticated`. Ablauf: Nachricht samt Termin lesen (unbekannt oder Termin gelöscht → `not_found`), `lock_member_team_shared` (Nichtmitglied, Team gelöscht → `not_found`, **vor** allen Regeln), Nachricht `FOR SHARE` lesen (Textkopie passt zum geprüften Stand), dann Regeln: `system`, `deleted`, `own` (alle `field = message`), danach Begründung (`field = reason`, `empty`/`too_long` mit `max`, getrimmt, Unicode-Zeichen). Melden geht auch nach Ende, Absage oder Entfallen des Termins. Zweite Meldung: `ON CONFLICT DO NOTHING`, Ergebnis `{ reported: true, already_reported: true }`, nichts ändert sich (auch kein Verlauf, die erste Begründung bleibt).
- **Verlauf:** `message.report` auf Objekt `message`, ohne Begründung und Text; kein Ereignis, keine Benachrichtigung, keine Ausblendung (PO 2026-12-23).
- **Bereinigung:** `purge_appointments` löscht zuerst `message_report`, dann den Verlauf der Nachrichten (seit #423), dann `message`; Tests in `team_purge.rs`.
- **`message.list`:** `reported_by_me` (`bool`, erforderlich) je `MessageEntry`; eine Abfrage `message_report WHERE reporter_id = … AND message_id = ANY(Seite)` statt `EXISTS` je Zeile (das `Message`-Modell bleibt unverändert).
- **Stolpersteine:** `history` hat keine Spalte `new_state` oder `previous_state` mehr (#173). Die Liste der Operationen in `cli.rs` (`schema_lists_the_registered_operations`) muss jede neue Operation nennen.

## Soft-Delete mit dem Termin (#201)
- **Entscheidung PO 2026-12-23 (wie bei Rückmeldungen):** Keine eigenen Löschspalten für das Mitlöschen. Eine Nachricht gilt als gelöscht, solange ihr Termin oder dessen Team gelöscht ist; Frist (30 Tage) und Wiederherstellen laufen allein über Termin und Team. `message.deleted_at` gehört dem Löschen **einzelner** Nachrichten durch den Autor (#428) und hat damit nichts zu tun.
- **Lesepfade bleiben unverändert:** `message.list`, `message.post`, `message.report` und `message.delete` laden den lebenden Termin samt lebendem Team und antworten sonst `not_found`; für Nachrichten gelöschter Termine ist nichts zu filtern. Test: `deleting_appointment_and_team_leaves_messages_untouched_and_unreachable` in `team_purge.rs` (Schnappschuss von `message` und `message_report` bleibt gleich, alle vier Operationen `not_found`).
- **Bereinigung:** `removes_messages_with_reports_and_history_only_of_expired_appointments` (Team und einzeln gelöschter Termin 31 Tage, 29 Tage bleibt, lebender Termin unberührt, Meldungen mehrerer Personen, gelöschte Nachricht, zweiter Lauf 0). Ohne `DELETE FROM message` scheitert der Lauf mit `23503` (einmalig von Hand bestätigt, indem das `DELETE` entfernt wurde).

## Systemnachrichten (#426)

Entscheidung PO 2026-12-23: Systemnachrichten entstehen im **Worker aus dem Ereignis**, nicht in der Transaktion der Termin-Operation.

- **Operation** `message.record_system` (`messages/record_system.rs`, `Mode::Write`, `Scope::Rule`, Eingabe `event_id`, Ausgabe `{ recorded }`). Liest das Ereignis aus `outbox` (unbekannt → `not_found`; Art nicht in `SYSTEM_MESSAGE_EVENTS` → `validation_error`, `field = event_id`, `reason = unsupported_event`; Nutzlast ohne `id` → `malformed_payload`) und den Termin **ohne Löschfilter**. Nur eine entfernte Zeile (Bereinigung) ergibt `recorded: false`; ein weich gelöschter Termin bekommt die Nachricht (sie ist nach Wiederherstellen sichtbar). Je Ereignis höchstens eine Zeile: `insert_message` mit `ON CONFLICT (event_id) DO NOTHING`, die Wiederholung liefert `recorded: false` und schreibt keinen Verlauf.
- **`created_at` ist `outbox.created_at`** (`NewMessage::System` hat dafür das Feld `created_at`), damit die Reihenfolge im Termin nicht von der Verarbeitung im Worker abhängt.
- **Parameter** (JSON-Objekt, keine Texte; die Oberfläche übersetzt): `type` = `updated` | `cancelled` | `reinstated`. Bei `updated` `time` (`starts_at`, `ends_at`, `previous_starts_at`, `previous_ends_at`, `time_zone`; RFC 3339 UTC, Ende `null` bei Zeitpunkt) und/oder `location` (`location`, `previous_location`, leer = `null`); beides zugleich in **einer** Nachricht. Auslöser sind `starts_at`/`ends_at` (`TIME_FIELDS`) und `location` (`LOCATION_FIELDS`); Titel, Beschreibung und Art erzeugen nichts (`recorded: false`). Wer ausgelöst hat, steht nicht darin.
- **Stolperstein Stand statt Ereignis:** Die neuen Werte kommen aus dem Termin beim Verarbeiten, das Ereignis nennt nur die alten. Wurde der Termin dazwischen erneut geändert, zeigen zwei Nachrichten denselben neuen Wert. Dafür fügte #426 `previous_location` in die Nutzlast von `appointment.updated` ein (nur bei geändertem Ort). Ältere Ereignisse ohne das Feld bekommen `previous_location: null`, damit sie nicht dauerhaft in der Outbox hängen.
- **Verlauf:** Aktion `message.record_system`, Objekt `message`, Akteur Regel, Korrelations-ID des Ereignisses. Kein Ereignis, daher keine Benachrichtigung (Test zählt `outbox` und `notification`).
- **Worker:** `SystemMessageConsumer` (`crates/worker/src/system_message_consumer.rs`) wie `PlanConsumer`, in `chronos worker` für `SYSTEM_MESSAGE_EVENTS` registriert, neben dem `PlanConsumer`. Schlägt die Operation fehl, bleibt das Ereignis unverarbeitet.
- **Tests:** `message_system.rs` (je Ereignisart, Zeit/Ort/beides, nur Titel/Beschreibung, Wiederholung, Verlauf, gelöschter und entfernter Termin, Reihenfolge nach Ereigniszeit, Fehlerfälle, Schema-Snapshot), `worker/system_message.rs` (Ende-zu-Ende `appointment.cancel` → Nachricht). Der Worker-Test liest über `message.list`.
- **Lokaler Stolperstein:** Läuft schon ein Postgres eines anderen Worktrees auf Port 54329, scheitert `docker compose up`. Er nimmt dieselben Zugangsdaten an; eine eigene Datenbank (`create database …`, `cargo sqlx database setup --source crates/chronos/migrations`) vermeidet, dass fremde Migrationsstände kollidieren.

## Benachrichtigung (#424)

Das Ereignis `message.posted` plant `MessagePostedPlanner`: je Mitglied des Teams (nur Personen, keine Vererbung aus Unter-Teams) außer dem Autor eine Benachrichtigung, ohne Nachrichtentext in Parametern und Text. Einzelheiten und Tests: [Zustellung](zustellung.md), Abschnitt „Terminnachrichten“. `message.delete` und Melden lösen weiterhin nichts aus.
