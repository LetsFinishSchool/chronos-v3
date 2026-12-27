---
title: Termine (Datenmodell)
type: code
sources:
  - issue:#449
  - issue:#411
  - issue:#241
  - issue:#243
  - issue:#244
  - issue:#248
  - issue:#249
  - issue:#289
  - issue:#302
  - issue:#357
  - issue:#531
  - crates/domain/src/appointments/access.rs
  - issue:#251
  - issue:#412
  - crates/domain/src/appointments/restore.rs
  - crates/chronos/tests/appointment_restore.rs
  - crates/domain/src/appointments/reinstate.rs
  - crates/chronos/tests/appointment_reinstate.rs
  - crates/domain/src/appointments/update.rs
  - crates/chronos/tests/appointment_update.rs
  - crates/domain/src/appointments/cancel.rs
  - crates/chronos/tests/appointment_cancel.rs
  - crates/domain/src/appointments/list.rs
  - crates/domain/src/appointments/get.rs
  - crates/domain/src/appointments/entry.rs
  - crates/chronos/tests/appointment_read.rs
  - crates/domain/src/appointments/create.rs
  - crates/chronos/tests/appointment_create.rs
  - docs/req42/05-modelle/M-001-fachdatenmodell.md
  - docs/req42/05-modelle/M-003-zustaende.md
  - docs/arc42/08-konzepte/K-007-mehrsprachigkeit-und-zeitzonen.md
  - crates/chronos/migrations/20261215000000_appointment.sql
  - crates/domain/src/appointments/mod.rs
  - crates/chronos/tests/appointments_schema.rs
  - crates/chronos/tests/appointments.rs
  - issue:#198
  - issue:#197
  - crates/chronos/migrations/20261217000000_appointment_soft_delete.sql
  - crates/domain/src/appointments/delete.rs
  - crates/chronos/tests/appointment_delete.rs
  - crates/chronos/tests/appointment_delete_operation.rs
confidence: hoch
last-verified: 2026-12-27
---

# Termine (Tabelle `appointment`, Modul `appointments`, `appointment.list`, `appointment.get`, `appointment.create`, `appointment.update`, `appointment.cancel`, `appointment.delete`, `appointment.restore`)

- **Tabelle** (Migration `20261215000000_appointment.sql`): `appointment (id, team_id → team, kind, title, description, location, starts_at, ends_at, time_zone, status, created_at)`, Index `(team_id, starts_at)`. Zeiten sind `timestamptz`, `time_zone` ist der IANA-Name, in dem der Termin geplant wurde (PO 2026-12-13: die Zone steht von Anfang an im Termin). Frist/Marke hat nur einen Zeitpunkt (`ends_at IS NULL`).
- **Bedingungen** (alle benannt, SQLSTATE `23514`): `appointment_kind_known` (`meeting`, `deadline`), `appointment_status_known` (`planned`, `cancelled`), `appointment_title_length` (1 bis 100), `appointment_location_length` (≤ 100), `appointment_description_length` (≤ 2000), jeweils `char_length`, also Unicode-Zeichen; `appointment_time_zone_not_empty`; `appointment_kind_ends_at` (Treffen: Ende vorhanden und nach Beginn, Frist/Marke: kein Ende). Die Längen sind eine Annahme der Planung und werden im Wireframe-PR bestätigt.
- **Stolperstein CHECK und NULL:** `ends_at > starts_at` allein lässt ein Treffen ohne Ende durch, denn ein CHECK verwirft nur `FALSE`, nicht `NULL`. Die Bedingung prüft deshalb ausdrücklich `ends_at IS NOT NULL`; der Schematest fing das.
- **Nicht gespeichert:** „Vergangen“ (M-003) ergibt sich aus dem Ende. Die Veranstaltung kommt mit F-004. Der Löschzustand steht seit #198 in der Tabelle, siehe „Löschzustand“.
- **Code:** `chronos_domain::appointments` mit `AppointmentId`, `AppointmentKind`, `AppointmentStatus`, `Appointment`, `NewAppointment` (beginnt immer als `planned`), `insert_appointment`, `find_appointment` (`sqlx::query!` auf `&mut PgConnection`) und den Konstanten `TITLE_MAX_CHARS`, `LOCATION_MAX_CHARS`, `DESCRIPTION_MAX_CHARS`, `DEFAULT_TIME_ZONE`. Zeiten sind `chronos_core::time::Timestamp` ([Zeitgrundlage](zeit.md)); sie gehen als Mikrosekunden über die exakte SQL-Form aus dem Doc von `time::micros` hinein und über `extract(epoch …) * 1000000` heraus, kein `chrono`.
- **Prüffunktionen:** `validate_title`, `validate_location`, `validate_description` trimmen, zählen Unicode-Zeichen und liefern `ErrorCode::ValidationError` mit `field`, `reason` (`empty`, `too_long`) und bei zu lang `max`. Nur der Titel darf nicht leer sein. Die Funktionen laufen in den Operationen (#244, #248), `insert_appointment` prüft nicht, die Datenbank schützt.
- **Nicht geprüft:** ob `time_zone` ein bekannter Name ist (`time::zone`); das gehört in die Operationen.
- **Tests:** `appointments_schema.rs` (Bedingungen, Fremdschlüssel `23503`, Mehrbyte-Titel mit genau 100 Zeichen), `appointments.rs` (Kreis mit Mikrosekunden, Frist ohne Ende, unbekannte Kennung), Unit-Tests der Prüffunktionen im Modul.

## Lesen: `appointment.list` und `appointment.get` (#243)
- **Code:** `appointments/list.rs`, `get.rs`, gemeinsamer Antworttyp `AppointmentEntry` samt beider Abfragen in `entry.rs` (`query_as!` auf eine private `Row`). Beide `Mode::Read`, `Scope::Public` (Gäste sehen ihr konkretes Team, wie `team.list`), schreiben weder `history` noch `outbox`.
- **Mitgliedschaft:** `list` nimmt `teams_of` (nur Teams mit eigener Zeile seit #481, Gast ebenso) und fragt `team_id = ANY(...)`; weder nach oben noch nach unten: Das Oberteam sieht Unter-Team-Termine nicht und umgekehrt. `get` prüft mit `is_member` **vor** dem Aufbau der Antwort, damit ein Nichtmitglied auch bei defektem Datensatz nur `not_found` sieht. Fremd, unbekannt und Termin eines gelöschten Teams ergeben denselben Fehler (Join auf `team.deleted_at IS NULL`). Der Löschfilter für Termine selbst kam mit #198 (`a.deleted_at IS NULL`).
- **Kommend/vergangen:** `COALESCE(ends_at, starts_at) >= now()` aufsteigend, `past` das Gegenteil absteigend (`starts_at DESC, id`); `LIMIT 201`, davon 200 geliefert, `truncated` bei Rest. Zwei getrennte `query_as!`, weil die Sortierrichtung sonst dynamisches SQL bräuchte. `list` wählt `NULL::text AS description`, um die Beschreibung nicht zu laden.
- **Zeiten:** `starts_at`/`ends_at` als RFC-3339-Text (UTC, `Timestamp::to_string`), `starts_local`/`ends_local` per `TimeZone::to_datetime` in der Zone des Termins (`YYYY-MM-DDTHH:MM:SS`). `ends_*` sind erforderlich und nullable: `#[schemars(required, schema_with = "nullable_string")]` (gleicher Stolperstein wie bei `team.list`). Eine unbekannte `time_zone` in der Datenbank ergibt `internal`.
- **Typen:** `AppointmentId`, `AppointmentKind`, `AppointmentStatus` sind jetzt `Serialize`/`JsonSchema` (Enums `snake_case`), ihre Doc-Kommentare englisch, weil sie im Schema landen.
- **Tests:** `appointment_read.rs` (keine Vererbung, Gast, Nichtmitglied, laufendes Treffen, Frist, abgesagt, Zeitumrechnung mit Sommerzeit und New York, 200/201 Termine, gleiches `not_found`, kein Verlauf; Schema-Snapshots), `cli.rs` erwartet beide Namen.

## Eigene Antwort `my_response` (#302)
- **Feld:** `AppointmentEntry.my_response` (`accepted` | `declined` | `null`, Typ `ResponseStatus` aus `responses`), erforderlich und nullable (`schema_with = "nullable_response_status"`, Stolperstein wie bei `ends_*`). `null` heißt „nicht geantwortet“ und gilt auch für Termine ohne Rückmeldung (Frist/Marke) und für Gäste (bis #51); die Oberfläche unterscheidet über die Art. Das Feld steht auch in `create`, `update` und `cancel` (über `AppointmentDetail`).
- **Abfrage:** `LEFT JOIN response r ON r.appointment_id = a.id AND r.person_id = $n` in `list_rows` (beide Richtungen) und `get_row`, die Person kommt als Parameter vom Aufrufer (`ctx.principal().id()`). Der Schlüssel `(appointment_id, person_id)` ist eindeutig, deshalb kommt je Termin genau eine Zeile; Antworten anderer Personen erscheinen nie.
- **Stolperstein sqlx:** Ohne `"my_response?"` im SELECT ergab `query_as!` für die LEFT-JOIN-Spalte `UnexpectedNullError` bei Terminen ohne Antwort (aufgefallen erst in `team_delete_operation`, nicht in den Lesetests). Nullable-Override setzen.
- **Tests:** `appointment_read.rs` (`my_response_is_the_answer_of_the_caller_and_never_of_someone_else` mit drei Personen, `guest_has_no_response`), Erwartungen in `appointment_create/update.rs`, Schema-Snapshots.

## Operation `appointment.create` (#244)
- **Code:** `appointments/create.rs` (`AppointmentCreate`, `Mode::Write`, Scope `Authenticated`). Eingabe `team_id`, `kind` (`meeting`|`deadline`, als `String`, damit eine unbekannte Art `validation_error` statt `invalid_params` ergibt), `title`, optional `description`, `location`, `ends_local`, `time_zone`, dazu `starts_local`. **Ausgabe ist `AppointmentDetail` wie bei `appointment.get`** (inklusive `team_name`): Nach dem Einfügen liest `entry::get_row` den Termin zurück, `into_entry` rechnet die Ortszeiten aus der gespeicherten Zone. Ein eigener Ausgabetyp entfiel, weil #243 zuerst gemergt wurde.
- **Berechtigung:** `lock_member_team_shared` (`FOR SHARE`, eigene Zeile), **vor** jeder Feldprüfung; Nichtmitglied, Geschwister-Team, Gast, unbekanntes und gelöschtes Team ergeben `not_found` ohne Parameter. Ein gleichzeitiges `team.delete` hält die Teamzeile; die Anlage wartet, sieht danach `deleted_at` und endet mit `not_found` (Test `creating_in_a_team_that_is_being_deleted_never_leaves_an_appointment`).
- **Validierung** (Reihenfolge): `kind` (`unknown`), Titel, Ort, Beschreibung (Funktionen aus #241), `time_zone` (`unknown`), `starts_local`/`ends_local` (`invalid`), dann Treffen ohne Ende (`required`), Ende nicht nach Beginn (`not_after_start`, verglichen als Zeitpunkte, nicht als Ortszeiten: in einer Sommerzeitlücke ist `03:15` vor `02:30`), Frist/Marke mit Ende (`not_allowed`). Beginn in der Vergangenheit ist erlaubt.
- **Format der Ortszeit:** `has_local_shape` prüft Ziffern und Trenner an festen Stellen (16 oder 19 Zeichen). `jiff` allein nähme auch Leerzeichen statt `T`, Versatz (`+01`), `Z` und Sekundenbruchteile an; ein Versatz würde dabei stillschweigend ignoriert.
- **Zeitzone:** ohne Angabe `DEFAULT_TIME_ZONE`; gespeichert wird der kanonische Name der Datenbank (`america/new_york` → `America/New_York`). Sommerzeit nach `resolve_local`: Eine Ortszeit in der Lücke wird um deren Länge vorgeschoben (02:30 → 03:30), eine Überlappung ergibt den ersten Zeitpunkt.
- **Verlauf und Ereignis:** `record_change` Aktion `appointment.create`, Objekt `appointment`, `new_state` mit `team_id`, `kind`, `title`, `starts_at`; Ereignis `appointment.created` mit `id`, `team_id`, `kind` (keine Empfängerliste, K-003).
- **Tests:** `appointment_create.rs` (Anlegen mit Verlauf und Ereignis, Frist in anderer Zone, Vergangenheit, Sommerzeit, Mitglied nur eines Unter-Teams ohne Zugang, alle `not_found`-Fälle auch mit ungültigen Feldern, Rollback über einen Trigger auf `outbox` (die Ereigniszeile schreibt der Rahmen nach `run`), Validierungstabelle, Grenzen mit Mehrbyte-Zeichen, Probelauf, Nebenläufigkeit mit Löschen, Schema-Snapshot); Unit-Tests der Ortszeit-Form in `create.rs`. `tests/cli.rs` erwartet die Namen alphabetisch.

## Operation `appointment.update` (#248)
- **Code:** `appointments/update.rs` (`AppointmentUpdate`, `Mode::Write`, Scope `Authenticated`). Eingabe `id` und optional `title`, `description`, `location`, `starts_local`, `ends_local`; **Art, Team und Zeitzone sind keine Parameter** (Art-Wechsel würde Rückmeldungen entwerten, Teamwechsel die Sichtbarkeit, Zeitzone folgt mit #16). Fehlt ein Feld, bleibt es; leerer Text leert `description` und `location`. Ausgabe wie `appointment.get` (`AppointmentDetail`). `resolve`, `invalid` und `has_local_shape` kommen aus `create.rs` (jetzt `pub(super)`).
- **Ablauf:** Team des Termins lesen (unbekannt → `not_found`), `lock_member_team_shared`, dann `SELECT … FOR UPDATE` auf den Termin, **danach** erst `find_appointment`. Abweichung vom Wortlaut des Tickets („`lock_member_team`“): Die geteilte Teamsperre genügt gegen ein gleichzeitiges `team.delete` und serialisiert nicht alle Termine eines Teams; die Kette der Vorher-Zeiten sichert die Terminsperre. Abgesagt → `validation_error` `status`/`cancelled` (nach der Mitgliedschaft, vor allen Feldprüfungen, auch bei unveränderter Eingabe).
- **Zusammenführen und Prüfen:** Titel, Ort, Beschreibung mit den Funktionen aus #241, Zeiten in der gespeicherten Zone des Termins. Frist/Marke mit `ends_local` (auch leer) → `not_allowed`; Treffen mit leerem `ends_local` → `required` (ein Treffen verliert sein Ende nicht); Ende nicht nach Beginn auf dem **Ergebnis** → `ends_local`/`not_after_start`, auch wenn nur der Beginn geändert wurde. Sommerzeit wie bei `create`.
- **Unverändert:** Vergleich der zusammengeführten Werte mit dem Bestand (Titel getrimmt, Groß-/Kleinschreibung zählt, Zeiten als Zeitpunkte); ohne Unterschied kein `UPDATE`, kein Verlauf, kein Ereignis, Ergebnis wie `get`.
- **Verlauf und Ereignis:** Aktion `appointment.update`; Ereignis `appointment.updated` mit `id`, `team_id`, `changed` (Reihenfolge `title`, `description`, `location`, `starts_at`, `ends_at`) bei geänderter Zeit `previous_starts_at`/`previous_ends_at` (RFC 3339 UTC, `null` bei Frist) und bei geändertem Ort `previous_location` (seit #426, für die [Systemnachricht](nachrichten.md)). Der Verlauf speichert keine Zustände (K-004, `history` hat keine Spalten dafür); `Change.new_state` mit `changed` (und neuen Zeiten) dient nur der Vorschau des Probelaufs.
- **Tests:** `appointment_update.rs`. Der Nebenläufigkeitstest verzögert jede Änderung mit einem Trigger (`pg_sleep`), sonst bleibt er auch ohne Sperre zufällig grün; mit entfernter Sperre schlägt er fehl (geprüft). `tests/cli.rs` erwartet den Namen.

## Operation `appointment.cancel` (#249)
- **Code:** `appointments/cancel.rs` (`AppointmentCancel`, `Mode::Write`, Scope `Authenticated`). Eingabe `id`, Ausgabe `AppointmentDetail` wie `appointment.get` mit `status = cancelled`. Gilt für Treffen und Frist/Marke.
- **Berechtigung und Sperren:** Zuerst wird `team_id` ohne Sperre gelesen, dann `lock_member_team` (`FOR UPDATE` auf dem Team, eigene Zeile), danach der Termin `FOR UPDATE`. Reihenfolge Team vor Termin, wie bei den anderen Operationen. Unbekannter Termin, Nichtmitglied, Gast, Geschwister-Team und gelöschtes Team ergeben `not_found` ohne Parameter.
- **Idempotent:** Ist der Status schon `cancelled`, kommt der Termin unverändert zurück, ohne `record_change` und ohne Ereignis. Der Status wird erst nach der Sperre gelesen, so sollte bei zwei gleichzeitigen Absagen nur eine schreiben (nicht durch einen Test belegt).
- **Verlauf und Ereignis:** Aktion `appointment.cancel`, Ereignis `appointment.cancelled` mit `id` und `team_id`; die Empfänger ermittelt der Verbraucher (#251, M-004).
- **Abgesagt ist unveränderlich:** `appointment.update` weist einen abgesagten Termin mit `validation_error` (`field = status`, `reason = cancelled`) ab; der Test dazu steht in `appointment_cancel.rs`. Zurücknehmen siehe „Absage zurücknehmen“ (#357); Wiederherstellen gelöschter Termine (#35) ist nicht Teil; Löschen steht unten (#289).
- **Tests:** `appointment_cancel.rs` (Absagen mit Verlauf, Ereignis, `get` und `list`, zweites Absagen, Mitglied nur eines Unter-Teams ohne Zugang, alle `not_found`-Fälle, Probelauf, Schema-Snapshot); `tests/cli.rs` erwartet den Namen.

## Absage zurücknehmen (#357)
- **Code:** `appointments/reinstate.rs` (`AppointmentReinstate`, `Mode::Write`, Scope `Authenticated`), Muster wie `cancel.rs`. Eingabe `id`, Ausgabe `AppointmentDetail` mit `status = planned`; gilt für beide Arten, auch für vergangene Termine (sie gelten danach als vergangene Termine).
- **Berechtigung und Sperren:** wie beim Absagen (Team vor Termin, `lock_member_team`, Termin `FOR UPDATE`, Status erst danach lesen); Nichtmitglied, Gast, unbekannter oder gelöschter Termin und gelöschtes Team ergeben `not_found` ohne Parameter.
- **Idempotent:** Ein bereits geplanter Termin kommt unverändert zurück, ohne Verlauf und ohne Ereignis. Verlauf `appointment.reinstate`, Ereignis `appointment.reinstated` mit `id` und `team_id` (M-004 „Objekt wiederhergestellt“; Empfänger ermittelt der Verbraucher, #251).
- **Tests:** `appointment_reinstate.rs` (Verlauf und Ereignis, `get`/`list`, zweites Zurücknehmen, vergangener Termin, Frist, danach `update`/`cancel`/`delete`, Unter-Team, alle `not_found`-Fälle, Probelauf, Nebenläufigkeit mit festgehaltener Transaktion gegen Löschen und Absagen, Trigger-Verzögerung gegen Löschen, Schema-Snapshot).
- **Stolperstein lokale Datenbank:** Viele gleichzeitige `#[sqlx::test]`-Datenbanken ließen eine Postgres-Instanz mit 64 MB `shm` abstürzen (unverfolgter Kindprozess, Exit-Code 2, Crash-Recovery, danach `UnexpectedEof`). Abhilfe: `shm_size: 256m` über eine Override-Datei, `NEXTEST_TEST_THREADS=3`. Außerdem löscht ein fehlgeschlagenes `cargo sqlx prepare` die `.sqlx`-Dateien (`git checkout -- .sqlx`), und `chronos migrate` lässt sich ohne Tabelle `_sqlx_migrations` nicht bauen (`cargo sqlx migrate run --source crates/chronos/migrations`).

## Löschzustand (#198)
- **Spalten** (Migration `20261217000000_appointment_soft_delete.sql`): `appointment.deleted_at timestamptz` und `deletion_group_id uuid`, beide NULL bei lebenden Terminen; `CHECK appointment_deletion_state` verlangt beide zugleich gesetzt oder beide NULL, Teilindex `appointment_deleted_at` (nur gelöschte Zeilen). Wie bei Teams, siehe [Teams](teams-und-mitgliedschaften.md).
- **Funktionen** (`appointments/delete.rs`, Operation `appointment.delete` siehe unten): `delete_appointment(conn, AppointmentId) -> Option<DeletedAppointment { group_id }>` markiert einen lebenden Termin mit neuer Gruppenkennung (`gen_random_uuid()`, Zeit ist `now()` der Transaktion), ein gelöschter oder unbekannter Termin ergibt `None` und ändert nichts. `delete_appointments_of_teams(conn, &[TeamId], group_id) -> Vec<AppointmentId>` markiert alle lebenden Termine der Teams mit der **übergebenen** Kennung (`team.delete` seit #197: dieselbe wie das Team, siehe [Teams](teams-und-mitgliedschaften.md)); früher gelöschte Termine behalten ihre Gruppe.
- **Filter:** `deleted_at IS NULL` in `find_appointment`, `entry::get_row`, beiden Listenabfragen und den Abfragen von `update` und `cancel` (Team-Lesen und Sperre). Ein gelöschter Termin ergibt überall `not_found`. Die Sperrabfrage in `update` nutzt `fetch_optional`, damit ein zwischen Team-Lesen und Sperre gelöschter Termin `not_found` statt `internal` ergibt. **Neue Abfragen auf `appointment` müssen den Filter selbst setzen.**
- **Bereinigung:** siehe [Bereinigung](bereinigung-geloeschter-teams.md); `purge_appointments` entfernt auch einzeln gelöschte Termine nach 30 Tagen. Seit #199 auch deren Rückmeldungen und Verlauf.
- **Tests:** `appointment_delete.rs` (alle Operationen `not_found`, Liste ohne den Termin, einzelnes Löschen und Wiederholung, Löschen mit Teams und Gruppenkennung), `appointments_schema.rs` (`appointment_deletion_state`), `team_purge.rs` (Bereinigung).

## Operation `appointment.delete` (#289)
- **Code:** `appointments/delete.rs` (`AppointmentDelete`, `Mode::Write`, Scope `Authenticated`). Eingabe `id`, Ausgabe `{ id, title }` (kein `AppointmentDetail`, denn gelöschte Termine liest keine Abfrage mehr; die Oberfläche zeigt „Termin gelöscht“ mit Titel).
- **Ablauf:** `team_id` ohne Sperre lesen, `lock_member_team` (`FOR UPDATE`, eigene Zeile), Titel mit `SELECT … FOR UPDATE` auf den Termin, dann `delete_appointment`. Reihenfolge Team vor Termin wie bei `cancel`. Nichtmitglied, Gast, unbekannter oder bereits gelöschter Termin und gelöschtes Team ergeben `not_found` ohne Parameter; **nicht idempotent** (wie `team.delete`). Geplant, abgesagt und vergangen lassen sich löschen.
- **Verlauf und Ereignis:** Aktion `appointment.delete`, `previous_state` mit dem Titel (nur Vorschau des Probelaufs, der Verlauf speichert keine Zustände); Ereignis `appointment.deleted` mit `id`, `team_id`, `deletion_group_id`. Entscheidung PO 2026-12-17: niemand wird benachrichtigt, das Ereignis hat keinen Verbraucher.
- **Test mit festgehaltener Transaktion:** `appointment_delete_operation.rs` hält per `UPDATE` die Terminzeile fest, startet das Löschen, wartet in `pg_stat_activity` auf `wait_event_type = 'Lock'` und bestätigt dann; das Löschen muss den neuen Titel melden. Ohne `FOR UPDATE` schlägt er fehl (geprüft). **Stolperstein:** Der reine Wettlauf mit `cancel`/`update` (Trigger mit `pg_sleep`) belegt die Sperre des Löschens nicht, denn `UPDATE … WHERE deleted_at IS NULL` und die Sperren der anderen Operationen halten die Reihenfolge auch ohne sie; er prüft nur, dass das Ergebnis nie zwischen den Zuständen liegt.

## Operation `appointment.restore` (#412)
- **Code:** `appointments/restore.rs` (`AppointmentRestore`, `Mode::Write`, Scope `Authenticated`). Eingabe `id`, Ausgabe `{ id, title }` wie `delete`. Setzt `deleted_at` und `deletion_group_id` auf `NULL`; Status, Rückmeldungen und alles andere bleiben, `response.summary` zeigt die Antworten sofort wieder.
- **Frist:** `deleted_at >= now() - make_interval(days => DELETION_RETENTION_DAYS)` in beiden Abfragen (Team lesen und Sperre), die Datenbank entscheidet die Zeit. Unbekannt, lebend, abgelaufen, Nichtmitglied, Gast und Termin eines **gelöschten Teams** ergeben `not_found` ohne Parameter; ein Termin, der mit seinem Team gelöscht wurde, kommt nur mit `team.restore` (#411) zurück.
- **Sperren:** wie `delete` (Team ohne Sperre lesen, `lock_member_team`, Termin `FOR UPDATE`). Die Teamsperre schließt das gleichzeitige `team.delete` aus und serialisiert zwei gleichzeitige Wiederherstellungen.
- **Verlauf und Ereignis:** Aktion `appointment.restore`, `bundle_id` = Gruppenkennung der Löschung (vor dem Zurücksetzen gelesen); Ereignis `appointment.restored` mit `id`, `team_id`, `deletion_group_id`, ohne Verbraucher (PO 2026-12-23).
- **Tests:** `appointment_restore.rs`, darunter zwei Tests mit festgehaltener Transaktion (Team wird gleichzeitig gelöscht; zwei Wiederherstellungen). Ohne `lock_member_team` (nur `is_member`) scheitern beide (geprüft).
- **Stolperstein `main`:** Zwei Migrationen mit Version `20261223000002` (`email_confirmation`, `history_indexes`) blockieren `migrate` und `#[sqlx::test]`; lokal half Umbenennen ohne Commit. Außerdem fehlte nach #430 an sechs `Change`-Aufrufen `bundle_id: None` (in #412 mit eigenem Commit ergänzt).

## Benachrichtigungen zu Termin-Ereignissen (#251)
`appointment.created|updated|cancelled` führen über Planer zu Benachrichtigungen der Teammitglieder (ohne Auslöser); Einzelheiten, Parameter und Texte in [Zustellung](zustellung.md#termin-ereignisse-251). Die Ereignis-Nutzlast (`id`, `team_id`, `changed`, `previous_*`) ist für die Planer unverändert; `appointment.updated` mit nur `description` in `changed` bleibt ohne Meldung.

## Termin-Zugang einer Person (#531)
Ein Konto, das Antworten über einen Termin-Gastlink übernommen hat (`guest.claim`, #463), behält Zugang zu **diesem einen Termin**, ohne Mitglied zu werden (Entscheidung PO 2026-12-25, Story #54, Variante a).
- **Tabelle** `appointment_access (person_id, appointment_id, created_at)`, PK über beide, `appointment_id` mit `ON DELETE CASCADE` (die Bereinigung löscht den Termin; Test `purge_removes_the_access_with_the_appointment`). Migration `20261225000000_appointment_access.sql`. Es gibt **keine** gespeicherte Ablaufzeit (Abweichung vom Vorschlag im Issue): Gültig ist der Zugang bis `ends_at` + 30 Tage (`LINK_LIFETIME_DAYS`, in Stunden gerechnet) und liest das Ende aus dem Termin, ein verschobener Termin nimmt ihn mit. Termin ohne Ende, gelöschter Termin oder gelöschtes Team: kein Zugang.
- **Modul** `appointments/access.rs`: `grant_appointment_access` (idempotent, nur für `guest.claim`, keine Operation), `has_appointment_access`, `lock_appointment_access_shared` (Team `FOR SHARE`, danach erneute Prüfung, wie `lock_member_team_shared`).
- **Wirkung:** `appointment.get` und `response.summary` lassen Zugang statt Mitgliedschaft genügen; `response.set` setzt die eigene Antwort mit Zugang. Die Listen der Antwortübersicht bleiben die der Mitglieder (Zugang zählt wie ein Gast nicht mit, auch die Antwort des Kontos steht nicht darin; Auslegung von „wie bei Gästen heute“). Ändern, absagen, löschen und alles am Team bleiben Mitgliedern vorbehalten, keine Änderung an `appointment.list`.
- **Offen:** `appointment.get` liefert wie für Mitglieder `team_id` und `team_name`. `message.*` kennt den Zugang noch nicht.
- **Tests:** `crates/chronos/tests/appointment_access.rs`. Stolperstein: Ändert sich eine Beschreibung, müssen die `.snap`-Dateien (`insta`) und `frontend/packages/api/schema.json` nachgezogen werden; `cargo insta test --accept` über den Workspace läuft fast eine Stunde, besser nur die betroffenen Testbinaries mit `INSTA_UPDATE=always`.
## Wiederherstellen mit dem Team (#411)
`restore_appointments_of_teams(conn, &[TeamId], group_id) -> Vec<AppointmentId>` (`appointments/delete.rs`): setzt `deleted_at` und `deletion_group_id` auf `NULL` für Termine der Teams **mit der Gruppenkennung der Löschung**; einzeln früher gelöschte Termine (andere Gruppe) bleiben gelöscht, Status unverändert. Aufrufer: `team.restore`, siehe [Teams](teams-und-mitgliedschaften.md). Ein einzelner Termin (#412) ist nicht Teil.

## Zugriff über `may_access` (#449)
`appointment.get` und `appointment.list` laufen über `may_access` und stehen auf `Scope::Participant`; Termin-Gäste und Gast-Mitglieder siehe [Gäste](gaeste.md).
