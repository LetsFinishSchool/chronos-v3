---
title: CI und Lieferkettenprüfung
type: code
description: "CI-Workflow mit Jobs nur bei Änderung im geprüften Bereich, `deny.toml`, Ablaufskript, Dependabot und Merge-Queue."
sources:
  - issue:#107
  - issue:#493
  - docs/arc42/09-entscheidungen/ADR-013-build-ci-lieferkette.md
  - .github/workflows/ci.yml
  - deny.toml
  - tools/check-deny-expiry.sh
confidence: hoch
last-verified: 2026-12-26
---

# CI und Lieferkettenprüfung

- `.github/workflows/ci.yml`: Jobs Format, Clippy, Tests, Lieferkette (weitere: sqlx-offline, chart, image, deploy, `frontend` siehe `code/frontend.md`) bei Pull Request und Push auf `main`. Actions auf Commit-Hash festgelegt (Version im Kommentar), Werkzeuge über `taiki-e/install-action` mit fester Version (`cargo-nextest@0.9.152`, `cargo-deny@0.22.1`). Beim Aktualisieren Hash per `gh api repos/<r>/commits/<tag>` holen.
- `deny.toml`: Ausnahmen mit `reason` und `bis JJJJ-MM-TT` (90 Tage). `tools/check-deny-expiry.sh` liest diese Daten (`DENY_TODAY=` für Tests): abgelaufen = Exit 1, ab 14 Tage vorher Warnung.
- **Stolpersteine:** Workspace-Pfadabhängigkeiten zählen als Wildcards (`allow-wildcard-paths = true`); Workspace-Crates ohne Lizenz brauchen `[licenses.private] ignore = true`; ein `wrappers`-Eintrag für ein noch nicht vorhandenes Crate ist nur eine Warnung.
- Gegenprobe: `native-tls` als Abhängigkeit zieht `openssl-sys` mit und lässt `cargo deny check bans` fehlschlagen.
- Ablaufskript: prüft jede einzeilige Ausnahme (`reason =` oder `RUSTSEC-`) und lässt eine ohne `bis JJJJ-MM-TT` fehlschlagen; die 90-Tage-Obergrenze ist nicht prüfbar (kein Eintragsdatum), das bleibt Review-Sache. Ausnahmen müssen einzeilig stehen. Ausgabe als `::error::`/`::warning::`.
- CI läuft zusätzlich täglich per `schedule` (nur Lieferkette), damit neue Advisories und die 14-Tage-Warnung ohne PR auffallen. Doctests laufen separat (`cargo test --doc`), weil nextest sie nicht ausführt.
- **Werkzeugversionen** (`cargo-nextest`, `cargo-deny` im `tool:`-Input) aktualisiert Dependabot nicht; von Hand anheben (`gh api repos/<r>/releases/latest`).
- Seit #100: Job `test` hat einen PostgreSQL-Service (`tools/db/init-roles.sql` per `psql`), `SQLX_OFFLINE=true` auf Workflow-Ebene, Job `sqlx-offline` prüft `.sqlx` gegen frisch migrierte Datenbank. `sqlx-cli` (`cargo install … --version 0.9.1`) wie `cargo-nextest`/`cargo-deny` von Hand aktuell halten. Details: `datenbank-und-migrationen.md`.
- Dependabot: `cargo` und `github-actions`, wöchentlich, je eine Gruppe.
- Seit #101: Job `test` installiert zusätzlich `cargo-insta@1.49.0` (von Hand aktuell halten) und führt `cargo insta test --check --workspace --test-runner nextest --unreferenced=reject` **anstelle** von `cargo nextest run` aus (die Suite läuft nur einmal, auf Wunsch des Product Owners abweichend vom Ticket); offene und verwaiste Snapshots lassen den Job fehlschlagen. `cargo insta` kennt kein `--locked`. Details: `operationsrahmen.md`.
- **Wiki-Index prüfen (#540):** Job `changes` führt `python3 -I tools/wiki/build-index.py --check` aus (Pflichtfelder `title`, `type`, `description` jeder Wiki-Seite). `tools/wiki/*` schaltet keinen Bereich ein. Hintergrund: [Der Wiki-Index wird erzeugt](../lessons/index-wird-erzeugt.md).
- **Bereichsabhängige Jobs (2026-12-17):** Job `changes` ruft `tools/ci/changed-areas.sh <Basis>` auf (Basis: `base.sha` des PR bzw. `github.event.before`, holt sie per `git fetch --depth=1`) und liefert `rust`, `frontend`, `chart`, `image`, `deploy`. Jobs tragen `needs: changes` und `if: needs.changes.outputs.<bereich> == 'true'`. Ein reiner `docs/`-, `wiki/`-, Markdown- oder Entwurfs-Commit startet daher weder Rust-Jobs noch die E2E-Tests; `supply-chain` läuft immer.
  - **Zuordnung:** `crates/`, `Cargo.*`, `.sqlx/`, `tools/db/` → `rust`; `rust`, `frontend/`, `designs/tokens/` → `frontend` (die E2E-Tests starten das Binary und die gebaute Seite, feiner trennt nur eine Testwirkungsanalyse); `i18n/` → `rust` und `image`; Image = Rust, `frontend/`, Dockerfile; `deploy/helm/` → `chart`. Änderung an `.github/workflows/` oder `tools/ci/` und **jede unbekannte Datei** schalten alles ein (sicherer Rückfall), ebenso eine fehlende oder nicht abrufbare Basis (neuer Branch, Force-Push). Neue Verzeichnisse müssen in `classify()` eingetragen werden, sonst läuft immer alles. Test: `tools/ci/changed-areas.test.sh` (läuft im Job `changes` mit).
  - **Stolpersteine:** `git diff --no-renames`, sonst fällt ein verschobener Pfad am alten Ort durch. Das Skript schreibt direkt nach `$GITHUB_OUTPUT` (keine Pipe), damit ein Absturz den Schritt scheitern lässt statt alle Jobs zu überspringen. Übersprungene Jobs gelten bei GitHub als bestanden, auch als Pflicht-Check der Merge-Queue. `deploy` läuft mit `!cancelled() && !contains(needs.*.result, 'failure')`, weil sonst ein übersprungener Job das Deployment mit überspringt; ein Chart-Wechsel allein rollt aus, und `image` baut dann auf `main` trotzdem den Tag des Commits (aus dem Cache), weil `helm upgrade` ihn braucht. Auf `main` läuft bei reinen Doku-Commits kein `deploy`: für „läuft das Gemergte auf staging?“ zählt der letzte Lauf, in dem `deploy` lief (Skills `verify-story`, `trial-feature` angepasst).
  - **Grenze:** Ein Folge-Commit mit nur Doku auf einem PR wertet weiter die Gesamtänderung des PR gegen den Zielzweig aus; trägt der PR Code, laufen alle Jobs erneut. Ein roter Rust-Lauf auf `main` wird von einem nachfolgenden Doku-Push nicht wiederholt.
- **Merge-Queue (#493, 2026-12-24):** Das Ruleset hat eine Merge-Queue mit den Pflicht-Checks Helm-Chart, Lieferkette, Clippy, Format, Frontend, Tests, sqlx offline, Image. Der Queue-Branch `gh-readonly-queue/main/...` bekommt nur dann Läufe, wenn `ci.yml` `merge_group` (`checks_requested`) als Trigger hat; sonst bleibt der Eintrag auf `AWAITING_CHECKS` und fällt nach 60 Minuten heraus. Basis für `changes` je Ereignis per `case`: `pull_request.base.sha`, `merge_group.base_sha`, sonst `event.before`. Im Ereignis `merge_group` laufen `changes`, die bereichsabhängigen Jobs und `supply-chain` wie im PR; `image` baut nur (`push` und Login nur bei `push`), `deploy` wird übersprungen (nur `push`), `cancel-in-progress` gilt nur für `pull_request`. Übersprungene Pflicht-Jobs gelten als bestanden. Der PR zu #493 selbst kann nicht über die Queue laufen (Bypass durch den PO). Nachweis eines Queue-Laufs: nach dem Merge offen.
