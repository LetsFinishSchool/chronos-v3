---
title: Teams und Mitgliedschaften (Datenmodell)
type: code
description: "Tabellen `team` und `membership`, Namensregel, Modul `chronos_domain::teams` und die Team-Operationen."
sources:
  - issue:#411
  - issue:#92
  - issue:#93
  - issue:#95
  - issue:#453
  - docs/req42/05-modelle/M-001-fachdatenmodell.md
  - docs/arc42/08-konzepte/K-001-fachmodell-und-persistenz.md
  - crates/chronos/migrations/20261204000000_team_membership.sql
  - crates/domain/src/teams/mod.rs
  - crates/chronos/tests/teams_schema.rs
  - crates/chronos/tests/teams.rs
  - crates/domain/src/teams/create.rs
  - crates/chronos/tests/team_create.rs
  - issue:#94
  - issue:#33
  - crates/chronos/migrations/20261211010000_team_soft_delete.sql
  - crates/domain/src/teams/delete.rs
  - crates/chronos/tests/team_delete.rs
  - crates/domain/src/teams/rename.rs
  - crates/chronos/tests/team_rename.rs
  - crates/domain/src/teams/list.rs
  - crates/chronos/tests/team_list.rs
  - issue:#186
  - issue:#187
  - issue:#188
  - issue:#189
  - docs/req42/05-modelle/M-002-berechtigungen.md
  - issue:#194
  - crates/domain/src/teams/delete_preview.rs
  - crates/chronos/tests/team_delete_preview.rs
  - issue:#195
  - issue:#197
  - crates/chronos/tests/team_delete_operation.rs
  - crates/domain/src/teams/membership.rs
  - crates/chronos/migrations/20261212020000_team_hierarchy.sql
  - crates/domain/src/teams/tree.rs
  - crates/chronos/tests/team_tree.rs
  - issue:#481
  - issue:#458
  - issue:#460
  - crates/domain/src/teams/add_member.rs
  - crates/chronos/tests/team_add_member.rs
  - crates/domain/src/teams/members.rs
  - crates/domain/src/teams/remove_member.rs
  - crates/domain/src/teams/leave.rs
  - crates/chronos/tests/team_members.rs
  - crates/chronos/tests/team_list.rs
confidence: hoch
last-verified: 2026-12-25
---

# Teams und Mitgliedschaften (Datenmodell, `team.create`, `team.list`, `team.delete_preview`)

- **Tabellen** (Migration `20261204000000_team_membership.sql`): `team (id, name, parent_team_id, created_at)` und `membership (person_id, team_id)`, Primärschlüssel je Paar, Fremdschlüssel auf `person` und `team`, Index `membership_team` für Mitglieder eines Teams. `parent_team_id` ist seit #186 nutzbar (siehe Abschnitt „Team-Baum“); die Mitgliedschaftsregel (seit #481 ohne Vererbung) steht unter „Mitgliedschaftsregel“; Unter-Teams anlegen: `team.create` mit `parent_team_id` (#188).
- **Namensregel als Datenbankbedingung:** `team_name_length`, `char_length(name) BETWEEN 1 AND 32` (Unicode-Zeichen, nicht Bytes; Entscheidung Product Owner). Die Rust-Konstante `TEAM_NAME_MAX_CHARS` spiegelt die Grenze; die Datenbank bleibt maßgeblich. Ein reiner Leerraum-Name erfüllt die Bedingung (nur „nicht leer“ verlangt).
- **Code:** Modul `chronos_domain::teams` (`TeamId`, `Team`, `create_team`, `find_team`, `add_member`, `members_of`) mit `sqlx::query!` auf `&mut PgConnection` (später aus `Context::db()`); `domain` bekam die Abhängigkeit `uuid`. Kein `created_at` im Rust-Typ (sqlx-Feature für Zeit fehlt, bewusst nicht ergänzt).
- **Tests:** `crates/chronos/tests/teams_schema.rs` (Schema: Einfügen, Duplikat `23505`, Namensregeln `23514`, Zeichen statt Bytes) und `teams.rs` (Abfragen). `add_member` ist idempotent (`ON CONFLICT DO NOTHING`, Rückgabe `false` bei Duplikat).
- **Nicht enthalten:** Keycloak (#29). Löschzustand: siehe unten (#33); Baumabfragen: siehe „Team-Baum“ (#186).

## Operation `team.create` (#93)
- **Code:** `crates/domain/src/teams/create.rs` (`TeamCreate`, Scope `Authenticated`, also keine Gäste, abgelehnt als `not_found`). Die Operation (Wurzel-Team; Unter-Teams siehe „Unter-Teams anlegen“, #188) fügt Team und Mitgliedschaft des Aufrufers ein, meldet `record_change` und das Ereignis `team.created` (Payload `id`, `name`); Verlauf und Outbox schreibt der Rahmen.
- **Validierung:** `validate_name` trimmt, zählt `chars().count()`. Fehler sind `ErrorCode::Validation` (Code `validation_error`, so benannt in E-005) mit Parametern `field=name`, `reason=empty|too_long`, bei zu lang zusätzlich `max=32`. Der Code ist neu im Rahmen; Operationen eigene Codes zu geben, hätte den geschlossenen `ErrorCode`-Enum aus `core` aufgebrochen. Frontend übersetzt über `reason`.
- **Tests:** `crates/chronos/tests/team_create.rs` (Rollback: Person vor dem Aufruf aus `person` löschen, dann scheitert die Mitgliedschaft am Fremdschlüssel `23503` nach dem Team-Insert; Snapshot `tests/snapshots/`).
- **Stolpersteine:** Ein Testbinary sieht Operationen nur, wenn es `chronos-domain` bindet (`use chronos_domain as _;`), sonst `unknown_operation`. `chronos schema` listet jetzt `team.create`; CI verlangt deshalb neu erzeugte `frontend/packages/api/schema.json` und `src/generated/` (`npm ci` im Ordner `frontend`, dann `npm -w @chronos/api run generate`). HTTP: siehe [HTTP-Endpunkt](http-endpunkt-operationen.md) (#96).

## Operation `team.rename` (#94)
- **Code:** `crates/domain/src/teams/rename.rs` (`TeamRename`, Parameter `team_id`, `name`; Scope `Authenticated`). Die Mitgliedschaft wird **in `run`** geprüft, nicht über den Scope: `Scope` kennt nur die Parameter, keine Datenbank. Nichtmitglied, Gast (Scope) und unbekannte Kennung ergeben alle `not_found`, Test `unknown_team_looks_exactly_like_a_team_of_others`. Die Mitgliedschaft wird vor der Namensprüfung verlangt, ein Nichtmitglied sieht auch bei ungültigem Namen nur `not_found`.
- **Mitgliedschaft:** `lock_member_team` liegt seit #187 in `membership.rs` und folgt der Mitgliedschaftsregel (eigene Zeile, siehe dort). `team.rename` gelingt nur Mitgliedern des Teams selbst, nicht denen eines Unter- oder Oberteams (seit #481).
- **Sperre:** Die Abfrage Team plus Mitgliedschaft nutzt `FOR UPDATE OF team`, damit zwei gleichzeitige Umbenennungen einen richtigen Vorher-Zustand schreiben. Gegenprobe (vor #173 mit `previous_state`, jetzt mit `previous_name` im Ereignis): ohne `FOR UPDATE` schlägt `concurrent_renames_report_a_consistent_chain_of_previous_names` fehl.
- **Verlauf:** Aktion `team.rename` mit Akteur und Zeitpunkt, ohne alten oder neuen Namen: `history` speichert seit #173 keinen Vorher-Zustand (K-004, siehe [Operationsrahmen](operationsrahmen.md)). `Change` trägt `previous_state` und `new_state` nur für die Vorschau des Probelaufs. Der alte Name steht im Ereignis (`previous_name`).
- **Ereignis:** `team.renamed` mit `id`, `name`, `previous_name` (Outbox, nicht Verlauf). Gleicher Name (nach Trimmen, Groß-/Kleinschreibung zählt) liefert das unveränderte Ergebnis ohne Verlauf und Ereignis.
- **Snapshots:** `team_create` und `team_rename` pinnen nur noch die eigene Operation aus `Frame::describe()` (vorher die ganze Liste), sonst ändert jede neue Operation alle älteren Snapshots. `tests/cli.rs` erwartet die Namen der registrierten Operationen und muss pro neuer Operation angepasst werden.

## Operation `team.list` (#95, Baum #189)
- **Code:** `crates/domain/src/teams/list.rs` (`TeamList`, `Mode::Read`, Parameter leer `{}`). Antwort `{ "teams": [{ "id", "name", "parent_team_id", "member" }] }` als **flache Liste in Tiefensuche-Reihenfolge**: Wurzeln nach Name, dann Kennung, jedes Kind direkt nach seinem Elternteil, ebenso sortiert. **Seit #481** sind nur die Teams mit eigener Zeile sichtbar (`teams_of`); Unter-Teams ohne eigene Zeile fehlen (vorher alle lebenden Unter-Teams mit `member = false`, PO-Festlegung 2026-12-11 / #214, durch die Regel „keine Vererbung“ vom 2026-12-24 abgelöst). `member` bleibt im Schema und ist immer `true`. `forest_of` in `tree.rs` ordnet die übergebenen Teams zum Wald; ein Elternteam, das nicht in der Antwort steht, macht das Kind zur Wurzel.
- **Zwei Abfragen, kein N+1:** `teams_of` liefert die Mitgliedschaftsmenge, `forest_of` (`tree.rs`, nur im Crate sichtbar) ordnet genau diese Teams (seit #481 ohne Nachkommen) in **einer** rekursiven Abfrage (Pfad aus Geschwister-Rängen wie bei `descendants_of`, Rang nur über die übergebenen Teams). Die Sortierung bleibt damit in der Datenbank (Kollation wie in `teams_of`/`descendants_of`), nicht in Rust.
- **`parent_team_id`:** Ist das Elternteil nicht in der Antwort (Wurzel, oder gelöschtes Elternteil über einem lebenden Mitglieds-Team), steht `null`; die Antwort ist immer ein vollständiger Wald, das Frontend braucht keinen Sonderfall. Das Feld ist im Schema **erforderlich und nullable**: `#[schemars(required)]` allein ließ das `null` aus dem Schema fallen (Typ wäre `string`), deshalb `schema_with = "nullable_team_id"`.
- **Gäste und Regel:** Gäste (`ActorKind::Guest`) bekommen ihre Teams flach mit `parent_team_id = null`, auch wenn sie Mitglied von Ober- und Unter-Team sind; Personen bekommen den Wald. Die Regel steht in SQL an drei Stellen in `membership.rs` (`is_member`, `teams_of`, `person_members_of`); wer sie ändert, ändert alle.
- **Geltungsbereich `Public`:** `Authenticated` lehnt Gäste ab, die Anforderung verlangt aber Teams für Gäste (nach M-002 Mitglied des konkreten Teams). Der Rahmen kennt keinen Bereich „nur der Aufrufer“; die Abfrage nimmt die Kennung aus dem Principal, ein Parameter für eine fremde Person existiert nicht (Test: ein unbekanntes Feld `person` ändert nichts).
- **Tests:** `crates/chronos/tests/team_list.rs` (leere Liste, flache Teams, Wurzel mit mehreren Ebenen in Tiefensuche, Mitglied nur eines Unter-Teams (nur dieses Team, als Wurzel), Mitglied der Wurzel sieht Unter-Teams ohne Zeile nicht, Namensgleichheit nach Kennung, Kette mit zwölf Ebenen, gelöschte Äste, gelöschtes Elternteil über lebendem Mitglieds-Team, Gast flach, Lesen schreibt weder `history` noch `outbox`); der Schema-Snapshot pinnt nur `team.list`. Wer `team.list`-Antworten in anderen Tests vergleicht (`team_delete.rs`, `team_http.rs`), muss `parent_team_id` und `member` mitführen.
- **Frontend:** `Team` in `frontend/app/src/lib/teams/api.ts` ist `Pick<TeamEntry, "id" | "name">`, weil `team.create` und `team.rename` nur diese zwei Felder liefern; die Baumdarstellung folgt mit #190.

## Team-Baum (#186)
- **Migration** `20261212020000_team_hierarchy.sql`: Index `team_parent`, `CHECK (parent_team_id <> id)` als `team_not_own_parent`, Trigger `team_acyclic` (`BEFORE UPDATE OF parent_team_id`, SQLSTATE `23514`, Constraint-Name `team_acyclic`). Der Trigger steigt vom Elternteil des neuen Elternteils auf und lehnt ab, wenn er das Team selbst trifft; der Selbstverweis bleibt so bei `team_not_own_parent`. Er nimmt eine Advisory-Sperre (`pg_advisory_xact_lock`), damit zwei gleichzeitige Umhängungen zusammen keinen Zyklus schließen. Beim Anlegen entsteht kein Zyklus (neue Teams haben keine Kinder); Umhängen gibt es in F-001 nicht.
- **Zeitstempel:** Das Issue nannte `20261212000000`, aber `20261212010000_person_kind_rule` war schon vergeben; „hinter allen vorhandenen“ verlangt den späteren Stempel.
- **Abfragen** `chronos_domain::teams::{ancestors_of, descendants_of}` (`tree.rs`, `WITH RECURSIVE`): Oberteams nächstes zuerst; Teilbaum in Tiefensuche mit Geschwistern nach Name, dann Kennung (Reihenfolge über einen Pfad aus Geschwister-Rängen, `ORDER BY path`). Beide ohne das Team selbst. **Gelöschte Teams (#33) fehlen:** `descendants_of` filtert `deleted_at IS NULL` im Rang-Schritt, ein gelöschter Ast fällt samt Teilbaum heraus; `ancestors_of` läuft über gelöschte Oberteams hinweg und filtert nur die Ausgabe, sonst fehlten bei einem gelöschten Team auch die lebenden Oberteile oberhalb der gelöschten Gruppe.
- **Tests:** `crates/chronos/tests/team_tree.rs` (Zyklen, Umhängen, Kette mit zehn Ebenen, breiter Baum mit Namensgleichheit). Die Tests prüfen den Constraint-Namen über `as_database_error().constraint()`.

## Mitgliedschaftsregel (#187)
- **Ort:** `crates/domain/src/teams/membership.rs`, einzige Stelle der Regel (M-002): `is_member(conn, person, team)`, `lock_member_team(conn, person, team) -> Option<String>` (Name; sperrt `FOR UPDATE`, vorher aus `rename.rs`) und `teams_of` (vorher in `mod.rs`). Spätere Aufrufer (Unter-Team anlegen, `team.delete`, Termin-Prüfung) rufen diese Funktionen, keine eigene Abfrage.
- **Regel:** Eine Person (`person.kind = 'person'`) ist Mitglied eines Teams, wenn sie dort eine eigene Zeile in `membership` hat (#481, PO 2026-12-24; vorher auch über ein Unter-Team nach oben). Für Gäste gilt dasselbe. Alles andere (`rule`) hat keine Mitgliedschaften. Die Mitgliedschaft im Oberteam ist nur Voraussetzung, um ein Unter-Team anzulegen, keine Folge. Bestehende Daten wurden nicht umgeschrieben: Wer bisher nur in einem Unter-Team steht, verliert den Zugang zum Oberteam.
- **Gelöschte Teams (#33)** zählen nicht als Mitgliedschaft; die Abfragen filtern auf `deleted_at IS NULL`. `ancestors_of` steigt dagegen über gelöschte Oberteams hinweg, um die lebenden darüber zu liefern.
- **Umsetzung:** `is_member` und `teams_of` lesen nur `membership` mit Join auf lebende `team`-Zeilen, ohne Rekursion und ohne Unterscheidung nach `person.kind`; seit #481 gibt es keinen Weg über Ober- oder Unter-Teams mehr. Die Regel steht zusätzlich in `person_members_of` (Empfänger der Termin-Benachrichtigungen); eine Regeländerung betrifft alle drei.
- **Sperre:** `lock_member_team` prüft zuerst mit `is_member` und sperrt dann die Teamzeile (zwei Anweisungen). Eine einzige Anweisung mit der Bedingung zweimal im Text ging nicht: `sqlx::query!` expandiert eigene `macro_rules!` innerhalb von `concat!` nicht, die Bedingung ließe sich nicht teilen. Vorteil: Ein Nichtmitglied hält nie eine Sperre. Nachteil: Die Mitgliedschaft ist nach der Prüfung nicht gesperrt; solange es kein Entfernen gibt (F-002), ist das folgenlos, bei F-002 neu bewerten.
- **Tests:** `tests/teams.rs` (Mitglied nur des Enkels, keine Wirkung auf andere Teams, Gast, gelöschte Teams, `teams_of` nach Name und Kennung sortiert), `team_rename.rs` (Umbenennen über Unter-Team, Geschwister und Kinder verwehrt, Gast), `team_list.rs` (seit #189 Baum, siehe `team.list`). Operationsschemas unverändert.

## Unter-Teams anlegen (#188)
- **Keine eigene Operation:** `team.create` bekommt `parent_team_id` (optional, `TeamId`; fehlt er oder ist `null`, entsteht ein Wurzel-Team wie vorher). Ausgabe und Ereignis `team.created` tragen `parent_team_id` (bei Wurzel `null`); `create_team(conn, name, parent)` nimmt das Elternteam als dritten Parameter.
- **Berechtigung:** `lock_member_team_shared(conn, person, team) -> bool` in `membership.rs`: `is_member` (eigene Zeile), dann `SELECT … FOR SHARE OF team` mit `deleted_at IS NULL`. Nichtmitglied, Gast (schon über `Scope::Authenticated`), unbekannt und gelöscht ergeben `not_found` ohne Parameter; die Prüfung kommt vor der Namensprüfung. Geteilte statt exklusive Sperre: gleichzeitiges Anlegen mehrerer Unter-Teams blockiert sich nicht, nur `delete_team_tree` (UPDATE) wartet und die Prüfung sieht danach `deleted_at`.
- **Gegenprobe:** Ohne `FOR SHARE` schlägt `creating_waits_for_a_concurrent_delete_and_then_finds_the_parent_gone` fehl (die Prüfung wartet nicht). Der Test hält das Löschen mit einer offenen Transaktion fest und wartet über `pg_stat_activity`, wie `team_delete.rs`.
- **Tests:** `team_create.rs` (Unter-Team mit Verlauf und Ereignis, Kette über vier Ebenen: Mitglied nur des Blatts legt dort an, aber nicht unter der Wurzel, `not_found`-Fälle ohne Schreibzugriff, Namensregeln, Probelauf), `teams.rs` (`lock_member_team_shared`). Schema-Snapshot und `frontend/packages/api` neu erzeugt.

## Operation `team.delete_preview` (#194)
- **Code:** `crates/domain/src/teams/delete_preview.rs` (Strukturen `PreviewTeamDelete`, `TeamDeletePreview`, Operation `TeamDeletePreviewOperation`; Parameter `team_id`; `Mode::Read`, Scope `Authenticated`). Ausgabe `{ id, name, sub_teams, appointments }`, `sub_teams` = `descendants_of(...).len()`, also lebende Unter-Teams beliebiger Tiefe ohne das Team selbst. `appointments` (seit #197) zählt die lebenden Termine des Teams und dieser Unter-Teams in einer eigenen `query_scalar!` (`team_id = ANY(...) AND deleted_at IS NULL`, lesend ohne Zeilensperre); das Ticket hieß „`events`“, der Name kollidiert mit den Ereignissen der Outbox und der Veranstaltung (F-004).
- **Warum eigene Operation:** `Run::DryRun` ist über HTTP nicht erreichbar, die Bestätigung braucht die Zahl vor dem Löschen; der Assistent (RB-011) nutzt dieselbe Operation.
- **Berechtigung:** `is_member` (eigene Zeile), dann `find_team`. Nichtmitglied, unbekannte und gelöschte Kennung ergeben `not_found`, ein Gast wird schon vom Scope abgelehnt.
- **Stolperstein:** Nicht `lock_member_team` verwenden. Lesende Operationen laufen in `SET TRANSACTION READ ONLY`, `FOR UPDATE` scheitert dort. Für Lesen also `is_member` plus `find_team`.
- **Tests:** `crates/chronos/tests/team_delete_preview.rs` (Zählung, zwei Ebenen, gelöschter Ast, Mitglied nur eines Unter-Teams sieht Oberteam nicht, Geschwister, `not_found` ununterscheidbar, Gast, kein `history`/`outbox`, Schema-Snapshot). `tests/cli.rs` erwartet die Namensliste (jetzt vier Operationen). `.sqlx` seit #197 mit der Terminzählung; Tests dazu: Zählung über Team, Unter-Team, geschwisterliche, gelöschte Teams und Termine; Mitglied nur eines Unter-Teams sieht nur dessen Zahl und kann das Oberteam nicht abfragen.

## Operation `team.delete` (#195)
- **Code:** `TeamDelete` in `teams/delete.rs` neben `delete_team_tree` (`Mode::Write`, `Scope::Authenticated`, Parameter `team_id`, Ausgabe `{ id, deleted_teams }`, die Zahl zählt das Team mit). Ablauf: `lock_member_team` (`FOR UPDATE`, Vererbung nach oben), dann `delete_team_tree`. Nichtmitglied, Gast, unbekannte und bereits gelöschte Kennung ergeben `not_found` ohne Parameter. Die Operation verlangt keinen Bestätigungsparameter (Sache der Oberfläche, #196).
- **Verlauf und Ereignis:** je gelöschtem Team ein `record_change` (Aktion `team.delete`, `previous_state` mit dem Namen nur für die Vorschau des Probelaufs, `new_state` leer); alle Zeilen teilen die `correlation_id` des Aufrufs. Ausgabe `{ id, deleted_teams, deleted_appointments }` (Letzteres seit #197). Ereignis `team.deleted` mit `id`, `name`, `deletion_group_id`, `team_ids` (das Team zuerst, dann Ebene für Ebene). Entscheidung Product Owner 2026-12-11: keine Benachrichtigung, das Ereignis hat keinen Verbraucher. `history.bundle_id` trägt seit #34 die Gruppenkennung der Löschung (bei allen Teams gleich).
- **Nebenläufigkeit mit `team.create`:** Die Anlage hält `FOR SHARE` auf dem Elternteil (#188), `delete_team_tree` aktualisiert die Ebenen nacheinander und wartet an dieser Zeile. Danach findet die nächste Ebenenabfrage das neue Team (es wird mitgelöscht), oder die Anlage sieht `deleted_at` und endet mit `not_found`. Test `creating_under_a_team_that_is_being_deleted_never_leaves_a_live_team_below` (`team_delete_operation.rs`): Die Anlage wird mitten in der Transaktion festgehalten, indem eine zweite Transaktion die `person`-Zeile des Aufrufers mit `FOR UPDATE` sperrt (der Fremdschlüssel der Mitgliedschaft verlangt `FOR KEY SHARE`); dann startet das Löschen und der Test wartet über `pg_stat_activity`, bis zwei Anweisungen auf Sperren warten. Gegenprobe: ohne `FOR SHARE OF team` in `lock_member_team_shared` wartet das Löschen nicht, der Test läuft in sein Zeitlimit und schlägt fehl.
- **Tests:** `team_delete_operation.rs` (Wurzel mit zwei Ebenen: Liste, `team.rename` ergibt `not_found`, eine Gruppenkennung und Zeit, Verlauf, Ereignis; Unter-Team lässt Oberteam und Geschwister bestehen; Mitglied nur eines Unter-Teams löscht das Oberteam nicht (`not_found`), Mitglied nur des Oberteams nicht das Unter-Team; `not_found`-Fälle ohne Schreibzugriff; Probelauf). Schema-Snapshot pinnt nur `team.delete`; `cli.rs` erwartet den Namen in der Liste.

## Löschzustand (#33)
- **Spalten** (Migration `20261211010000_team_soft_delete.sql`): `team.deleted_at timestamptz` und `deletion_group_id uuid`, beide NULL bei lebenden Teams, `CHECK team_deletion_state` verlangt beide zugleich gesetzt oder beide NULL, Teilindex `team_deleted_at` (nur gelöschte Zeilen, für die Bereinigung nach 30 Tagen, #193). Der Dateiname trägt den im Ticket genannten Zeitstempel und liegt damit vor `20261212010000_person_kind_rule.sql`; sqlx wendet sie auf einer schon weiter migrierten Datenbank trotzdem an.
- **`delete_team_tree(conn, TeamId) -> DeletedTeams { group_id, team_ids }`** (`teams/delete.rs`): Gruppenkennung per `gen_random_uuid()`, Zeit ist `now()` der Transaktion, der Aufrufer öffnet sie. Markiert das Team, dann **ebenenweise** alle lebenden Kinder von Teams der Gruppe, bis ein `UPDATE … RETURNING` nichts mehr trifft. Eine einzige rekursive Abfrage würde ein gleichzeitig angelegtes Unter-Team (`team.create` sperrt das Elternteil mit `FOR SHARE`, #188) verpassen. Ein bereits gelöschtes Team ändert nichts (`team_ids` leer), ein früher gelöschter Unterast behält seine Gruppe.
- **Abfragen:** `find_team`, `teams_of`, `members_of` und die Sperrabfrage in `team.rename` filtern `deleted_at IS NULL` (also auch `team.list` und `not_found` bei `team.rename`). `add_member` sperrt das Team mit `FOR SHARE` und liefert für ein gelöschtes Team `sqlx::Error::RowNotFound` (nicht `false`, das bleibt „schon Mitglied“). Mitgliedschaftszeilen bleiben bei der Löschung bestehen. Neue Abfragen auf `team` müssen den Filter selbst setzen. Die Prüfung des Elternteils in `team.create` steht seit #188 (siehe „Unter-Teams anlegen“).
- **Test des Zwischeneinfügens:** `tests/team_delete.rs` hält die erste Ebenenabfrage mit einer Zeilensperre (`FOR UPDATE` auf ein Kind in einer zweiten Transaktion) fest, wartet über `pg_stat_activity` (`wait_event_type = 'Lock'`) und legt dann ein weiteres Kind an; erst die nächste Ebenenabfrage findet es.
- **Nicht enthalten:** Wiederherstellen (#35, #36).

## Stolperstein beim lokalen Lauf
Neue `query!` brauchen eine migrierte Datenbank beim Kompilieren. Auf frischer DB scheitert der erste Build an `_sqlx_migrations`; erst `SQLX_OFFLINE=true cargo run -q -p chronos -- migrate`, dann normal bauen. Läuft in einem anderen Worktree schon ein Postgres auf Port 54329, einen eigenen Container mit anderem Host-Port starten (`docker run … -p 127.0.0.1:54333:5432 -v …/init-roles.sql:/docker-entrypoint-initdb.d/10-init-roles.sql:ro`) und beide URLs darauf richten. Der Port von `docker compose` war im Agenten-Setup wieder nicht erreichbar, der Socket-Workaround aus [Datenbankanbindung](datenbank-und-migrationen.md) funktioniert (Container mit `-v /tmp/c92pg:/var/run/postgresql`, `init-roles.sql` als Init-Skript, `?host=/tmp/c92pg` in den URLs).

## Termine mitlöschen (#197)
- **`team.delete`:** Nach `delete_team_tree` ruft `run` in derselben Transaktion `appointments::delete_appointments_of_teams(conn, &team_ids, group_id)` auf (das Team hält `lock_member_team` schon). Termine bekommen mit demselben `deletion_group_id` wie das Team den Löschzustand, damit sie mit dem Team wiederherstellbar bleiben (#35); früher einzeln gelöschte Termine behalten ihre Gruppe. Ausgabe `{ id, deleted_teams, deleted_appointments }`, Ereignis `team.deleted` zusätzlich mit `deleted_appointments` (Anzahl). **Annahme, vom PO im PR zu bestätigen:** kein eigener Verlaufseintrag je Termin, nur die Zeilen der Teams (wie bei Mitgliedschaften).
- **Nebenläufigkeit:** `appointment.create` hält `FOR SHARE` auf dem Team des Termins (auch ein Unter-Team). Der `UPDATE` der Ebene in `delete_team_tree` wartet an dieser Zeile, `delete_appointments_of_teams` läuft danach als neue Anweisung (READ COMMITTED) und sieht den Termin. Test `creating_an_appointment_while_the_team_is_being_deleted_leaves_no_living_appointment` (Technik wie bei `team.create`, `person`-Zeile mit `FOR UPDATE` festhalten, auf zwei wartende Sperren warten); ohne den Aufruf schlägt er fehl (geprüft).
- **Bereinigung:** Nach 31 Tagen entfernt `team.purge_expired` Team und mitgelöschte Termine (Test in `team_purge.rs`); kein neuer Code nötig, siehe [Bereinigung](bereinigung-geloeschter-teams.md).
- **Schema und Typen:** `team.delete`/`team.delete_preview` im Schema-Snapshot, `frontend/packages/api/schema.json` und `generated/types.ts` neu erzeugt; die Oberfläche nutzt die neuen Felder noch nicht (eigene Tasks).

## Mitglieder ansehen, entfernen, verlassen (#458)
- **Maßgeblich ist der PO-Kommentar vom 2026-12-24 (keine Vererbung):** Das Ticket nennt noch `inherited_from`, `still_member` und Mitgliedschaft über Unter-Teams; das alles entfällt. Es gibt nur direkte Mitglieder und Team-Gäste.
- **`team.members`** (`teams/members.rs`, `Authenticated`, lesend): `{ members: [{ person_id, name|null, guest, self }], truncated }`, höchstens 500, sortiert nach `lower(display_name)` (ohne Namen zuletzt), dann Kennung; eine Abfrage mit `LIMIT 501`. Nichtmitglied, Gast, unbekanntes und gelöschtes Team: `not_found`. Gäste erscheinen nur mit gültigem Link; die Gültigkeitsbedingung steht dafür als SQL-Kopie der Regel aus `core::invite_links::find` in der Abfrage (nicht widerrufen, Team-Link nicht abgelaufen und Team lebt, Termin-Link bis Terminende + 30 Tage). Ändert sich diese Regel, muss `members.rs` mit.
- **`team.remove_member` / `team.leave`** (`remove_member.rs`, `leave.rs`, schreibend): gemeinsame Funktion `remove_membership`: `lock_member_team` (Team `FOR UPDATE`), dann Zeile prüfen (`validation_error`, Feld `person`, Grund `not_direct` bei fehlender eigener Zeile, auch bei Mitgliedschaft nur in einem Unter-Team), dann Grund `last_member`, dann `DELETE`. **Letztes Mitglied** heißt: keine andere Person (`kind = 'person'`) im Team; Gäste zählen nicht als Ersatz (sie können das Team nicht verwalten), dürfen aber jederzeit entfernt werden. Das ist eine Auslegung des Tickets („niemand mehr Mitglied“). `team.leave` kennt `not_direct` praktisch nicht mehr, weil `is_member` bereits die eigene Zeile verlangt.
- **Sperre:** `lock_member_team` prüft die Mitgliedschaft nach der Sperre erneut; wer auf die Sperre wartete und inzwischen entfernt wurde, bekommt `not_found` (Test `a_caller_removed_while_waiting_for_the_lock_is_turned_away`). Das löst den Vermerk „bei F-002 neu bewerten“ aus „Mitgliedschaftsregel“ ein.
- **Verlauf und Ereignisse:** Aktionen `team.member_remove` und `team.member_leave` (Objekt `team`), Ereignisse `team.member_removed` (`team_id`, `person_id`, `removed_by`) und `team.member_left` (`team_id`, `person_id`). `record_change` steht in jeder Operationsdatei, weil der Architekturtest `every_write_operation_records_history_or_is_an_exception` je Datei sucht. Antworten (`response`) der entfernten Person bleiben, zählen in `response.summary` nicht mehr (Test).
- **Tests:** `crates/chronos/tests/team_members.rs` (20 Tests inkl. gleichzeitiges Entfernen und Verlassen zweier Mitglieder; Schema-Snapshots je Operation `team_members__team.*.snap`). Stolperstein: Tests mit `#[sqlx::test]` brauchen unter Last (mehrere Agenten) Minuten; `pkill -f` auf den Testbefehl beendet bei Aufruf in derselben Shell auch sich selbst.

## Hinzufügen aus dem Oberteam (#460)
- **Regel (PO 2026-12-23/24):** Direktes Hinzufügen nur zu **Unter-Teams** und nur für Personen (`kind = 'person'`, nie Gäste) mit eigener Zeile im **direkten** Oberteam. Wurzel-Teams: nur per Link. Maßgeblich ist der Kommentar „keine Vererbung“: Das Ticket nannte noch „auch über ein Unter-Unter-Team“ und „direkt oder geerbt“; beides entfällt. Der Aufrufer braucht eine eigene Mitgliedschaft im Unter-Team (`is_member`), ein Mitglied nur eines Unter-Unter-Teams bekommt `not_found`.
- **`team.add_candidates`** (`teams/add_member.rs`, `Authenticated`, lesend): `{ team_id, query? }` → `{ candidates: [{ person_id, name|null }], truncated }`, höchstens 200 (`LIMIT 201`), sortiert nach `lower(display_name)` (ohne Namen zuletzt), dann Kennung. Kandidaten: Personen im Oberteam ohne eigene Zeile im Team. Suche über `position(lower(q) IN lower(name))`, kein `LIKE`, damit `%` und `_` keine Platzhalter sind; leerer oder nur aus Leerraum bestehender Text filtert nicht.
- **`team.add_member`** (schreibend): `{ team_id, person_id }` → `{ team_id, person_id, added }`. Fehler: Nichtmitglied, Gast, unbekanntes oder gelöschtes Team `not_found`; Wurzel-Team `validation_error` Feld `team_id`, Grund `no_parent` (auch bei `add_candidates`); Person nicht im Oberteam (auch Gast, unbekannte Kennung) Feld `person`, Grund `not_in_parent`. Schon Mitglied: `added: false`, kein Verlauf, kein Ereignis. Verlauf `team.member_add` (Objekt `team`), Ereignis `team.member_added` mit `team_id`, `person_id`, `via: "direct"`, `added_by`.
- **Sperren:** Team geteilt (`lock_member_team_shared`, wie `team.create`), dann die Mitgliedschaftszeile des Kandidaten im Oberteam mit `FOR SHARE OF membership` (in Unterabfrage in `EXISTS`). `team.remove_member` und `team.leave` löschen diese Zeile erst nach dem Warten; ein gleichzeitig aus dem Oberteam entfernter Kandidat wird nicht mehr aufgenommen. Tests: `a_candidate_removed_from_the_parent_while_waiting_is_not_added`, `adding_while_the_team_is_deleted_…` (Technik wie bei #458: Testtransaktion hält die Sperre, `pg_stat_activity` zeigt das Warten).
- **Nicht enthalten:** Oberfläche (#461), Benachrichtigung (#462). Vorschlag für M-002: `proposals/2026-12-25-direktes-hinzufuegen-nur-aus-dem-oberteam-m002.md`.

## Beitritt über Team-Link (#453)
- `add_member` wird jetzt auch von `team_link.redeem` genutzt (nur Wurzel-Teams, mit Verlauf `team.member_add` und Ereignis `team.member_added`, `via: "link"`). Details in [Einladungslinks](einladungslinks.md).

## Operation `team.restore` (#411)
- **Code:** `teams/restore.rs` (`TeamRestore`, `Mode::Write`, `Scope::Authenticated`, Parameter `team_id`, Ausgabe `{ id, restored_teams, restored_appointments }`). Ablauf: `lock_deleted_team` (`FOR UPDATE`), Elternteil `FOR SHARE` prüfen, `restore_team_tree`, `restore_appointments_of_teams`, je Team `record_change` (Aktion `team.restore`, `bundle_id` = Gruppenkennung der Löschung, `new_state` mit Namen), Ereignis `team.restored` (`id`, `name`, `deletion_group_id`, `team_ids`, `restored_appointments`; ohne Verbraucher, PO 2026-12-23).
- **Mitgliedschaft:** neue Variante `is_member_including_deleted` und `lock_deleted_team` in `membership.rs` (Mitgliedschaften bleiben beim Löschen; eigene Zeile im Team, keine Vererbung seit #481, Gäste nur mit gültigem Link über `counts_for`). `lock_deleted_team` prüft auch die Frist (`deleted_at >= now() - DELETION_RETENTION_DAYS`, Datenbank entscheidet) und die Mitgliedschaft nach der Sperre erneut (`team.remove_member` hält dieselbe Sperre). Nichtmitglied, unbekannt, lebend, abgelaufen, Gast ohne Link: `not_found` ohne Parameter. Ein Mitglied nur eines gelöschten Unter-Teams darf das Oberteam nicht wiederherstellen.
- **Teilbaum-Regel:** erst das Team (`id` und Gruppenkennung), dann ebenenweise Kinder derselben Gruppe (`parent_team_id = ANY(vorherige Ebene)`); ein früher einzeln gelöschtes Unter-Team samt Ast und früher einzeln gelöschte Termine bleiben gelöscht, Terminstatus unverändert.
- **Elternteil gelöscht** (auch durch andere Gruppe): `validation_error` `field=team`, `reason=parent_deleted`, nichts geschrieben. Die geteilte Sperre auf dem Elternteil serialisiert gegen `team.delete` des Elternteils (`lock_member_team`, `FOR UPDATE`); Gegenprobe: ohne `FOR SHARE` schlägt `restoring_against_deleting_the_parent_never_leaves_a_live_team_below_a_deleted_one` fehl (wartet nicht). Doppeltes Wiederherstellen: der zweite wartet an `FOR UPDATE`, sieht danach ein lebendes Team und endet mit `not_found`.
- **Sperrreihenfolge (Review #411):** Elternteil `FOR SHARE` **vor** der eigenen Zeile `FOR UPDATE` (Kennung des Elternteils ungesperrt gelesen, Mitgliedschaft vorher). Umgekehrt verklemmten sich Wiederherstellen des Kindes und des Elternteils (40P01); Test `restoring_a_sub_team_holds_no_lock_on_it_while_waiting_for_the_parent`.
- **Tests:** `tests/team_restore.rs`.
