---
title: Termine (Datenmodell)
type: code
sources:
  - issue:#241
  - issue:#244
  - docs/req42/05-modelle/M-001-fachdatenmodell.md
  - docs/req42/05-modelle/M-003-zustaende.md
  - docs/arc42/08-konzepte/K-007-mehrsprachigkeit-und-zeitzonen.md
  - crates/chronos/migrations/20261215000000_appointment.sql
  - crates/domain/src/appointments/mod.rs
  - crates/chronos/tests/appointments_schema.rs
  - crates/chronos/tests/appointments.rs
  - crates/domain/src/appointments/create.rs
  - crates/domain/src/appointments/view.rs
  - crates/chronos/tests/appointment_create.rs
confidence: hoch
last-verified: 2026-12-17
---

# Termine (Tabelle `appointment`, Modul `appointments`, `appointment.create`)

- **Tabelle** (Migration `20261215000000_appointment.sql`): `appointment (id, team_id → team, kind, title, description, location, starts_at, ends_at, time_zone, status, created_at)`, Index `(team_id, starts_at)`. Zeiten sind `timestamptz`, `time_zone` ist der IANA-Name, in dem der Termin geplant wurde (PO 2026-12-13: die Zone steht von Anfang an im Termin). Frist/Marke hat nur einen Zeitpunkt (`ends_at IS NULL`).
- **Bedingungen** (alle benannt, SQLSTATE `23514`): `appointment_kind_known` (`meeting`, `deadline`), `appointment_status_known` (`planned`, `cancelled`), `appointment_title_length` (1 bis 100), `appointment_location_length` (≤ 100), `appointment_description_length` (≤ 2000), jeweils `char_length`, also Unicode-Zeichen; `appointment_time_zone_not_empty`; `appointment_kind_ends_at` (Treffen: Ende vorhanden und nach Beginn, Frist/Marke: kein Ende). Die Längen sind eine Annahme der Planung und werden im Wireframe-PR bestätigt.
- **Stolperstein CHECK und NULL:** `ends_at > starts_at` allein lässt ein Treffen ohne Ende durch, denn ein CHECK verwirft nur `FALSE`, nicht `NULL`. Die Bedingung prüft deshalb ausdrücklich `ends_at IS NOT NULL`; der Schematest fing das.
- **Nicht gespeichert:** „Vergangen“ (M-003) ergibt sich aus dem Ende. Es gibt **keine** Spalten für Löschzustand und Veranstaltung. **#198 muss den Filter `deleted_at IS NULL` in allen Abfragen auf `appointment` ergänzen** (`find_appointment` und alle späteren), wie bei `team` (siehe [Teams](teams-und-mitgliedschaften.md)). Die Veranstaltung kommt mit F-004.
- **Code:** `chronos_domain::appointments` mit `AppointmentId`, `AppointmentKind`, `AppointmentStatus`, `Appointment`, `NewAppointment` (beginnt immer als `planned`), `insert_appointment`, `find_appointment` (`sqlx::query!` auf `&mut PgConnection`) und den Konstanten `TITLE_MAX_CHARS`, `LOCATION_MAX_CHARS`, `DESCRIPTION_MAX_CHARS`, `DEFAULT_TIME_ZONE`. Zeiten sind `chronos_core::time::Timestamp` ([Zeitgrundlage](zeit.md)); sie gehen als Mikrosekunden über die exakte SQL-Form aus dem Doc von `time::micros` hinein und über `extract(epoch …) * 1000000` heraus, kein `chrono`.
- **Prüffunktionen:** `validate_title`, `validate_location`, `validate_description` trimmen, zählen Unicode-Zeichen und liefern `ErrorCode::ValidationError` mit `field`, `reason` (`empty`, `too_long`) und bei zu lang `max`. Nur der Titel darf nicht leer sein. Die Funktionen laufen in den Operationen (#244, #248), `insert_appointment` prüft nicht, die Datenbank schützt.
- **Nicht geprüft:** ob `time_zone` ein bekannter Name ist (`time::zone`); das gehört in die Operationen.
- **Tests:** `appointments_schema.rs` (Bedingungen, Fremdschlüssel `23503`, Mehrbyte-Titel mit genau 100 Zeichen), `appointments.rs` (Kreis mit Mikrosekunden, Frist ohne Ende, unbekannte Kennung), Unit-Tests der Prüffunktionen im Modul.

## Operation `appointment.create` (#244)
- **Code:** `appointments/create.rs` (`AppointmentCreate`, `Mode::Write`, Scope `Authenticated`). Eingabe `team_id`, `kind` (`meeting`|`deadline`, als `String`, damit eine unbekannte Art `validation_error` statt `invalid_params` ergibt), `title`, optional `description`, `location`, `ends_local`, `time_zone`, dazu `starts_local`. Ausgabe `AppointmentView` (`appointments/view.rs`): `id`, `team_id`, `kind`, `status`, `title`, `description`, `location`, `starts_at`, `ends_at` (RFC 3339 in UTC, als Zeichenkette), `time_zone`, `starts_local`, `ends_local` (ohne Versatz, `YYYY-MM-DDTHH:MM:SS`). `ends_*` sind im Schema erforderlich und nullable. **#243 verwendet `AppointmentView` mit** (Issue #244 wurde zuerst fertig und legt den Typ an; `AppointmentView::new(&Appointment)` rechnet die Ortszeiten aus der gespeicherten Zone).
- **Berechtigung:** `lock_member_team_shared` (`FOR SHARE`, mit Vererbung nach oben), **vor** jeder Feldprüfung; Nichtmitglied, Geschwister-Team, Gast, unbekanntes und gelöschtes Team ergeben `not_found` ohne Parameter. Ein gleichzeitiges `team.delete` hält die Teamzeile; die Anlage wartet, sieht danach `deleted_at` und endet mit `not_found` (Test `creating_in_a_team_that_is_being_deleted_never_leaves_an_appointment`).
- **Validierung** (Reihenfolge): `kind` (`unknown`), Titel, Ort, Beschreibung (Funktionen aus #241), `time_zone` (`unknown`), `starts_local`/`ends_local` (`invalid`), dann Treffen ohne Ende (`required`), Ende nicht nach Beginn (`not_after_start`, verglichen als Zeitpunkte, nicht als Ortszeiten: in einer Sommerzeitlücke ist `03:15` vor `02:30`), Frist/Marke mit Ende (`not_allowed`). Beginn in der Vergangenheit ist erlaubt.
- **Format der Ortszeit:** `has_local_shape` prüft Ziffern und Trenner an festen Stellen (16 oder 19 Zeichen). `jiff` allein nähme auch Leerzeichen statt `T`, Versatz (`+01`), `Z` und Sekundenbruchteile an; ein Versatz würde dabei stillschweigend ignoriert.
- **Zeitzone:** ohne Angabe `DEFAULT_TIME_ZONE`; gespeichert wird der kanonische Name der Datenbank (`america/new_york` → `America/New_York`). Sommerzeit nach `resolve_local` (Lücke → danach, Überlappung → erster Zeitpunkt).
- **Verlauf und Ereignis:** `record_change` Aktion `appointment.create`, Objekt `appointment`, `new_state` mit `team_id`, `kind`, `title`, `starts_at`; Ereignis `appointment.created` mit `id`, `team_id`, `kind` (keine Empfängerliste, K-003).
- **Tests:** `appointment_create.rs` (Anlegen mit Verlauf und Ereignis, Frist in anderer Zone, Vergangenheit, Sommerzeit, Unter-Team-Mitglied, alle `not_found`-Fälle auch mit ungültigen Feldern, Rollback über einen Trigger auf `outbox` (die Ereigniszeile schreibt der Rahmen nach `run`), Validierungstabelle, Grenzen mit Mehrbyte-Zeichen, Probelauf, Nebenläufigkeit mit Löschen, Schema-Snapshot); Unit-Tests der Ortszeit-Form in `create.rs`. `tests/cli.rs` erwartet `appointment.create` zuerst (Namen alphabetisch).
- **Stolperstein:** Doc-Kommentare auf Schema-Typen landen im Schema und sind englisch, auch auf `AppointmentStatus` (war deutsch). `jiff` ist hier ohne `alloc`-Feature gebaut, `Timestamp::to_zoned` fehlt; `TimeZone::to_datetime` genügt.
