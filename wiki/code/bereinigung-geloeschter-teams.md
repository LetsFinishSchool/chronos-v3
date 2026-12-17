---
title: Bereinigung gelöschter Teams (Purge)
type: code
sources:
  - issue:#193
  - issue:#198
  - docs/arc42/08-konzepte/K-008-sicherheit-und-datenschutz.md
  - docs/arc42/08-konzepte/K-004-aenderungsverlauf-und-rueckgaengig.md
  - docs/arc42/05-bausteine/02-crate-zuschnitt.md
  - crates/domain/src/teams/purge.rs
  - crates/worker/src/purge.rs
  - crates/chronos/src/purge_config.rs
  - crates/chronos/tests/team_purge.rs
  - crates/chronos/tests/worker/purge.rs
  - crates/chronos/tests/cli.rs
confidence: hoch
last-verified: 2026-12-17
---

# Bereinigung gelöschter Teams (Purge)

Teams, die vor mehr als 30 Tagen gelöscht wurden (`deleted_at`), entfernt der Worker endgültig. Die Frist steht in K-008, der Löschzustand in [Teams und Mitgliedschaften](teams-und-mitgliedschaften.md).

## Operation `team.purge_expired` (`crates/domain/src/teams/purge.rs`)
- `Mode::Write`, `Scope::Rule` (nur der Akteur Regel; über HTTP nie erreichbar, Test gegen `/api/v1/operations/…` liefert 404). Ergebnis `{ purged_teams, purged_appointments }` (die Zahl der Termine zählt auch die der entfernten Teams).
- Die Datenbank entscheidet die Zeit: `deleted_at < now() - make_interval(days => DELETION_RETENTION_DAYS)`. Tests setzen `deleted_at` per SQL zurück.
- **Eine Funktion je Objektart**, von `run` der Reihe nach aufgerufen: `purge_appointments` (seit #198: Termine abgelaufener Teams **und** einzeln gelöschte Termine mit `deleted_at` älter als 30 Tage; sperrt sie `FOR UPDATE ORDER BY id`, löscht Verlauf `object_kind = 'appointment'`, dann die Termine; läuft auch ohne abgelaufenes Team), `purge_memberships`, `purge_teams` (Verlauf `object_kind = 'team'`, dann alle Teams in einem `DELETE`; PostgreSQL prüft `parent_team_id` am Anweisungsende). #199 bis #202 hängen weitere Funktionen an.
- **Keine Änderung, kein Ereignis:** ein Verlaufseintrag hielte die entfernten Kennungen wieder fest.
- **Mehrere Worker:** `SELECT … ORDER BY id FOR UPDATE` sperrt die abgelaufenen Teams in fester Reihenfolge (kein Deadlock); der zweite Worker wartet und findet danach nichts mehr (Ergebnis 0).

## Worker (`crates/worker/src/purge.rs`)
- `run_purge(frame, config, shutdown)` im Muster des Heartbeats: ruft `frame.execute(rule_principal, "team.purge_expired", …)` beim Start und dann alle `interval`; Stopp unterbricht das Warten. Fehler werden mit `error_code` und `correlation_id` geloggt (keine Inhalte) und beim nächsten Takt wiederholt. Erfolg mit Treffern: Info-Log `purged_teams` und `purged_appointments` (Meldung „expired objects removed“).
- `chronos worker` startet die Schleife in `main.rs` per `tokio::join!` neben Outbox und Heartbeat, auch ohne Identitätskonfiguration. Das `Frame` ist mit `Environment::Production` gebaut: der Worker braucht den Test-Principal nie, die Regel geht in jeder Umgebung.
- Der Worker kennt weiter kein `sqlx`; neue Abhängigkeiten `uuid` und `serde_json`.

## Konfiguration
`CHRONOS_PURGE_INTERVAL_SECS` (Standard 3600, ganze Zahl größer 0; sonst Exit 1 mit Meldung, die nur den Variablennamen nennt), gelesen in `crates/chronos/src/purge_config.rs` vor der Schemaprüfung.

## Tests
`tests/team_purge.rs` (29/31 Tage, Unter-Teams, Termine auch abgesagt, einzeln gelöschte Termine 29/31 Tage, abgelaufenes Team ohne Resttermin, Idempotenz, zwei Läufe gleichzeitig, `Scope::Rule`, Snapshot), `tests/worker/purge.rs` (Takt, Stopp, Fehler wiederholt, Log ohne Inhalte), `tests/cli.rs` (Prozess: Purge, SIGTERM Exit 0; ungültiges Intervall Exit 1).

## Stolpersteine
- Erstes Übersetzen gegen eine leere Datenbank scheitert (`_sqlx_migrations` fehlt): Migrationen mit `cargo sqlx migrate run --source crates/chronos/migrations` einspielen, dann `cargo sqlx prepare --workspace -- --all-targets`. Scheitert `prepare`, löscht es vorher `.sqlx`; mit `git checkout -- .sqlx` zurückholen.
- `cargo run -- schema` ändert `schema.json`; danach `npm --prefix frontend -w @chronos/api run generate`. Neue Operationen stehen auch in `cli.rs` (`schema_lists_the_registered_operations`).
