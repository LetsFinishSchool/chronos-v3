#!/usr/bin/env bash
# Prüft die Zuordnung in changed-areas.sh. Aufruf: tools/ci/changed-areas.test.sh
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
failed=0

# expect "<Beschreibung>" "<erwartet: rust frontend chart image deploy als true/false, getrennt durch Leerzeichen>" <Dateien…>
expect() {
  local name=$1 want=$2
  shift 2
  local got
  got=$(printf '%s\n' "$@" | "$here/changed-areas.sh" --stdin | cut -d= -f2 | tr '\n' ' ')
  got=${got% }
  if [[ $got != "$want" ]]; then
    echo "FEHLER: $name"
    echo "  erwartet (rust frontend chart image deploy): $want"
    echo "  erhalten:                                    $got"
    failed=1
  fi
}

T=true F=false
expect "nur Dokumentation und Wiki"      "$F $F $F $F $F" docs/req42/x.md wiki/index.md wiki/log/a.md
expect "Markdown überall"                "$F $F $F $F $F" frontend/README.md crates/core/README.md designs/README.md
expect "Entwurf ohne Tokens"             "$F $F $F $F $F" designs/entwurf/a.html designs/wireframes/s1.py
expect "Agentenkonfiguration"            "$F $F $F $F $F" .claude/settings.json AGENTS.md opencode.json spikes/e-002/x.rs
expect "Wiki-Werkzeug"                   "$F $F $F $F $F" tools/wiki/build-index.py
expect "keine Änderung"                  "$F $F $F $F $F"
expect "Tokenquelle"                     "$F $T $F $F $F" designs/tokens/tokens.json
expect "Rust-Quelltext"                  "$T $T $F $T $T" crates/core/src/lib.rs
expect "Cargo.lock"                      "$T $T $F $T $T" Cargo.lock
expect "sqlx-Daten"                      "$T $T $F $T $T" .sqlx/query-1.json
expect "Migrationsrolle für Tests"       "$T $T $F $T $T" tools/db/init-roles.sql
expect "Übersetzungskataloge"            "$T $T $F $T $T" i18n/de/notifications.ftl
expect "Frontend-Quelltext"              "$F $T $F $T $T" frontend/app/src/lib/a.svelte
expect "Playwright-Test"                 "$F $T $F $T $T" frontend/e2e/a.spec.ts
expect "Helm-Chart"                      "$F $F $T $F $T" deploy/helm/chronos/values.yaml
expect "Dockerfile"                      "$F $F $F $T $T" Dockerfile
expect "Lieferkette allein"              "$F $F $F $F $F" deny.toml tools/check-deny-expiry.sh
expect "Workflow"                        "$T $T $T $T $T" .github/workflows/ci.yml
expect "Skripte der CI"                  "$T $T $T $T $T" tools/ci/changed-areas.sh
expect "unbekannte Datei"                "$T $T $T $T $T" neu/etwas.txt
expect "Mischung Doku und Chart"         "$F $F $T $F $T" docs/a.md deploy/helm/chronos/Chart.yaml
expect "Doku neben Code ändert nichts"   "$T $T $F $T $T" docs/a.md crates/web/src/lib.rs

# Fehlende Basis: alles prüfen.
got=$("$here/changed-areas.sh" 0000000000000000000000000000000000000000 2>/dev/null | cut -d= -f2 | tr '\n' ' ')
if [[ $got != "true true true true true " ]]; then
  echo "FEHLER: Basis aus Nullen muss alle Bereiche einschalten, erhalten: $got"
  failed=1
fi

exit "$failed"
