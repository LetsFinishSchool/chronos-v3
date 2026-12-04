---
title: Teams und Mitgliedschaften (Datenmodell)
type: code
sources:
  - issue:#92
  - issue:#93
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
confidence: hoch
last-verified: 2026-12-04
---

# Teams und Mitgliedschaften (Datenmodell und `team.create`)

- **Tabellen** (Migration `20261204000000_team_membership.sql`): `team (id, name, parent_team_id, created_at)` und `membership (person_id, team_id)`, Primärschlüssel je Paar, Fremdschlüssel auf `person` und `team`, Index `membership_team` für Mitglieder eines Teams. `parent_team_id` ist angelegt, aber ungenutzt (Unter-Teams: #10).
- **Namensregel als Datenbankbedingung:** `team_name_length`, `char_length(name) BETWEEN 1 AND 32` (Unicode-Zeichen, nicht Bytes; Entscheidung Product Owner). Die Rust-Konstante `TEAM_NAME_MAX_CHARS` spiegelt die Grenze; die Datenbank bleibt maßgeblich. Ein reiner Leerraum-Name erfüllt die Bedingung (nur „nicht leer“ verlangt).
- **Code:** Modul `chronos_domain::teams` (`TeamId`, `Team`, `create_team`, `find_team`, `add_member`, `members_of`) mit `sqlx::query!` auf `&mut PgConnection` (später aus `Context::db()`); `domain` bekam die Abhängigkeit `uuid`. Kein `created_at` im Rust-Typ (sqlx-Feature für Zeit fehlt, bewusst nicht ergänzt).
- **Tests:** `crates/chronos/tests/teams_schema.rs` (Schema: Einfügen, Duplikat `23505`, Namensregeln `23514`, Zeichen statt Bytes) und `teams.rs` (Abfragen). `add_member` ist idempotent (`ON CONFLICT DO NOTHING`, Rückgabe `false` bei Duplikat).
- **Nicht enthalten:** Löschzustand (#33), Baumabfragen (#10), Keycloak (#29).

## Operation `team.create` (#93)
- **Code:** `crates/domain/src/teams/create.rs` (`TeamCreate`, Scope `Authenticated`, also keine Gäste, abgelehnt als `not_found`). Die Operation fügt Team und Mitgliedschaft des Aufrufers ein, meldet `record_change` und das Ereignis `team.created` (Payload `id`, `name`); Verlauf und Outbox schreibt der Rahmen.
- **Validierung:** `validate_name` trimmt, zählt `chars().count()`. Fehler sind `ErrorCode::Validation` (Code `validation_error`, so benannt in E-005) mit Parametern `field=name`, `reason=empty|too_long`, bei zu lang zusätzlich `max=32`. Der Code ist neu im Rahmen; Operationen eigene Codes zu geben, hätte den geschlossenen `ErrorCode`-Enum aus `core` aufgebrochen. Frontend übersetzt über `reason`.
- **Tests:** `crates/chronos/tests/team_create.rs` (Rollback: Person vor dem Aufruf aus `person` löschen, dann scheitert die Mitgliedschaft am Fremdschlüssel `23503` nach dem Team-Insert; Snapshot `tests/snapshots/`).
- **Stolpersteine:** Ein Testbinary sieht Operationen nur, wenn es `chronos-domain` bindet (`use chronos_domain as _;`), sonst `unknown_operation`. `chronos schema` listet jetzt `team.create`; CI verlangt deshalb neu erzeugte `frontend/packages/api/schema.json` und `src/generated/` (`npm ci` im Ordner `frontend`, dann `npm -w @chronos/api run generate`). Kein HTTP-Endpunkt (eigener Task, #96).

## Operation `team.rename` (#94)
- **Code:** `crates/domain/src/teams/rename.rs` (`TeamRename`, Parameter `team_id`, `name`; Scope `Authenticated`). Die Mitgliedschaft wird **in `run`** geprüft, nicht über den Scope: `Scope` kennt nur die Parameter, keine Datenbank. Nichtmitglied, Gast (Scope) und unbekannte Kennung ergeben alle `not_found`, Test `unknown_team_looks_exactly_like_a_team_of_others`. Die Mitgliedschaft wird vor der Namensprüfung verlangt, ein Nichtmitglied sieht auch bei ungültigem Namen nur `not_found`.
- **Vererbung (#10):** Geprüft wird nur direkte Mitgliedschaft; M-002 vererbt sie nach oben. Mit Unter-Teams (#10) muss `lock_member_team` die Vererbung berücksichtigen.
- **Sperre:** Die Abfrage Team plus Mitgliedschaft nutzt `FOR UPDATE OF team`, damit zwei gleichzeitige Umbenennungen einen richtigen Vorher-Zustand schreiben. Gegenprobe: ohne `FOR UPDATE` schlägt `concurrent_renames_record_a_consistent_chain_of_previous_names` zuverlässig fehl.
- **Verlauf:** Aktion `team.rename`, `previous_state = {"name": alter Name}`. Der Verlauf speichert keinen Nachher-Zustand (`Change::new_state` nur für die Vorschau, siehe [Operationsrahmen](operationsrahmen.md)); der neue Name steht in der Teamzeile und im Ereignis. Das Ticket-Kriterium „Verlaufseintrag mit altem und neuem Namen“ ist so ausgelegt. K-004 sagt dagegen „Vorher-Zustand wird nicht gespeichert“, das Ticket und die Tabelle `history` tun es (Vorschlag: `proposals/2026-12-04-verlauf-vorher-zustand.md`).
- **Ereignis:** `team.renamed` mit `id`, `name`, `previous_name`. Gleicher Name (nach Trimmen, Groß-/Kleinschreibung zählt) liefert das unveränderte Ergebnis ohne Verlauf und Ereignis.
- **Snapshots:** `team_create` und `team_rename` pinnen nur noch die eigene Operation aus `Frame::describe()` (vorher die ganze Liste), sonst ändert jede neue Operation alle älteren Snapshots. `tests/cli.rs` erwartet die Namen der registrierten Operationen und muss pro neuer Operation angepasst werden.

## Stolperstein beim lokalen Lauf
Neue `query!` brauchen eine migrierte Datenbank beim Kompilieren. Auf frischer DB scheitert der erste Build an `_sqlx_migrations`; erst `SQLX_OFFLINE=true cargo run -q -p chronos -- migrate`, dann normal bauen. Der Port von `docker compose` war im Agenten-Setup wieder nicht erreichbar, der Socket-Workaround aus [Datenbankanbindung](datenbank-und-migrationen.md) funktioniert (Container mit `-v /tmp/c92pg:/var/run/postgresql`, `init-roles.sql` als Init-Skript, `?host=/tmp/c92pg` in den URLs).
