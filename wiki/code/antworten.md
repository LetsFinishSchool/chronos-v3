---
title: Antworten (Datenmodell)
type: code
sources:
  - issue:#449
  - crates/chronos/tests/guest_access.rs
  - issue:#300
  - issue:#301
  - crates/domain/src/responses/set.rs
  - crates/chronos/tests/response_set.rs
  - crates/chronos/migrations/20261218140000_response.sql
  - crates/domain/src/responses/mod.rs
  - crates/chronos/tests/responses_schema.rs
  - crates/chronos/tests/responses.rs
  - issue:#303
  - issue:#440
  - crates/domain/src/responses/summary.rs
  - crates/chronos/tests/response_summary.rs
  - docs/req42/05-modelle/M-001-fachdatenmodell.md
  - docs/req42/05-modelle/M-003-zustaende.md
  - docs/arc42/08-konzepte/K-001-fachmodell-und-persistenz.md
confidence: hoch
last-verified: 2026-12-27
---

# Antworten (Tabelle `response`, Modul `responses`, `response.set`)

- **Tabelle** (Migration `20261218140000_response.sql`): `response (id, appointment_id → appointment, person_id → person, status, created_at, updated_at)`, eindeutig je `(appointment_id, person_id)` (Bedingung `response_appointment_person_key`, `23505`), Index `response_person` auf `person_id`. Bedingung `response_status_known` (`accepted`, `declined`, `23514`).
- **Festlegungen (PO 2026-12-18):** Nur gegebene Antworten haben eine Zeile; „offen“ ist die Differenz zu den Mitgliedern des Teams (abgeleitet, kein Zustand `open`). „Zeitweise“ kommt später per Migration an der Bedingung. Kein Hinweistext. Gast-Schlüssel (#51) folgt per Migration; ein Löschzustand an `response` kommt nicht (#199), deshalb der Surrogat-Schlüssel `id` neben dem eindeutigen Paar.
- **Code:** `chronos_domain::responses` mit `ResponseStatus` (`Serialize`/`JsonSchema`, `snake_case`, englische Doc-Kommentare), `ResponseId`, `Response` (Zeiten als `Timestamp`), `upsert_response`, `find_response(appointment, person)`, `list_responses_of_appointment` (`sqlx::query!` auf `&mut PgConnection`). Keine Berechtigungs- oder Terminprüfung; das gehört in die Operationen (#301).
- **Upsert:** `INSERT … ON CONFLICT (appointment_id, person_id) DO UPDATE SET status, updated_at = now()`, danach `find_response`. `created_at` und `id` bleiben. **Stolperstein:** `now()` ist der Beginn der Transaktion; setzt und ändert man innerhalb **einer** Transaktion, ist `updated_at` gleich `created_at`. Der Test arbeitet deshalb mit einzelnen Anweisungen auf einer Verbindung (jede in eigener Transaktion).
- **Unbekannter Termin oder Person:** der Fremdschlüssel meldet `23503` als `sqlx::Error`; die Operationen prüfen vorher. `find_response` und `list_responses_of_appointment` filtern bewusst nicht nach gelöschten Terminen: Rückmeldungen haben **keinen eigenen Löschzustand** (Entscheidung PO 2026-12-23, #199). Sie hängen am Eigentümer; die Operationen erreichen sie nur über den lebenden Termin und sein lebendes Team (`not_found` sonst), und die Bereinigung löscht sie samt Verlauf (`object_kind = 'response'`, Objekt = Termin) mit dem Termin, siehe [Bereinigung](bereinigung-geloeschter-teams.md).
- **Tests:** `responses_schema.rs` (Status, Eindeutigkeit, Fremdschlüssel, Vorgaben), `responses.rs` (anlegen und ändern, finden, auflisten, Fremdschlüssel über das Modul).

## Operation `response.set` (#301)
- **Code:** `responses/set.rs` (`ResponseSetOperation`, `Mode::Write`, Scope `Authenticated`, Gäste folgen mit #51). Eingabe `appointment_id`, `status` als `String` (unbekannt → `validation_error` `field: status`, `reason: unknown`; „offen“ ist ebenfalls unbekannt), Ausgabe `{ appointment_id, status }`. Die Antwort gehört immer `ctx.principal()`.
- **Ablauf:** `team_id` ohne Sperre lesen, `lock_member_team_shared` (`FOR SHARE`, geerbt), Status prüfen, Termin `SELECT kind, status, starts_at <= now() … FOR SHARE`, Regeln, Zeile der Person `FOR UPDATE` lesen, nur bei Unterschied `upsert_response`, `record_change` (Aktion `response.accepted` oder `response.declined` je nach neuem Status, Objekt `response`, `object_id` = Termin; seit #440) und Ereignis `response.set` (`appointment_id`, `team_id`, `person_id`, `status`, `previous_status` nullable). Nichtmitglied, Gast, unbekannter oder gelöschter Termin und gelöschtes Team: `not_found` ohne Parameter, auch bei ungültigem Status (Mitgliedschaft zuerst).
- **Regeln** (`validation_error`, `field: appointment`): `deadline` → `no_response`, abgesagt → `cancelled`, `starts_at <= now()` → `started` (Datenbankzeit, kein Uhr-Mock; Tests setzen Beginn in Vergangenheit/Zukunft). Eine vorhandene Antwort bleibt nach Beginn unverändert.
- **Sperren:** Absagen und Löschen nehmen das Team `FOR UPDATE` und warten auf die geteilte Sperre; `set` sieht danach den neuen Zustand. Der Test hält eine Transaktion fest (`UPDATE appointment`), wartet auf `wait_event_type = 'Lock'` und bestätigt; ohne das `FOR SHARE` am Termin schlägt er fehl (geprüft).
- **Verlaufsaktion (#440):** Der Aktionsname trägt den Wert (Entscheidung PO 2026-12-24, K-004 unberührt, keine neue Spalte). Operations- und Ereignisname bleiben `response.set`, ebenso das Schema. Ältere Einträge mit Aktion `response.set` bleiben ohne Migration; Die Anzeige im Verlauf (ohne Wert für alte Einträge) folgt mit #414, #417, #410. Gleiche Antwort erneut schreibt weiterhin nichts.
- **Kein Verbraucher** für das Ereignis, die Leitung wird nicht benachrichtigt (#23).
- **Stolperstein:** Unter hoher Rechnerlast stürzte PostgreSQL im Container wiederholt ab (`untracked child process exited with exit code 2`), `#[sqlx::test]` meldete dann `PoolTimedOut`; Tests einzeln mit `-j 1` wiederholen. Parallele Erstantworten derselben Person (keine Zeile zum Sperren) schreiben beide Verlauf und Ereignis mit `previous_status = null`; bewusst hingenommen.
- **Tests:** `response_set.rs`.

## Operation `response.summary` (#303)

- **Modul** `responses/summary.rs`, Scope `Authenticated` (Gäste ergeben `not_found`), `Mode::Read`, kein Verlauf, kein Ereignis. Eingabe `appointment_id`; Ausgabe `responds`, `truncated`, `accepted`/`declined`/`open` je mit `count` und `people` (`id`, `display_name` nullable).
- **Ablauf:** Termin samt Team lebend suchen (sonst `not_found`), dann `is_member` des Aufrufers (sonst dasselbe `not_found`), dann eine Abfrage mit Fensterfunktionen. Termin ohne Ende: `responds: false`, alle Listen leer, keine Abfrage der Personen.
- **Eingeladene:** Personen (`person.kind = 'person'`, Gäste nicht) mit Zeile in `membership` im Team oder einem lebenden Unter-Team, je Person einmal (`DISTINCT`). Antworten verbindet die Abfrage von den Eingeladenen aus (`LEFT JOIN response`); Antworten Ausgeschiedener erscheinen deshalb nirgends, `open` = ohne Zeile.
- **Sortierung:** `lower(display_name) NULLS LAST, id`; höchstens 500 Personen je Liste (`PEOPLE_LIMIT`), `count` ist die volle Zahl, `truncated` gilt, sobald eine Liste kürzer als ihr `count` ist.
- **Tests:** `response_summary.rs` (gemischt und sortiert, Mitglieder von Unter-Teams sind nicht eingeladen (seit #481), Ehemalige und gelöschtes Unter-Team, Termin ohne Ende, `not_found` für Nichtmitglied/Gast/gelöscht/unbekannt, 601 Personen für `truncated`, Schema-Snapshot). Stolperstein: Weiches Löschen setzt `deleted_at` und `deletion_group_id` zusammen (Bedingung `*_deletion_state`).

## Gäste (#449)
`response.set` und `response.summary` stehen auf `Scope::Participant` und prüfen über `may_access`; `set` sperrt danach das Team `FOR SHARE` (Reihenfolge Team vor Termin bleibt). Die Übersicht führt Gäste mit Antwort mit `guest: true`, sie zählen nie als offen. Siehe [Gäste](gaeste.md).
