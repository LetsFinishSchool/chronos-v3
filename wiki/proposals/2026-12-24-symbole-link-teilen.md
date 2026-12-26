---
title: Symbole für „Link teilen“ in K-012 Abschnitt 5
type: proposal
description: "Symbole link, copy und share-2 in K-012 Abschnitt 5 (#445)."
datum: 2026-12-24
betrifft: docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md (Abschnitt 5 „Symbole“)
art: änderung
status: offen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Der Wireframe `designs/wireframes/S50-termin-link-teilen.*` (Task 445, Story 50) zeigt im Menü „Weitere Aktionen“
den Eintrag „Link teilen“ und im Dialog die Buttons „Kopieren“ und „Teilen“. K-012 Abschnitt 5 führt dafür kein
Symbol. Ohne Symbol hätte der Menüeintrag als einziger keines; die Einträge „Entfallen lassen“ und „Löschen“ haben
eines.

## Vorschlag
Neue Zeilen in der Tabelle von K-012 Abschnitt 5 (Lucide, ISC):

| Verwendung | Lucide-Name | Größe | Farbe |
|---|---|---|---|
| Menüeintrag „Link teilen“ | `link` | 24 px | `text.brand` |
| Button „Kopieren“ (Link in die Zwischenablage) | `copy` | 20 px | Textfarbe des Buttons |
| Button „Teilen“ (Web Share) | `share-2` | 20 px | Textfarbe des Buttons |

## Wirkung
Drei zusätzliche Importe aus `@lucide/svelte` in der Umsetzung des Dialogs (Task 446). Tokentest unverändert, die
Farben sind schon erlaubt.

## Entscheidung (Mensch)
