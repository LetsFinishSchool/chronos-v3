---
title: Bereinigung gelöschter Teams (Purge)
type: code
description: "Operation `team.purge_expired` und Worker-Schleife `run_purge` zur endgültigen Bereinigung gelöschter Teams und Termine."
sources:
  - issue:#411
  - issue:#193
  - issue:#198
  - issue:#199
  - issue:#138
  - issue:#201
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
last-verified: 2026-12-25
---

# Bereinigung gelöschter Teams (Purge)

Teams, die vor mehr als 30 Tagen gelöscht wurden (`deleted_at`), entfernt der Worker endgültig. Die Frist steht in K-008, der Löschzustand in [Teams und Mitgliedschaften](teams-und-mitgliedschaften.md).

## Operation `team.purge_expired` (`crates/domain/src/teams/purge.rs`)
- `Mode::Write`, `Scope::Rule` (nur der Akteur Regel; über HTTP nie erreichbar, Test gegen `/api/v1/operations/…` liefert 404). Ergebnis `{ purged_teams, purged_appointments }` (die Zahl der Termine zählt auch die der entfernten Teams).
- Die Datenbank entscheidet die Zeit: `deleted_at < now() - make_interval(days => DELETION_RETENTION_DAYS)`. Tests setzen `deleted_at` per SQL zurück.
- **Eine Funktion je Objektart**, von `run` der Reihe nach aufgerufen: `purge_appointments` (seit #198: Termine abgelaufener Teams **und** einzeln gelöschte Termine mit `deleted_at` älter als 30 Tage; sperrt sie `FOR UPDATE ORDER BY id`, löscht seit #199 zuerst `response` (`appointment_id = ANY`), dann den Verlauf `object_kind IN ('appointment', 'response')` (der Verlauf der Antworten hängt an der **Termin**-Kennung, siehe `responses/set.rs`), dann die Termine; läuft auch ohne abgelaufenes Team), `purge_memberships`, `purge_teams` (Verlauf `object_kind = 'team'`, dann alle Teams in einem `DELETE`; PostgreSQL prüft `parent_team_id` am Anweisungsende). #200 bis #202 hängen weitere Funktionen an.
- **Keine Änderung, kein Ereignis:** ein Verlaufseintrag hielte die entfernten Kennungen wieder fest.
- **Mehrere Worker:** `SELECT … ORDER BY id FOR UPDATE` sperrt die abgelaufenen Teams in fester Reihenfolge (kein Deadlock); der zweite Worker wartet und findet danach nichts mehr (Ergebnis 0).

## Worker (`crates/worker/src/purge.rs`)
- `run_purge(frame, config, shutdown)` im Muster des Heartbeats: ruft `frame.execute(rule_principal, "team.purge_expired", …)` beim Start und dann alle `interval`; Stopp unterbricht das Warten. Fehler werden mit `error_code` und `correlation_id` geloggt (keine Inhalte) und beim nächsten Takt wiederholt. Erfolg mit Treffern: Info-Log `purged_teams` und `purged_appointments` (Meldung „expired objects removed“).
- `chronos worker` startet die Schleife in `main.rs` per `tokio::join!` neben Outbox und Heartbeat, auch ohne Identitätskonfiguration. Das `Frame` ist mit `Environment::Production` gebaut: der Worker braucht den Test-Principal nie, die Regel geht in jeder Umgebung.
- Der Worker kennt weiter kein `sqlx`; neue Abhängigkeiten `uuid` und `serde_json`.

## Konfiguration
`CHRONOS_PURGE_INTERVAL_SECS` (Standard 3600, ganze Zahl größer 0; sonst Exit 1 mit Meldung, die nur den Variablennamen nennt), gelesen in `crates/chronos/src/purge_config.rs` vor der Schemaprüfung.

## Tests
`tests/team_purge.rs` (29/31 Tage, Unter-Teams, Termine auch abgesagt, einzeln gelöschte Termine 29/31 Tage, abgelaufenes Team ohne Resttermin, Rückmeldungen (#199), Idempotenz, zwei Läufe gleichzeitig, `Scope::Rule`, Snapshot), `tests/worker/purge.rs` (Takt, Stopp, Fehler wiederholt, Log ohne Inhalte), `tests/cli.rs` (Prozess: Purge, SIGTERM Exit 0; ungültiges Intervall Exit 1).

## Rückmeldungen (#199)
- Entscheidung PO 2026-12-23: **keine eigenen Löschspalten** an `response`. Eine Rückmeldung gilt als gelöscht, solange ihr Termin oder dessen Team gelöscht ist; Frist und Wiederherstellen laufen allein über Termin und Team. Kein `ON DELETE CASCADE`, keine Migration: Der Fremdschlüssel bleibt streng, die Bereinigung löscht Kinder vor Eltern.
- **Regressionsfall:** Ohne das Löschen scheiterte `DELETE FROM appointment` mit `23503`, die Transaktion rollte zurück und der Worker wiederholte den Fehler bei jedem Takt; auch Teams ohne Rückmeldungen blieben dann liegen.
- Tests in `team_purge.rs` (abgelaufenes Team, einzeln gelöschter Termin 29/31 Tage, lebender Termin unberührt, Idempotenz); Lesepfade in `response_set.rs` (`responses_of_deleted_appointments_and_teams_are_unreachable`).

## Stolpersteine
- Lokale Test-Datenbank unter Last: Postgres mit `--tmpfs /var/lib/postgresql`, `-c fsync=off -c synchronous_commit=off -c full_page_writes=off` und `--shm-size 256m` startet auch bei hoher Rechnerlast; danach `init-roles.sql` und Migrationen (`cargo sqlx migrate run --source crates/chronos/migrations`). Fremde Datenbank-Container nicht mitbenutzen.
- Erstes Übersetzen gegen eine leere Datenbank scheitert (`_sqlx_migrations` fehlt): Migrationen mit `cargo sqlx migrate run --source crates/chronos/migrations` einspielen, dann `cargo sqlx prepare --workspace -- --all-targets`. Scheitert `prepare`, löscht es vorher `.sqlx`; mit `git checkout -- .sqlx` zurückholen.
- `cargo run -- schema` ändert `schema.json`; danach `npm --prefix frontend -w @chronos/api run generate`. Neue Operationen stehen auch in `cli.rs` (`schema_lists_the_registered_operations`).
- **Nachrichten (#138, #201):** `purge_appointments` löscht Meldungen, Verlauf (`object_kind = 'message'`) und `message` vor dem Termin (Fremdschlüssel), siehe [Nachrichten](nachrichten.md). #201 ergänzte die Tests für Frist, Meldungen mehrerer Personen und den Regressionsfall `23503`.

## Wiederherstellen (#411)
`team.restore` nutzt dieselbe Konstante `DELETION_RETENTION_DAYS` und dieselbe Zeitquelle (Datenbank). Bis 30 Tage nach `deleted_at` geht es, danach ergibt es `not_found` (Test `the_retention_period_is_thirty_days`); die Bereinigung entfernt die Teams erst danach, beide sperren die Teamzeile `FOR UPDATE`. Siehe [Teams](teams-und-mitgliedschaften.md). Wiederherstellen fasst Nachrichten und Meldungen nicht an: Sie hängen an `appointment_id` und kommen mit dem Termin zurück, weil sie keine eigenen Löschspalten haben (#201).
