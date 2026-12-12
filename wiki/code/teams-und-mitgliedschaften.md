---
title: Teams und Mitgliedschaften (Datenmodell)
type: code
sources:
  - issue:#92
  - issue:#93
  - issue:#95
  - docs/req42/05-modelle/M-001-fachdatenmodell.md
  - docs/arc42/08-konzepte/K-001-fachmodell-und-persistenz.md
  - crates/chronos/migrations/20261204000000_team_membership.sql
  - crates/domain/src/teams/mod.rs
  - crates/chronos/tests/teams_schema.rs
  - crates/chronos/tests/teams.rs
  - crates/domain/src/teams/create.rs
  - crates/chronos/tests/team_create.rs
  - issue:#94
  - crates/domain/src/teams/rename.rs
  - crates/chronos/tests/team_rename.rs
  - crates/domain/src/teams/list.rs
  - crates/chronos/tests/team_list.rs
  - issue:#186
  - crates/chronos/migrations/20261212020000_team_hierarchy.sql
  - crates/domain/src/teams/tree.rs
  - crates/chronos/tests/team_tree.rs
confidence: hoch
last-verified: 2026-12-12
---

# Teams und Mitgliedschaften (Datenmodell, `team.create`, `team.list`)

- **Tabellen** (Migration `20261204000000_team_membership.sql`): `team (id, name, parent_team_id, created_at)` und `membership (person_id, team_id)`, Primärschlüssel je Paar, Fremdschlüssel auf `person` und `team`, Index `membership_team` für Mitglieder eines Teams. `parent_team_id` ist seit #186 nutzbar (siehe Abschnitt „Team-Baum“); Operationen für Unter-Teams folgen mit #187 ff.
- **Namensregel als Datenbankbedingung:** `team_name_length`, `char_length(name) BETWEEN 1 AND 32` (Unicode-Zeichen, nicht Bytes; Entscheidung Product Owner). Die Rust-Konstante `TEAM_NAME_MAX_CHARS` spiegelt die Grenze; die Datenbank bleibt maßgeblich. Ein reiner Leerraum-Name erfüllt die Bedingung (nur „nicht leer“ verlangt).
- **Code:** Modul `chronos_domain::teams` (`TeamId`, `Team`, `create_team`, `find_team`, `add_member`, `members_of`) mit `sqlx::query!` auf `&mut PgConnection` (später aus `Context::db()`); `domain` bekam die Abhängigkeit `uuid`. Kein `created_at` im Rust-Typ (sqlx-Feature für Zeit fehlt, bewusst nicht ergänzt).
- **Tests:** `crates/chronos/tests/teams_schema.rs` (Schema: Einfügen, Duplikat `23505`, Namensregeln `23514`, Zeichen statt Bytes) und `teams.rs` (Abfragen). `add_member` ist idempotent (`ON CONFLICT DO NOTHING`, Rückgabe `false` bei Duplikat).
- **Nicht enthalten:** Löschzustand (#33), Keycloak (#29).

## Operation `team.create` (#93)
- **Code:** `crates/domain/src/teams/create.rs` (`TeamCreate`, Scope `Authenticated`, also keine Gäste, abgelehnt als `not_found`). Die Operation fügt Team und Mitgliedschaft des Aufrufers ein, meldet `record_change` und das Ereignis `team.created` (Payload `id`, `name`); Verlauf und Outbox schreibt der Rahmen.
- **Validierung:** `validate_name` trimmt, zählt `chars().count()`. Fehler sind `ErrorCode::Validation` (Code `validation_error`, so benannt in E-005) mit Parametern `field=name`, `reason=empty|too_long`, bei zu lang zusätzlich `max=32`. Der Code ist neu im Rahmen; Operationen eigene Codes zu geben, hätte den geschlossenen `ErrorCode`-Enum aus `core` aufgebrochen. Frontend übersetzt über `reason`.
- **Tests:** `crates/chronos/tests/team_create.rs` (Rollback: Person vor dem Aufruf aus `person` löschen, dann scheitert die Mitgliedschaft am Fremdschlüssel `23503` nach dem Team-Insert; Snapshot `tests/snapshots/`).
- **Stolpersteine:** Ein Testbinary sieht Operationen nur, wenn es `chronos-domain` bindet (`use chronos_domain as _;`), sonst `unknown_operation`. `chronos schema` listet jetzt `team.create`; CI verlangt deshalb neu erzeugte `frontend/packages/api/schema.json` und `src/generated/` (`npm ci` im Ordner `frontend`, dann `npm -w @chronos/api run generate`). HTTP: siehe [HTTP-Endpunkt](http-endpunkt-operationen.md) (#96).

## Operation `team.rename` (#94)
- **Code:** `crates/domain/src/teams/rename.rs` (`TeamRename`, Parameter `team_id`, `name`; Scope `Authenticated`). Die Mitgliedschaft wird **in `run`** geprüft, nicht über den Scope: `Scope` kennt nur die Parameter, keine Datenbank. Nichtmitglied, Gast (Scope) und unbekannte Kennung ergeben alle `not_found`, Test `unknown_team_looks_exactly_like_a_team_of_others`. Die Mitgliedschaft wird vor der Namensprüfung verlangt, ein Nichtmitglied sieht auch bei ungültigem Namen nur `not_found`.
- **Vererbung (#10):** Geprüft wird nur direkte Mitgliedschaft; M-002 vererbt sie nach oben. Mit Unter-Teams (#10) muss `lock_member_team` die Vererbung berücksichtigen.
- **Sperre:** Die Abfrage Team plus Mitgliedschaft nutzt `FOR UPDATE OF team`, damit zwei gleichzeitige Umbenennungen einen richtigen Vorher-Zustand schreiben. Gegenprobe (vor #173 mit `previous_state`, jetzt mit `previous_name` im Ereignis): ohne `FOR UPDATE` schlägt `concurrent_renames_report_a_consistent_chain_of_previous_names` fehl.
- **Verlauf:** Aktion `team.rename` mit Akteur und Zeitpunkt, ohne alten oder neuen Namen: `history` speichert seit #173 keinen Vorher-Zustand (K-004, siehe [Operationsrahmen](operationsrahmen.md)). `Change` trägt `previous_state` und `new_state` nur für die Vorschau des Probelaufs. Der alte Name steht im Ereignis (`previous_name`).
- **Ereignis:** `team.renamed` mit `id`, `name`, `previous_name` (Outbox, nicht Verlauf). Gleicher Name (nach Trimmen, Groß-/Kleinschreibung zählt) liefert das unveränderte Ergebnis ohne Verlauf und Ereignis.
- **Snapshots:** `team_create` und `team_rename` pinnen nur noch die eigene Operation aus `Frame::describe()` (vorher die ganze Liste), sonst ändert jede neue Operation alle älteren Snapshots. `tests/cli.rs` erwartet die Namen der registrierten Operationen und muss pro neuer Operation angepasst werden.

## Operation `team.list` (#95)
- **Code:** `crates/domain/src/teams/list.rs` (`TeamList`, `Mode::Read`, Parameter leer `{}`), Ergebnis `{ "teams": [{ "id", "name" }] }` nach Name sortiert. Die Mitgliedschaftsabfrage steckt in `teams::teams_of` (Name, dann Kennung); dort wird die Vererbung nach oben (#11) ergänzt, nicht in der Operation.
- **Geltungsbereich `Public`:** `Authenticated` lehnt Gäste ab, die Anforderung verlangt aber Teams für Gäste (nach M-002 Mitglied des konkreten Teams). Der Rahmen kennt keinen Bereich „nur der Aufrufer“; die Abfrage nimmt die Kennung aus dem Principal, ein Parameter für eine fremde Person existiert nicht (Test: ein unbekanntes Feld `person` ändert nichts).
- **Tests:** `crates/chronos/tests/team_list.rs` (leere Liste, nur eigene Teams und Sortierung, Gast mit und ohne Einladung, Lesen schreibt weder `history` noch `outbox`); `teams.rs` prüft `teams_of`. Der Schema-Snapshot pinnt nur `team.list` (`snapshots/team_list__operation_schema_snapshot.snap`). Ein Gast bekommt seine Mitgliedschaft heute nur in Tests (Einladung: Gast-Feature, E-008).

## Team-Baum (#186)
- **Migration** `20261212020000_team_hierarchy.sql`: Index `team_parent`, `CHECK (parent_team_id <> id)` als `team_not_own_parent`, Trigger `team_acyclic` (`BEFORE UPDATE OF parent_team_id`, SQLSTATE `23514`, Constraint-Name `team_acyclic`). Der Trigger steigt vom Elternteil des neuen Elternteils auf und lehnt ab, wenn er das Team selbst trifft; der Selbstverweis bleibt so bei `team_not_own_parent`. Er nimmt eine Advisory-Sperre (`pg_advisory_xact_lock`), damit zwei gleichzeitige Umhängungen zusammen keinen Zyklus schließen. Beim Anlegen entsteht kein Zyklus (neue Teams haben keine Kinder); Umhängen gibt es in F-001 nicht.
- **Zeitstempel:** Das Issue nannte `20261212000000`, aber `20261212010000_person_kind_rule` war schon vergeben; „hinter allen vorhandenen“ verlangt den späteren Stempel.
- **Abfragen** `chronos_domain::teams::{ancestors_of, descendants_of}` (`tree.rs`, `WITH RECURSIVE`): Oberteams nächstes zuerst; Teilbaum in Tiefensuche mit Geschwistern nach Name, dann Kennung (Reihenfolge über einen Pfad aus Geschwister-Rängen, `ORDER BY path`). Beide ohne das Team selbst. **Gelöschte Teams filtert noch niemand:** `deleted_at` kommt mit #33; dieses Ticket muss den Filter `deleted_at IS NULL` in `descendants_of` ergänzen (und ggf. in `ancestors_of`, falls ein gelöschtes Oberteam nicht erscheinen soll, mit #33 klären).
- **Tests:** `crates/chronos/tests/team_tree.rs` (Zyklen, Umhängen, Kette mit zehn Ebenen, breiter Baum mit Namensgleichheit). Die Tests prüfen den Constraint-Namen über `as_database_error().constraint()`.

## Stolperstein beim lokalen Lauf
Neue `query!` brauchen eine migrierte Datenbank beim Kompilieren. Auf frischer DB scheitert der erste Build an `_sqlx_migrations`; erst `SQLX_OFFLINE=true cargo run -q -p chronos -- migrate`, dann normal bauen. Der Port von `docker compose` war im Agenten-Setup wieder nicht erreichbar, der Socket-Workaround aus [Datenbankanbindung](datenbank-und-migrationen.md) funktioniert (Container mit `-v /tmp/c92pg:/var/run/postgresql`, `init-roles.sql` als Init-Skript, `?host=/tmp/c92pg` in den URLs).
