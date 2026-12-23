---
title: Zustellung (Tabelle notification)
type: code
sources:
  - issue:#315
  - issue:#321
  - crates/channels/src/lib.rs
  - crates/core/src/costs.rs
  - crates/domain/src/notifications/planner.rs
  - crates/domain/src/notifications/plan.rs
  - crates/worker/src/plan_consumer.rs
  - crates/chronos/tests/notification_plan.rs
  - crates/chronos/tests/worker/plan.rs
  - crates/chronos/migrations/20261218020000_notification.sql
  - crates/domain/src/notifications.rs
  - crates/chronos/tests/notification.rs
  - docs/arc42/08-konzepte/K-003-ereignisse-und-benachrichtigung.md
  - docs/req42/06-qualitaet/QA-004-zuverlaessige-benachrichtigung.md
confidence: high
last-verified: 2026-12-23
---

# Zustellung (Tabelle `notification`)

Protokoll und Warteschlange in einem: eine Zeile je Ereignis (`outbox.id`), Empfänger und Kanal. Nur Zeilenzugriff und Statusübergänge in `chronos_domain::notifications`; Der Zustelllauf ist Folgearbeit (#323), konkrete Kanäle ebenso (#325, #326).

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
- Eine in `sending` hängende Zeile (Absturz nach `claim_due`) wird von nichts wieder freigegeben. Aufräumen gehört in den Zustelllauf (#323), noch nicht entschieden.
- Neue `query!`-Makros brauchen eine migrierte Datenbank, aber `chronos migrate` baut ohne Cache nicht. Dann `cargo sqlx migrate run --source crates/chronos/migrations` und danach `cargo sqlx prepare --workspace -- --all-targets`.
- Der Nebenläufigkeitstest hält die Sperre des ersten Aufrufers in einer offenen Transaktion (Test mit zwei Verbindungen).

## Planung und Kanalschnittstelle (#321)
- **`chronos-channels`:** Trait `Channel` (`name()`, `send(&Message, &Target) -> Result<Outcome, ChannelError>`), `Message` (fertiger Betreff, Text, URL), `Target` (`Push(PushTarget)` oder `Address`), `Outcome` (`Delivered`, `TargetGone`), `ChannelError { retryable, reason }`. Die Rückgabe ist `impl Future + Send` statt `async fn`, weil die Lint `async_fn_in_trait` bei öffentlichen Traits anschlägt. `Debug` von `Target` und `PushTarget` zeigt nichts vom Inhalt. `Outcome` und `TargetGone` sind eine eigene Festlegung (die Aufgabe nannte den Typ nicht).
- **`CostSink` statt `CostRecorder`:** Die Aufgabe nannte den Trait `CostRecorder`, den Namen belegt aber seit #314 die konkrete Struktur in `core::costs`. Der PO entschied (Session #321): Trait `CostSink` mit `Cost { person, team, trigger_event_id, provider, quantity }` und `NoopCostSink` (loggt nur). #40 setzt die echte Implementierung auf die Struktur auf.
- **`Planner`** (`domain::notifications`): zustandslos, `const EVENT` und `fn plan(db, &OutboxEvent) -> Vec<Planned { recipient, params }>`, **ohne `&self`**, weil die Registrierung wie bei Operationen über `inventory` läuft (`register_planner!`, kein zweites Verzeichnis). `planned_events()` liefert die Namen für den Worker.
- **`notification.plan`** (`Scope::Rule`, Schreiben, Parameter `event_id`): liest das Ereignis aus `outbox`, ruft den Planer, entscheidet je Empfänger die Kanäle über `targets_of` (Push bei mindestens einem Abo, E-Mail bei bestätigter Adresse; Einstellungen aus Story #25 fehlen noch, bis dahin ist jeder Kanal erlaubt). Ohne nutzbaren Kanal entsteht über `insert_skipped` eine Zeile `skipped` mit `last_error = "no_target"` auf Kanal `push` (die Tabelle verlangt einen Kanal). Ergebnis `{planned, skipped, existing}`; Verlauf: ein Eintrag je Empfänger mit neuen Zeilen (`object_kind = person`). Kein Planer oder unbekanntes Ereignis: `validation_error` bzw. `not_found`, nichts wird geschrieben.
- **`PlanConsumer`** (`crates/worker`): ruft `Frame::execute(rule_principal, "notification.plan", {event_id}, correlation_id)`. `chronos worker` registriert ihn für `planned_events()`; Ereignisse ohne Planer bleiben „ohne Verbraucher“. Ein Fehler lässt das Ereignis unverarbeitet (Wiederholung beim nächsten Lauf).
- **Grenzfall:** Bekommt eine Person nach einer `skipped`-Zeile später ein Abo, legt ein erneutes Planen für dasselbe Ereignis keine Push-Zeile an (derselbe Schlüssel `(event, Empfänger, push)`). Umgekehrt entsteht beim erneuten Planen eine zusätzliche `skipped`-Zeile auf `push`, wenn ein Empfänger, der vorher nur E-Mail hatte, keinen nutzbaren Kanal mehr hat.
- **Tests:** `tests/notification_plan.rs` (Test-Planer, Idempotenz, Kanalwahl, `skipped`, HTTP 404, Verlauf), `tests/worker/plan.rs` (Consumer, Fehlerfall). Planer in Testbinaries melden sich mit `register_planner!` an und gelten nur dort.
- **Stolperstein:** Läuft die Suite mit hoher Parallelität gegen eine Datenbank, scheitern Tests mit Zeitüberschreitung; `cargo nextest run -j 2` lief grün.
- **Stolperstein Sperre (#321):** Der Worker sperrte Ereignisse mit `FOR UPDATE`; `notification.plan` läuft auf einer anderen Verbindung und braucht für den Fremdschlüssel `notification.event_id` eine `KEY SHARE`-Sperre auf dieselbe Zeile, der Aufruf hing endlos. Seither `FOR NO KEY UPDATE SKIP LOCKED` in `core/src/outbox.rs`; zwei Worker schließen sich weiter aus.
