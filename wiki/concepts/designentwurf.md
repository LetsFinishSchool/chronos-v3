---
title: Designentwurf mit zwei Richtungen (Ticket 210)
type: concept
description: "Designentwurf mit zwei Richtungen (Ticket 210): „Lagerfeuer“ (vom PO gewählt) und „Kompass“, Werkzeuge und Stolpersteine."
sources:
  - issue:#210
  - designs/entwurf/README.md
  - designs/entwurf/token-vorschlag.md
  - designs/entwurf/tools/tokens.mjs
  - designs/entwurf/tools/pruefen.mjs
  - designs/entwurf/tools/logos.py
  - designs/entwurf/gemeinsam/prototyp.js
  - designs/entwurf/richtung-a/termine.js
  - Rückmeldung Product Owner 2026-12-13 (Session)
  - issue:#209
  - issues:#220-#229
  - docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
  - designs/README.md
confidence: mittel
last-verified: 2026-12-13
---

# Designentwurf mit zwei Richtungen

Ticket 210 (Teil von 209) ersetzt für den App-Rahmen den Wireframe durch einen Entwurf: zwei klickbare Prototypen in `designs/entwurf/`, Auswahl durch den Product Owner (A, 2026-12-13). Anlass war die Rückmeldung des Product Owners, die 1:1 umgesetzten Wireframes wirkten „ein bisschen langweilig“; Ziele: modern, locker, fluide, weich, warm, fokussiert.

- **A „Lagerfeuer“** (empfohlen): Sandtöne, Glutschwarz dunkel, Purple 600 bleibt Marke, Aprikose als Hervorhebung, runde Formen, Nunito für Überschriften. Navigation: schwebende Leiste unten mit „Mehr“ (Handy), Rail (Tablet), Seitenleiste mit Gruppen (Desktop).
- **B „Kompass“**: Tintenviolett als Farbfläche (`bg.inverse`), Safran als Markierung, nur Inter, kantig. Navigation: Dock mit Kachelmenü (Handy), Reiter mit „Mehr“ (Tablet), alle Bereiche als Reiter (Desktop).
- Gemeinsame Vorschläge: Startseite für Angemeldete ist der Bereich Termine („Als Nächstes“ plus „Meine Teams“), Claim nur abgemeldet, mittige Spalte `size.content-max` 720 px, Staging-Band über dem Logo. Entscheidungen des Product Owners stehen im README des Entwurfs, K-012-Folgen sind mit #220 in `docs/` übernommen (K-012 Abschnitte 1 bis 3 und 5, `designs/README.md`).

## Rückmeldung des Product Owners (2026-12-13)
- **A „Lagerfeuer“ gefällt deutlich besser, B „Kompass“ nicht.** Die Animation der Startseite für Abgemeldete (schwebende Karten) soll bleiben.
- Gewünscht: ein Blick auf Termine im Design A. Umgesetzt als **Ausblick Termine** in `richtung-a/termine.js` (nicht Teil von Ticket 210): Startseite mit „Als Nächstes“ und Antwortknöpfen direkt auf der Startseite, Agenda nach Wochen, Termin-Detail mit Antwort (inklusive „zeitweise“ mit Freitext), Antwortübersicht mit Namen, Nachrichten, Absagen/Wiederherstellen, Dialog „Termin anlegen“ mit Art als Kacheln. Grundlage: Stories 14, 15, 18, 19, 55, 73. Einstieg `#/termine?ausblick=termine`. Kann den Wireframe-Tasks 130 (S14) und 132 (S19) als Vorlage dienen.

## Entscheidungen und Folge-Tasks (2026-12-13)
- Product Owner wählt **A „Lagerfeuer“**; B bleibt als Vergleich im Repository. Logo: neue Marke „Glutbogen“ aus A. Navigation zeigt in Produktion nur vorhandene Bereiche (Termine als Start für Angemeldete, Teams, Konto), keine „Kommt bald“-Platzhalter.
- Umsetzung als Sub-Issues von Story 209, Reihenfolge über Blocker: #220 K-012 und Entwurfsregeln (`docs/`, vom PO beauftragt) → #221 Tokens und Tokentest → #222 Schriften → #223 Basiskomponenten; #224 Instanzkennzeichnung (`CHRONOS_INSTANCE_LABEL`, `GET /api/v1/instance`, Helm `instanceLabel`) unabhängig → #225 Logo, Favicon, Staging-Band → #226 App-Rahmen mit Navigation → #227 Startseiten, #228 Teamliste und Dialoge; #229 Wireframes S105/S29/S103/S9 an die Richtung anpassen.
- Ausblick Termine ist in #130 (S14) und #132 (S19) als Vorlage verlinkt, nicht als Vorgabe.
- #220 erledigt: K-012 beschreibt Lagerfeuer (Schrift, Layoutmaße, Bewegung, neue Tokens, Regeln 10 bis 12, Tokentest, Symbole), `designs/README.md` erklärt `designs/entwurf/` (A gilt, B verworfen) und die Regeln App-Rahmen als S105-Komponente und Bottom Sheet unter 768 px. Bis #221 beschreibt K-012 Tokens, die in `designs/tokens/tokens.json` noch fehlen.
- #229 erledigt: Wireframes S105, S29, S103, S9 nutzen den App-Rahmen und die neuen Maße, Details in [Wireframe-Generator](../code/wireframes.md).
- Nach #220/#221 (PO 2026-12-14 angenommen, in K-012 übernommen): Regel 7 („`brand.primary` dunkel nicht auf `bg.muted`“) entfällt, weil der Tokentest mit den Lagerfeuer-Werten kein knappes Paar mehr findet (die Nummer 7 bleibt leer, Regeln 8 bis 12 behalten ihre Nummern); `circle-user` (Navigation „Konto“) und `chevron-right` (Konto-Knopf) stehen jetzt in Abschnitt 5. Hinweis für die Umsetzung (#223, #226): Das Menü „Mehr“ in A macht den aktiven Eintrag nicht fetter, Regel 11 verlangt es, die Umsetzung folgt der Regel und nicht dem Prototyp.

## Aufbau und Werkzeuge
- Prototypen: statisches HTML/CSS je Richtung, gemeinsames Verhalten in `gemeinsam/prototyp.js` über Datenattribute (`data-view`, `data-nav`, `data-menu`, `data-teams-state`, `data-dialog`); Zustände in der Adresse (`#/teams?dialog=anlegen&fall=feldfehler-leer&env=staging&steuerung=aus`).
- `tools/tokens.mjs`: führt `designs/tokens/tokens.json` mit `richtung-*/tokens.json` zusammen, erzeugt `richtung-*/tokens/tokens.css` und misst Kontraste nach den Regeln des Tokentests plus `EXTRA_RULES`; `--check` für die Prüfung.
- `tools/pruefen.mjs`: Playwright aus `frontend/node_modules`, eigener lokaler Server, prüft horizontales Scrollen, Anfragen nach außen, Konsolenfehler und `file://`, schreibt 242 Screenshots und `screens/index.html`.
- `tools/logos.py`: Wortmarken als Konturen mit fontTools aus statischen Fontsource-Schnitten (`.woff`, ohne brotli lesbar).

## Stolpersteine
- **`file://`:** Chrome lädt dort keine ES-Module und keine `<use href="sprite.svg#…">` aus Nachbardateien. Deshalb klassische Skripte und Symbole als Daten (`icons.js`), Logos per `<img>`/`<picture>`.
- **Hex-Prüfung des Tickets** (`richtung-*/*.html`, `richtung-*/*.css`): Die erzeugte Token-Datei liegt deshalb im Unterordner `tokens/`. Logos sind Bildmaterial und tragen Hex-Werte in den SVG-Dateien.
- **Screenshots mit `fullPage`** zeichnen fest positionierte Leisten an der Stelle des ersten Fensters, also mitten in die Seite. Das Skript vergrößert stattdessen das Fenster auf die Seitenhöhe.
- **Datenattribut auf `<html>` gleich einem Selektor-Attribut:** Steht der Zustand als `data-menu` (oder `data-ausblick`) auf `<html>`, findet `querySelectorAll("[data-menu]")` auch `<html>` und blendet beim Umschalten von `hidden` die ganze Seite aus (Review-Fund #210). Zustände auf `<html>` deshalb anders benennen (`data-open-menu`, `data-ausblick-modus`).
- **Lucide 1.89:** `triangle-alert` heißt als Datei `triangle-exclamation-point` (nur Alias).
- **Palette-PNG** (256 Farben) verfälscht die warmen Flächen sichtbar; die Screenshots bleiben Vollfarbe (rund 16 MB).
- Wärmere, dunklere `bg.muted` drücken `text.success`/`text.warning` (green/amber 700) unter 4,5 : 1; eine Stufe dunkler behebt es.
- Beim Anpassen der Textfarben die Rangfolge der Basis halten (`text.primary` dunkler als `text.secondary` dunkler als `text.muted`); sonst wirkt „deaktiviert“ kräftiger als Sekundärtext (Review-Fund #210, A und B brauchten dafür eine eigene Stufe 600).
- Das Ein-/Aus-Symbol droht bei einem senkrechten Zeiger in einem offenen Kreis; der Zeiger der Marke A steht deshalb schräg.
