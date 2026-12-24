---
name: delegate-issue
description: Delegiert ein GitHub-Issue an einen eigenen Claude-Code-Agenten in einem neuen herdr-Worktree (Auto Mode), der es mit dem Skill resolve-issue umsetzt. Verwenden bei "Delegiere Issue #N", "Starte #N in herdr" oder wenn mehrere Issues parallel umgesetzt werden sollen.
argument-hint: "<Issue-Nummer> [<Issue-Nummer> ...]"
---

# delegate-issue

Startet für jedes Issue in `$ARGUMENTS` einen eigenen Worktree samt Claude-Code-Agent, der `resolve-issue` ausführt. Dieser Skill setzt nichts selbst um, er richtet nur die Umgebung ein und übergibt die Aufgabe. Den Ablauf der Umsetzung (Plan, Commits, Review, PR) legt `resolve-issue` fest.

## 0. Voraussetzungen

1. Läuft die Session in herdr? `test "${HERDR_ENV:-}" = 1`. Sonst abbrechen und das sagen, herdr nicht von außen steuern.
2. Je Issue `gh issue view <N> --json number,title,state,labels`. Geschlossene Issues oder solche ohne Label `task` nicht delegieren, sondern nachfragen. Fehlt `ready-for-agent`, den Menschen darauf hinweisen und nur mit seiner Bestätigung fortfahren.
3. Gibt es `issue/<N>` schon als Branch oder Worktree (`git worktree list`, `git branch --list 'issue/<N>'`)? Dann **nicht** neu anlegen. Den Menschen fragen, ob der vorhandene Worktree wiederverwendet werden soll (`herdr worktree open`), und nie einen Worktree entfernen.
4. `git fetch origin`, damit `origin/main` aktuell ist.

## 1. Worktree anlegen

Je Issue, ohne den Fokus des Menschen zu verschieben:

```bash
herdr worktree create --cwd "$PWD" --branch issue/<N> --base origin/main --label "#<N>" --no-focus
```

Antwort (JSON) lesen und Workspace-ID, Pfad und eine Pane-ID des neuen Worktrees entnehmen, nichts raten. Ist die Struktur unklar, mit `herdr workspace get <ID>` und `herdr pane list --workspace <ID>` nachsehen. `--trust-repository` nur, wenn der Mensch das ausdrücklich verlangt.

## 2. Claude Code im Auto Mode starten

Die Pane muss an der Shell-Eingabe stehen. Name nach `[a-z][a-z0-9_-]{0,31}`:

```bash
herdr agent start issue-<N> --kind claude --pane <PANE_ID> -- --permission-mode auto
```

Schlägt der Start fehl (`agent_not_ready`, zum Beispiel wegen eines Vertrauensdialogs für den neuen Ordner), mit `herdr agent read issue-<N> --source recent-unwrapped --lines 80` nachsehen. Nichts blind bestätigen: Dialog dem Menschen zeigen und fragen.

## 3. Aufgabe übergeben

```bash
herdr agent prompt issue-<N> "/resolve-issue <N>"
```

Ohne `--wait`: Die Umsetzung dauert lange, dieser Skill wartet nicht im Vordergrund darauf. Danach kurz mit `herdr agent get issue-<N>` prüfen, dass der Agent arbeitet (`working`). Bei `blocked` oder `agent_prompt_stalled` den Bildschirm lesen und berichten, nicht erneut senden.

Der Branch `issue/<N>` existiert durch Schritt 1 bereits. Das passt zu `resolve-issue` Abschnitt 0, dort wird ein vorhandener Branch weiterverwendet.

## 4. Abschluss melden lassen

Damit der Orchestrator nicht pollen muss (das kostet Token und Kontext), je Issue **einen Wait im Hintergrund** starten, Bash mit `run_in_background: true`:

```bash
herdr agent wait issue-<N> --until working --timeout 120000 && herdr agent wait issue-<N> --until done --until blocked --timeout 14400000; herdr agent get issue-<N>
```

- Der erste Wait fängt einen veralteten Zustand `done` aus einem früheren Lauf ab (wiederverwendeter Worktree), sonst endete der zweite sofort.
- Endet der Befehl, meldet das Harness es dem Orchestrator. Erst dann den Stand prüfen: bei `done` den PR (`gh pr list --head issue/<N> --state all`), bei `blocked` den Bildschirm (`herdr agent read issue-<N> --source recent-unwrapped --lines 80`). Ein Timeout oder `unknown` melden, nicht erneut senden.
- Nicht zwischendurch mit `herdr agent get` oder `list` nachsehen und nicht schlafen, der Hintergrund-Wait ersetzt das.
- Hintergrundbefehle überleben das Beenden der Orchestrator-Session nicht. In einer neuen Session mit `herdr agent list` den Stand holen und die Waits für Agenten im Zustand `working` neu starten (ohne den ersten Wait auf `working`).

## 5. Bericht

Je Issue eine Zeile: Issue, Worktree-Pfad, Workspace/Pane, Agent-Name. Dazu der Hinweis, wie man zuschaut (`herdr agent read issue-<N>`), dass der Abschluss per Hintergrund-Wait gemeldet wird und dass die PRs von einem Menschen geprüft und gemergt werden. Mehrere Issues werden nacheinander eingerichtet, jedes in einem eigenen Worktree.

## Regeln

- Keine Worktrees, Panes oder Agenten schließen oder entfernen, auch nicht nach Fehlern. Aufräumen macht der Mensch.
- Nicht mergen, keine Issues schließen, nichts am Code ändern.
- Die Aufgabe an den Agenten ist nur `/resolve-issue <N>`. Keine zusätzlichen Anweisungen, Annahmen oder Auszüge aus dem Issue mitgeben, das Issue selbst ist die Quelle.
- `.claude/settings.local.json` ist gitignoriert und fehlt im neuen Worktree. Muss der Agent dort lokale Rechte oder Tokens haben, dem Menschen das als offenen Punkt melden.
