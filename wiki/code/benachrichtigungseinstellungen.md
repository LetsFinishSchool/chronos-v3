---
title: Benachrichtigungseinstellungen (Tabelle notification_preference)
type: code
description: "Tabelle `notification_preference` (nur Abweichungen vom Standard „an“) mit Operationen `list` und `set` und den Lesefunktionen für den Versand."
sources:
  - issue:#394
  - issue:#395
  - issue:#520
  - crates/chronos/migrations/20261223110000_notification_preference.sql
  - crates/domain/src/notification_preferences.rs
  - crates/domain/src/notification_preferences/operations.rs
  - crates/chronos/tests/notification_preference.rs
  - crates/chronos/tests/notification_preference_schema.rs
confidence: hoch
last-verified: 2026-12-25
---

# Benachrichtigungseinstellungen (#394)

Je Person, Ereignisart und Kanal (Web Push, E-Mail) ein- oder ausschaltbar. Entscheidung PO 2026-12-23 (Story #25): die Termin-Ereignisse sind abschaltbar. Ausnahme seit #520 (PO 2026-12-25): Systemmails wie die Bestätigungsmail `person.email_confirmation_requested` (Planer mit `ChannelPolicy::UnconfirmedEmail`) sind nicht abschaltbar, weil die Adresse sonst nicht mehr bestätigt werden könnte. `switchable_events()` ist `planned_events()` ohne sie; `list` führt sie nicht auf, `set` lehnt sie wie ein unbekanntes Ereignis ab (`validation_error`, Feld `event`, Grund `unknown`). Die Wirkung auf Planen, Versand und Rückfall (#395) steht in der [Zustellung](zustellung.md); die Oberfläche gehört nicht hierher; Gegenstück zu den [Zustellzielen](zustellziele.md) und der [Zustellung](zustellung.md).

- **Annahmen der Planung:** Der Schlüssel einer Ereignisart ist der Ereignisname des Planers (`appointment.created` …, `planned_events()`). Standard ist „an“, gespeichert werden **nur Abweichungen** (`enabled = false`).
- **Tabelle** `notification_preference (person, event, channel, enabled, updated_at)`, Primärschlüssel `(person, event, channel)`, Fremdschlüssel auf `person`, CHECK `notification_preference_channel_known` (`push`/`email`) und `notification_preference_event_length` (1 bis 100). Rechte für `chronos_app` über die Standardrechte der ersten Migration, kein eigenes `GRANT`. Es gibt keine CHECK-Bedingung, die `enabled = false` erzwingt; die Operationen legen aber nur solche Zeilen an.
- **Modul** `chronos_domain::notification_preferences`: `is_enabled(conn, person, event, Channel) -> bool` (ohne Zeile `true`) und `disabled_channels(conn, person, event) -> Vec<Channel>` (Reihenfolge Push, E-Mail). Beide lesen nur; `disabled_channels` nutzt der Planer; der Versand prüft per SQL-Verbund (`skip_disabled`) statt über `is_enabled`. Es gibt keine Prüfung, ob `event` registriert ist.
- **`notification_preference.list`** (`Authenticated`, lesend): `{ events: [{ event, push, email }] }` für alle `planned_events()` (sortiert), effektive Werte.
- **`notification_preference.set`** (`Authenticated`, schreibend): `{ event, channel, enabled }`. `channel` ist ein String, kein Enum, weil ein Enum bei falschem Wert kein `validation_error` mit Feld liefern würde. Fehler: `validation_error` Feld `event` oder `channel`, Grund `unknown`. `enabled = true` löscht die Zeile, `false` legt sie an. Eine einzige Anweisung je Richtung (`DELETE` bzw. `INSERT … ON CONFLICT DO UPDATE … WHERE enabled RETURNING`) entscheidet, ob sich etwas geändert hat; so entsteht auch bei parallelen Aufrufen genau ein Verlaufseintrag und keine Sperre ist nötig.
- **Verlauf:** Aktion `notification_preference.set`, Objekt `person`, nur bei Änderung. Ereignis, Kanal und Wert stehen in `new_state` (nur Vorschau, `history` speichert keine Zustände, K-004). Keine Outbox, keine Zustellung.
- **Tests:** `notification_preference.rs` (Standard, aus und wieder an, andere Person, Fehlerfälle, Verlauf, Probelauf, 8 parallele Aufrufe, Gäste und Regel `not_found`, Lesefunktionen, HTTP), `notification_preference_schema.rs`; `cli.rs` kennt die zwei Operationen.
- **Stolperstein:** Ein Test-Planer mit `register_planner!` landet im ganzen Testbinary und taucht in `list` auf; Tests prüfen deshalb einzelne Ereignisse statt der ganzen Liste.
