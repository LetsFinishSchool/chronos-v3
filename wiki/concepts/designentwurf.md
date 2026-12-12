---
title: Designentwurf mit zwei Richtungen (Ticket 210)
type: concept
sources:
  - issue:#210
  - designs/entwurf/README.md
  - designs/entwurf/token-vorschlag.md
  - designs/entwurf/tools/tokens.mjs
  - designs/entwurf/tools/pruefen.mjs
  - designs/entwurf/tools/logos.py
  - designs/entwurf/gemeinsam/prototyp.js
confidence: mittel
last-verified: 2026-12-12
---

# Designentwurf mit zwei Richtungen

Ticket 210 (Teil von 209) ersetzt für den App-Rahmen den Wireframe durch einen Entwurf: zwei klickbare Prototypen in `designs/entwurf/`, Auswahl durch den Product Owner nach dem Merge. Anlass war seine Rückmeldung, die 1:1 umgesetzten Wireframes wirkten „ein bisschen langweilig“; Ziele: modern, locker, fluide, weich, warm, fokussiert.

- **A „Lagerfeuer“** (empfohlen): Sandtöne, Glutschwarz dunkel, Purple 600 bleibt Marke, Aprikose als Hervorhebung, runde Formen, Nunito für Überschriften. Navigation: schwebende Leiste unten mit „Mehr“ (Handy), Rail (Tablet), Seitenleiste mit Gruppen (Desktop).
- **B „Kompass“**: Tintenviolett als Farbfläche (`bg.inverse`), Safran als Markierung, nur Inter, kantig. Navigation: Dock mit Kachelmenü (Handy), Reiter mit „Mehr“ (Tablet), alle Bereiche als Reiter (Desktop).
- Gemeinsame Vorschläge: Startseite für Angemeldete ist der Bereich Termine („Als Nächstes“ plus „Meine Teams“), Claim nur abgemeldet, mittige Spalte `size.content-max` 720 px, Staging-Band über dem Logo. Offene Entscheidungen stehen im README des Entwurfs, K-012-Folgen im [Vorschlag](../proposals/2026-12-12-designentwurf-k-012.md).

## Aufbau und Werkzeuge
- Prototypen: statisches HTML/CSS je Richtung, gemeinsames Verhalten in `gemeinsam/prototyp.js` über Datenattribute (`data-view`, `data-nav`, `data-menu`, `data-teams-state`, `data-dialog`); Zustände in der Adresse (`#/teams?dialog=anlegen&fall=feldfehler-leer&env=staging&steuerung=aus`).
- `tools/tokens.mjs`: führt `designs/tokens/tokens.json` mit `richtung-*/tokens.json` zusammen, erzeugt `richtung-*/tokens/tokens.css` und misst Kontraste nach den Regeln des Tokentests plus `EXTRA_RULES`; `--check` für die Prüfung.
- `tools/pruefen.mjs`: Playwright aus `frontend/node_modules`, eigener lokaler Server, prüft horizontales Scrollen, Anfragen nach außen, Konsolenfehler und `file://`, schreibt 200 Screenshots und `screens/index.html`.
- `tools/logos.py`: Wortmarken als Konturen mit fontTools aus statischen Fontsource-Schnitten (`.woff`, ohne brotli lesbar).

## Stolpersteine
- **`file://`:** Chrome lädt dort keine ES-Module und keine `<use href="sprite.svg#…">` aus Nachbardateien. Deshalb klassische Skripte und Symbole als Daten (`icons.js`), Logos per `<img>`/`<picture>`.
- **Hex-Prüfung des Tickets** (`richtung-*/*.html`, `richtung-*/*.css`): Die erzeugte Token-Datei liegt deshalb im Unterordner `tokens/`. Logos sind Bildmaterial und tragen Hex-Werte in den SVG-Dateien.
- **Screenshots mit `fullPage`** zeichnen fest positionierte Leisten an der Stelle des ersten Fensters, also mitten in die Seite. Das Skript vergrößert stattdessen das Fenster auf die Seitenhöhe.
- **Lucide 1.89:** `triangle-alert` heißt als Datei `triangle-exclamation-point` (nur Alias).
- **Palette-PNG** (256 Farben) verfälscht die warmen Flächen sichtbar; die Screenshots bleiben Vollfarbe (rund 11 MB).
- Wärmere, dunklere `bg.muted` drücken `text.success`/`text.warning` (green/amber 700) unter 4,5 : 1; eine Stufe dunkler behebt es.
- Das Ein-/Aus-Symbol droht bei einem senkrechten Zeiger in einem offenen Kreis; der Zeiger der Marke A steht deshalb schräg.
