---
title: Der Wiki-Index wird erzeugt, nicht von Hand gepflegt
type: lesson
description: "wiki/index.md entsteht aus dem Frontmatter der Seiten (`tools/wiki/build-index.py`) und ist nicht eingecheckt, weil gemeinsame lange Zeilen ständig Merge-Konflikte erzeugten."
sources:
  - issue:#540
  - tools/wiki/build-index.py
confidence: hoch
last-verified: 2026-12-26
---

# Der Wiki-Index wird erzeugt

**Problem.** Bis #540 hatte `wiki/index.md` eine Zeile je Seite, und jeder PR hängte sein „(#NNN)“ an dieselbe lange Zeile. Parallele PRs änderten dieselben Zeilen und konfligierten fast immer. Eine Merge-Regel `merge=union` hätte die Zeilen verdoppelt.

**Lösung.** Die Beschreibung steht als `description` im Frontmatter der Seite. `python3 -I tools/wiki/build-index.py` baut daraus `wiki/index.md` (gruppiert nach `type`, sortiert nach Pfad); die Datei steht in `.gitignore`. Zwei PRs ändern dann nie dieselbe Datei, solange sie verschiedene Seiten berühren.

**Regeln.**
- `title`, `type` und `description` sind Pflicht (`--check`, auch in der CI im Job `changes`). Ausgenommen sind `README.md`, `log/` und Vorlagen mit Unterstrich.
- `description` ist ein einzeiliger Satz in Anführungszeichen. Ticketnummern und Einzelheiten gehören in den Seitentext.
- Der Index wird beim Sitzungsstart erzeugt (Hook `SessionStart` in `.claude/settings.json`, opencode-Plugin). Der Git-Hook `post-checkout` war nicht nötig. Fehlt er trotzdem, einmal das Skript starten.
- Einträge ohne Markdown-Seite (Diagramm `crate-zuschnitt.excalidraw`) stehen in `EXTRA_ENTRIES` im Skript.
- Vorschläge unter `proposals/` haben `type: proposal`.

**Stolperstein.** Eine `description` mit `#NNN` muss in Anführungszeichen stehen, sonst beginnt für YAML ein Kommentar.
