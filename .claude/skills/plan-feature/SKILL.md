---
name: plan-feature
description: Begleitet den Product Owner von einem Ziel (Feature oder Story) bis zu umsetzungsreifen Tasks und delegiert alles, was bereit ist. Verwenden bei "Plane Feature #N", "Mach #N ready", "Lass uns #N einplanen" oder wenn ein Ziel in Tasks geschnitten und umgesetzt werden soll.
argument-hint: "<Ticket-Nummer des Features oder der Story>"
---

# plan-feature

Führt gemeinsam mit dem Product Owner (PO) ein Ziel in `$ARGUMENTS` bis zur Umsetzung: Lücken finden, offene Entscheidungen vorlegen, Tasks schneiden und nach der Definition of Ready (DoR) bereit machen, dann delegieren und den Stand nachführen. Der PO entscheidet, der Skill bereitet vor und schreibt auf. Die Umsetzung selbst machen die Agenten (`delegate-issue` startet sie, `resolve-issue` setzt um).

Regeln und Muster stehen in `docs/req42/04-product-backlog/ticket-typen.md` (Typen, Struktur, DoR, DoD) und in den Vorlagen `.github/ISSUE_TEMPLATE/`. Dieser Skill wiederholt sie nicht, er verweist darauf. Vor dem Start `wiki/index.md` lesen (Code- und Konzeptseiten, die zum Ziel passen).

## 0. Ziel verstehen

1. Das Ticket lesen (`gh issue view <N>`), dazu Eltern- und Kindtickets (`gh api repos/{owner}/{repo}/issues/<N>/sub_issues`) und vorhandene Abhängigkeiten (`.../dependencies/blocked_by`). Owner und Repo explizit eintragen, die Platzhalter `{owner}` und `{repo}` greifen in GraphQL nicht.
2. Ist das Ziel ein Feature: die Stories darunter bestimmen. Ist es eine Story: direkt zu Schritt 1. Fehlen Stories oder sind sie nicht umsetzbar formuliert, zuerst das klären.
3. Den Ist-Stand im Code prüfen (`git pull`, Suche, Wiki). Was ist schon gebaut, was fehlt? Nicht aus dem Ticket raten.
4. Dem PO in wenigen Sätzen berichten: was das Ziel ist, was schon vorhanden ist, was fehlt.

## 1. Lücken und Entscheidungen sammeln

Alles, was die Tasks beeinflusst und nicht aus Ticket, `docs/` oder Code folgt, ist eine Entscheidung für den PO. Typisch: Berechtigungen, Fehlerformat, Datenmodell-Alternativen, Zuschnitt in Crates oder Pakete, Abhängigkeiten und Lizenzen, Umfang einer Story, Was-vor-Was.

- **Einen Vorschlag mitbringen.** Jede Entscheidung mit Empfehlung (als erste Option), kurzem Für und Wider und den Folgen für den Zuschnitt. Bei schwergewichtigen Entscheidungen (Architektur) eine Pro-/Contra-Liste für beide Seiten, bevor der PO entscheidet.
- **Gebündelt fragen**, mit `AskUserQuestion`, höchstens vier Fragen pro Runde, jede für sich verständlich. Keine Fragen, die Code, `docs/` oder eine übliche Konvention beantworten; dort den naheliegenden Weg wählen und es sagen.
- **Entscheidungen festhalten**, sobald sie fallen: in den betroffenen Tickets (Abschnitt „Umsetzung“ mit Datum und „PO“), bei Architekturentscheidungen als Wiki-Vorschlag unter `wiki/proposals/`. `docs/` nur ändern, wenn der PO es ausdrücklich beauftragt (dann gilt der Auftrag als Freigabe); sonst Vorschlag.
- Entscheidungen, die nur ein Teil der Tasks betreffen, blockieren die anderen nicht. Was schon feststeht, wird weiter vorbereitet und gestartet.

## 2. In Tasks schneiden

Pro Story Tasks so schneiden, dass jeder genau **ein PR** ist, von einem Agenten ohne Rückfragen lösbar und mit Prüfbefehlen belegbar. Übliche Schnitte: Datenmodell und Migration, eine Operation je Task, HTTP-Rand, Frontend je Bildschirm, Wireframe, Betrieb/Helm. Merke:

- **Wireframe zuerst**, wenn die Story UI hat (DoR Punkt 4: Mobil 320, Tablet 768, Desktop 1280, Token-Namen, alle Zustände). Fehlt ein Token, ist das ein eigener Task davor. Fehlt eine Komponente, legt der Wireframe-Task sie selbst in den gemeinsamen Komponenten an (Regeln in `designs/README.md`); nennt der Wireframe-PR neue Komponenten, wird ihre Umsetzung in Svelte ein eigener Task (`frontend/app/src/lib/components/`), von dem die Bildschirm-Tasks als „blocked by“ abhängen.
- **Betrieb und manuelle Arbeit** (Keycloak, Secrets, DNS) sind keine Agenten-Tasks. Als Task mit Checkliste für den PO anlegen, nicht `ready-for-agent`.
- **Entscheidung des PO nötig** → Task bleibt ohne `ready-for-agent`, bis die Entscheidung im Ticket steht.
- Zu großer Task → teilen. Mehr als ein PR heißt zu groß.
- Code-Namen englisch, Texte (Tickets, Doku) deutsch.

Welche Tasks, in welcher Reihenfolge und mit welchen Abhängigkeiten, dem PO kurz als Tabelle zeigen, bevor Tickets entstehen. Kleine Korrekturen sofort einarbeiten.

## 3. Tickets anlegen und verknüpfen

Je Task ein Ticket nach `.github/ISSUE_TEMPLATE/task.md`: Ziel, Umsetzung (konkret genug für einen Agenten, mit Pfaden, Namen, Verweisen auf ADR und Wiki), Fertig-wenn (prüfbar), Nicht Teil, Prüfung (lauffähige Befehle), Abschnitt „Bereit?“. Die Prüfbefehle aus den Wiki-Seiten und `ci.yml` übernehmen, nicht erfinden.

1. Vorab Nummern festlegen, wenn Tasks aufeinander verweisen (Platzhalter und Skript statt Handarbeit). Bodies in Dateien im Scratchpad schreiben, mit `gh issue create --body-file`.
2. **Sub-Issue** der Story: `POST repos/<owner>/<repo>/issues/<Story>/sub_issues` mit `sub_issue_id` (die interne `id`, nicht die Nummer, aus `gh api .../issues/<N> -q .id`).
3. **Blocker** setzen: `POST .../issues/<N>/dependencies/blocked_by` mit `issue_id` des Blockers. Jede Abhängigkeit, auch die auf Wireframe, Design-System und Betrieb, muss als „blocked by“ stehen.
4. Story aktualisieren: Taskliste, ergänzte Akzeptanzkriterien, Festlegungen des PO.
5. **`ready-for-agent`** nur vergeben, wenn die Task-DoR vollständig erfüllt ist (Ziel/Umsetzung/Fertig-wenn ausgefüllt, Eltern-Story bereit, Blocker eingetragen, Prüfbefehle, bei UI Wireframe, höchstens ein PR). Sonst fehlendes ergänzen oder das Label weglassen und den Grund sagen. „Eltern-Story bereit“: Bei Stories mit UI gilt der Merge des Wireframe-PRs durch den PO als Bestätigung; sonst Kommentar oder Label `ready`.
6. Prüfen: Stimmen Nummern, Verknüpfungen und Blocker (Stichprobe per `gh api`)? Eine Stolperstelle ist ein Platzhalter, der nicht ersetzt wurde.

## 4. Delegieren, was bereit ist

Alles, was `ready-for-agent` hat und **keinen offenen Blocker** mehr hat, sofort mit dem Skill `delegate-issue` starten, ohne erneut zu fragen. Nicht starten:

- Tasks mit offenem Blocker (auch wenn der Blocker nur noch auf PR-Merge wartet),
- Tasks ohne `ready-for-agent`,
- Tasks, deren Entscheidung beim PO liegt.

`delegate-issue` startet je Agent einen Hintergrund-Wait (Schritt 4 dort). Der Orchestrator pollt nicht und prüft Agenten erst, wenn ein Wait ihn weckt. Danach dem PO berichten: was läuft (Issue, Agent), was wartet und worauf.

**Benachrichtigung durch die Agenten.** Die Session lässt sich melden, wenn ein Agent einen PR erstellt hat oder ein Problem hat. Dafür je Agent zusätzlich zum Wait aus `delegate-issue` einen zweiten Hintergrund-Befehl starten (Bash mit `run_in_background: true`), der endet, sobald der PR existiert, und danach die CI des PR bis zum Ergebnis beobachtet:

```bash
until N=$(gh pr list --head issue/<N> --state open --json number -q '.[0].number') && [ -n "$N" ]; do sleep 30; done; echo "PR $N erstellt"; gh pr checks "$N" --watch --fail-fast; gh pr view "$N" --json number,title,state,mergeable,mergeStateStatus,statusCheckRollup
```

Das Harness weckt die Session, wenn einer der Befehle endet. Was jeweils zu tun ist:

| Meldung | Reaktion |
|---|---|
| PR erstellt, CI grün, Agent `done` | Der Agent mergt PRs ohne Wireframe und ohne `docs/` selbst (`resolve-issue`). Prüfen, ob gemergt ist (`gh pr view`), sonst den Grund klären. Freigewordene Tasks delegieren (Schritt 5). |
| PR erstellt, CI rot oder Konflikt | Der Agent behebt das selbst (höchstens 3 Versuche). Ist er `done` oder `blocked` und der PR nicht gemergt, den Agenten mit `herdr agent prompt issue-<N>` auf das konkrete Problem hinweisen (rebase, Fehlerursache), nicht selbst am Code arbeiten. |
| Agent `blocked` oder Wait-Timeout | Bildschirm lesen (`herdr agent read issue-<N> --source recent-unwrapped --lines 80`). Nichts selbst freigeben, die Frage dem PO vorlegen. |
| PR mit `designs/`, `docs/` oder Titel „Wireframe“ | Wird nicht gemergt. PR dem PO nennen und offene Punkte des Agenten weitergeben. |

Die PO-Regel dahinter steht in `wiki/lessons/wireframes-und-docs-nur-po-merge.md`.

## 5. Nachführen (Schleife)

Die Agenten mergen ihre PRs selbst, wenn die CI grün ist und der PR weder Wireframe (`designs/`, Titel „Wireframe“) noch `docs/` berührt. Der PO prüft und mergt nur Wireframe- und `docs/`-PRs und meldet sich. Bei jeder Rückmeldung oder Benachrichtigung eines Agenten:

1. `git pull`, Stand der PRs (`gh pr list --state all`) und der Blocker je offenem Task abfragen (`dependencies/blocked_by`, nur offene), laufende Agenten (`herdr agent list`, nur beim Start einer Runde oder nach Neustart der Session, sonst übernehmen das die Hintergrund-Waits).
2. Neu freigewordene Tasks delegieren (Schritt 4). Mehrere gleichzeitig, jeder in eigenem Worktree.
3. Entscheidungen, die jetzt anstehen, vorlegen; was nur beim PO liegt (Betrieb, Prüfung, Schließen von Tickets), klar als offen benennen.
4. Merkt ein Agent beim Arbeiten, dass eine Voraussetzung fehlt (zum Beispiel ein Design-System-Task), legt er ein neues Ticket an und hält an. Dann den PO fragen und das Ticket nach Entscheidung bereit machen.
5. Wenn alle Tasks einer Story gemergt sind: zuerst `verify-story` (automatische Prüfung gegen die Akzeptanzkriterien auf staging), danach `trial-feature` (der PO erprobt das Feature, Rückmeldung wird in Spezifikation und Delta-Tasks übersetzt). Stories und Features schließt der PO.

Auf Wunsch einen Abhängigkeitsgraphen zeichnen (Artifact oder Mermaid): Knoten nach Status (gemergt, Agent arbeitet, wartet, manuell), transitive Kanten weglassen.

## 6. Wiki pflegen

Nach jeder Runde Wiki nach `wiki/README.md` pflegen: Eintrag in `wiki/log/` (eine Datei je Eintrag, Format `wiki/log/README.md`), `description` im Frontmatter neuer und geänderter Seiten (der Index wird erzeugt), Vorschläge für `docs/` unter `wiki/proposals/`. Keine Geheimnisse (Secrets, Zugangsdaten, Tokens), auch nicht in Tickets; Betrieb gibt Zugangsdaten über das Secret-Verfahren weiter, nicht über das Repository.

## Regeln

- Der PO entscheidet. Nie Architektur, Berechtigungen oder Umfang selbst festlegen, nur vorschlagen und festhalten.
- PRs ohne Wireframe und ohne `docs/` mergen die Agenten (`resolve-issue`) oder, wenn ein Agent einen grünen PR meldet und nicht selbst gemergt hat, die Session (CI grün, `CLEAN`, `gh pr diff --name-only` ohne `docs/` und `designs/`). Wireframe- und `docs/`-PRs mergt nur der PO. Keine Tickets des PO (Stories, Features, Betriebs-Tasks) schließen, nichts am Code ändern. Code schreiben die Agenten.
- Nach dem Merge eines PR (Auftrag des PO, 2026-12-24) die Umgebung dieses Agenten aufräumen: Worktree und Pane (`herdr worktree remove --workspace <ID>`, nur wenn `git status` sauber ist, nie mit `--force`) und den Postgres-Container des Agenten (`docker rm -f issue-<N>-pg`, `issue-<N>-postgres-1`). Nur die eigenen Issues, nie fremde Worktrees oder Container, und nichts mit offenem PR oder ungesicherten Änderungen.
- Agenten nicht regelmäßig abfragen: die Hintergrund-Waits aus `delegate-issue` und der PR-Wait aus Schritt 4 melden Abschluss, PR und Probleme.
- `docs/` ändern nur auf ausdrücklichen Auftrag des PO.
- Wenn herdr nicht läuft (`HERDR_ENV` nicht 1), planen und Tickets bereitmachen, aber nicht delegieren, und das sagen.
- Berichte kurz und mit Tabellen: Issue, Inhalt, Stand, Blocker. Offene Punkte beim PO am Ende, mit klarer Frage.
