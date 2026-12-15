---
title: Termine (Datenmodell)
type: code
sources:
  - issue:#241
  - docs/req42/05-modelle/M-001-fachdatenmodell.md
  - docs/req42/05-modelle/M-003-zustaende.md
  - docs/arc42/08-konzepte/K-007-mehrsprachigkeit-und-zeitzonen.md
  - crates/chronos/migrations/20261215000000_appointment.sql
  - crates/domain/src/appointments/mod.rs
  - crates/chronos/tests/appointments_schema.rs
  - crates/chronos/tests/appointments.rs
confidence: hoch
last-verified: 2026-12-15
---

# Termine (Tabelle `appointment`, Modul `appointments`)

- **Tabelle** (Migration `20261215000000_appointment.sql`): `appointment (id, team_id → team, kind, title, description, location, starts_at, ends_at, time_zone, status, created_at)`, Index `(team_id, starts_at)`. Zeiten sind `timestamptz`, `time_zone` ist der IANA-Name, in dem der Termin geplant wurde (PO 2026-12-13: die Zone steht von Anfang an im Termin). Frist/Marke hat nur einen Zeitpunkt (`ends_at IS NULL`).
- **Bedingungen** (alle benannt, SQLSTATE `23514`): `appointment_kind_known` (`meeting`, `deadline`), `appointment_status_known` (`planned`, `cancelled`), `appointment_title_length` (1 bis 100), `appointment_location_length` (≤ 100), `appointment_description_length` (≤ 2000), jeweils `char_length`, also Unicode-Zeichen; `appointment_time_zone_not_empty`; `appointment_kind_ends_at` (Treffen: Ende vorhanden und nach Beginn, Frist/Marke: kein Ende). Die Längen sind eine Annahme der Planung und werden im Wireframe-PR bestätigt.
- **Stolperstein CHECK und NULL:** `ends_at > starts_at` allein lässt ein Treffen ohne Ende durch, denn ein CHECK verwirft nur `FALSE`, nicht `NULL`. Die Bedingung prüft deshalb ausdrücklich `ends_at IS NOT NULL`; der Schematest fing das.
- **Nicht gespeichert:** „Vergangen“ (M-003) ergibt sich aus dem Ende. Es gibt **keine** Spalten für Löschzustand und Veranstaltung. **#198 muss den Filter `deleted_at IS NULL` in allen Abfragen auf `appointment` ergänzen** (`find_appointment` und alle späteren), wie bei `team` (siehe [Teams](teams-und-mitgliedschaften.md)). Die Veranstaltung kommt mit F-004.
- **Code:** `chronos_domain::appointments` mit `AppointmentId`, `AppointmentKind`, `AppointmentStatus`, `Appointment`, `NewAppointment` (beginnt immer als `planned`), `insert_appointment`, `find_appointment` (`sqlx::query!` auf `&mut PgConnection`) und den Konstanten `TITLE_MAX_CHARS`, `LOCATION_MAX_CHARS`, `DESCRIPTION_MAX_CHARS`, `DEFAULT_TIME_ZONE`. Zeiten sind `chronos_core::time::Timestamp` ([Zeitgrundlage](zeit.md)); sie gehen als Mikrosekunden über die exakte SQL-Form aus dem Doc von `time::micros` hinein und über `extract(epoch …) * 1000000` heraus, kein `chrono`.
- **Prüffunktionen:** `validate_title`, `validate_location`, `validate_description` trimmen, zählen Unicode-Zeichen und liefern `ErrorCode::ValidationError` mit `field`, `reason` (`empty`, `too_long`) und bei zu lang `max`. Nur der Titel darf nicht leer sein. Die Funktionen laufen in den Operationen (#244, #248), `insert_appointment` prüft nicht, die Datenbank schützt.
- **Nicht geprüft:** ob `time_zone` ein bekannter Name ist (`time::zone`); das gehört in die Operationen.
- **Tests:** `appointments_schema.rs` (Bedingungen, Fremdschlüssel `23503`, Mehrbyte-Titel mit genau 100 Zeichen), `appointments.rs` (Kreis mit Mikrosekunden, Frist ohne Ende, unbekannte Kennung), Unit-Tests der Prüffunktionen im Modul.
