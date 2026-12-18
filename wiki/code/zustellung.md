---
title: Zustellung (Tabelle notification)
type: code
sources:
  - issue:#315
  - crates/chronos/migrations/20261218000000_notification.sql
  - crates/domain/src/notifications.rs
  - crates/chronos/tests/notification.rs
  - docs/arc42/08-konzepte/K-003-ereignisse-und-benachrichtigung.md
  - docs/req42/06-qualitaet/QA-004-zuverlaessige-benachrichtigung.md
confidence: high
last-verified: 2026-12-18
---

# Zustellung (Tabelle `notification`)

Protokoll und Warteschlange in einem: eine Zeile je Ereignis (`outbox.id`), Empfänger und Kanal. Nur Zeilenzugriff und Statusübergänge in `chronos_domain::notifications`; Kanäle, Zustelllauf und Planung sind Folgearbeit (#321).

## Idempotenz
- `UNIQUE (event_id, recipient, channel)`; `insert_planned` nutzt `ON CONFLICT DO NOTHING` und gibt `false` zurück. Die bestehende Zeile bleibt unverändert (auch `params`).
- Der Ersatzkanal E-Mail ist eine eigene Zeile mit `fallback_of`, hat also einen anderen Kanal und kollidiert nicht.

## Status
```
pending --claim_due--> sending --mark_sent--> sent
   ^                      |--- mark_failed --> failed
   '------ mark_retry ----|
pending, sending --mark_skipped--> skipped
```
- Übergänge nur über `claim_due`, `mark_sent`, `mark_retry`, `mark_failed`, `mark_skipped`. Jede Funktion ist ein `UPDATE … WHERE status = <erlaubt>`; trifft es keine Zeile, kommt `InvalidTransition` (mit aktuellem Status) oder `NotFound`.
- `claim_due(connection, limit)` ist ein einzelnes `UPDATE … WHERE id IN (SELECT … FOR UPDATE SKIP LOCKED)`: setzt `sending`, zählt `attempts` hoch. Fällig ist `next_attempt_at IS NULL OR <= now()`. Es muss im Autocommit laufen, sonst sehen andere die Übernahme erst nach dem Commit.
- `mark_skipped(reason)` speichert den Grund in `last_error` (es gibt keine eigene Spalte).
- `last_error` wird auf 500 Zeichen gekürzt. **Bereinigen muss der Aufrufer** (keine Tokens, Adressen, Abo-Endpunkte); das Modul kann das nicht erkennen.
- CHECK `sent_at` gesetzt genau dann, wenn `status = 'sent'`.

## Stolpersteine
- Eine in `sending` hängende Zeile (Absturz nach `claim_due`) wird von nichts wieder freigegeben. Aufräumen gehört in den Zustelllauf (#321), noch nicht entschieden.
- Neue `query!`-Makros brauchen eine migrierte Datenbank, aber `chronos migrate` baut ohne Cache nicht. Dann `cargo sqlx migrate run --source crates/chronos/migrations` und danach `cargo sqlx prepare --workspace -- --all-targets`.
- Der Nebenläufigkeitstest hält die Sperre des ersten Aufrufers in einer offenen Transaktion (Test mit zwei Verbindungen).
