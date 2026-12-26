#!/usr/bin/env bash
# Ordnet die geänderten Dateien den Prüfbereichen der CI zu, damit Jobs ohne Änderung in ihrem
# Bereich entfallen (Job `changes` in .github/workflows/ci.yml).
#
# Aufruf:  tools/ci/changed-areas.sh <Basis-Commit>   vergleicht die Basis mit HEAD
#          tools/ci/changed-areas.sh --stdin          liest die Dateiliste (ein Pfad je Zeile) von stdin
# Ausgabe: `bereich=true|false` je Zeile, passend für $GITHUB_OUTPUT.
#
# Sicherer Rückfall: Eine Datei, die hier nicht vorkommt, und jede Unsicherheit (Basis fehlt oder ist
# nicht abrufbar) schalten alle Bereiche ein. Zu viel Prüfung kostet Zeit, zu wenig verdeckt Fehler.
set -euo pipefail

declare -A flag=()

# Rohsignale; die Bereiche werden daraus abgeleitet.
SIGNALS=(rust_src frontend_src tokens i18n dockerfile helm all)
for s in "${SIGNALS[@]}"; do flag[$s]=false; done

classify() {
  local f=$1
  case "$f" in
    # Die Definition der CI selbst: einmal alles prüfen, damit eine Änderung nichts stillschweigend abschaltet.
    .github/workflows/* | tools/ci/*) flag[all]=true ;;

    # Markdown wird von keinem Test gelesen. Bindet ein Test später eine .md-Datei ein (etwa `include_str!`),
    # muss sie hier vor dieser Regel stehen.
    *.md) ;;

    crates/* | Cargo.toml | Cargo.lock | rust-toolchain.toml | rustfmt.toml | .rustfmt.toml | clippy.toml | .cargo/* | .sqlx/* | tools/db/*)
      flag[rust_src]=true ;;
    i18n/*) flag[i18n]=true ;;

    frontend/*) flag[frontend_src]=true ;;
    # Quelle der Design-Tokens: Tokentests und erzeugtes CSS lesen sie. Der übrige Entwurf nicht.
    designs/tokens/*) flag[tokens]=true ;;

    Dockerfile | .dockerignore) flag[dockerfile]=true ;;
    deploy/helm/*) flag[helm]=true ;;

    # Bekannt und von keinem Prüfbereich gebraucht. `supply-chain` läuft immer.
    docs/* | wiki/* | designs/* | spikes/* | .claude/* | .opencode/* | .idea/* | .githooks/* | .worktreekeep) ;;
    .github/CODEOWNERS | .github/dependabot.yml | .github/ISSUE_TEMPLATE/*) ;;
    .gitignore | .mcp.json | opencode.json | .envrc.example | compose.yaml) ;;
    deny.toml | tools/check-deny-expiry.sh | tools/staging-login* | tools/wiki/*) ;;

    *) flag[all]=true ;;
  esac
}

emit() {
  local rust frontend chart image deploy
  if [[ ${flag[all]} == true ]]; then
    rust=true frontend=true chart=true image=true deploy=true
  else
    rust=false frontend=false chart=false image=false deploy=false
    # Die Rust-Jobs prüfen auch die Übersetzungskataloge (`include_str!` in chronos-i18n).
    if [[ ${flag[rust_src]} == true || ${flag[i18n]} == true ]]; then rust=true; fi
    # Die E2E-Tests starten das Rust-Binary und bauen die Seite: beide Seiten lösen sie aus.
    if [[ $rust == true || ${flag[frontend_src]} == true || ${flag[tokens]} == true ]]; then frontend=true; fi
    if [[ ${flag[helm]} == true ]]; then chart=true; fi
    # Das Image enthält Binary, Seite und Kataloge, aber weder Chart noch Tokenquelle (siehe Dockerfile).
    if [[ $rust == true || ${flag[frontend_src]} == true || ${flag[dockerfile]} == true ]]; then image=true; fi
    # Ein Chart-Wechsel rollt ebenfalls aus; der Job `image` baut dafür den Tag des Commits (aus dem Cache).
    if [[ $image == true || $chart == true ]]; then deploy=true; fi
  fi
  printf 'rust=%s\nfrontend=%s\nchart=%s\nimage=%s\ndeploy=%s\n' "$rust" "$frontend" "$chart" "$image" "$deploy"
}

all_areas() {
  flag[all]=true
  emit
}

changed_files() {
  local base=$1
  # Neuer Branch: GitHub meldet als Basis lauter Nullen.
  if [[ -z $base || $base =~ ^0+$ ]]; then
    echo "::warning::Keine Basis für den Vergleich (neuer Branch?); alle Bereiche werden geprüft." >&2
    return 1
  fi
  if ! git cat-file -e "$base^{commit}" 2>/dev/null; then
    git fetch --no-tags --depth=1 --quiet origin "$base" 2>/dev/null || {
      echo "::warning::Basis $base nicht abrufbar (Force-Push?); alle Bereiche werden geprüft." >&2
      return 1
    }
  fi
  # `--no-renames`: Ein verschobener Pfad zählt als Löschung am alten und Anlage am neuen Ort.
  git diff --name-only --no-renames "$base" HEAD
}

main() {
  local files
  if [[ ${1:-} == --stdin ]]; then
    files=$(cat)
  else
    files=$(changed_files "${1:-}") || { all_areas; return; }
  fi
  local f
  while IFS= read -r f; do
    [[ -n $f ]] && classify "$f"
  done <<<"$files"
  emit
}

main "$@"
