---
title: Symbol trash-2 in K-012
datum: 2026-12-12
betrifft: docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
art: änderung
status: angenommen
---

## Beobachtung
Für „Löschen“ in der Baumzeile (Wireframe S12, Ticket 185) hatte der Symbolsatz kein Symbol. Der Product Owner wünschte am 2026-12-12 einen Papierkorb statt des Platzhalters `x`. Das Symbol steht seitdem in `designs/wireframes/generator/icons.py` und im Abschnitt „Symbole“ von S105; die Symboltabelle in K-012 Abschnitt „Symbole“ nennt es noch nicht.

## Vorschlag
In der Symboltabelle von K-012 eine Zeile ergänzen:

> | Löschen | `trash-2` | 24 px (Icon-Button) | Textfarbe des Icon-Buttons |

## Wirkung
Das Frontend-Ticket 196 (Team löschen) darf `trash-2` importieren (`@lucide/svelte`, namentlich). Keine weiteren Folgen: Größe und Farbregeln gelten wie für `pencil`.

## Entscheidung (Mensch)
Product Owner 2026-12-13: angenommen, Übernahme in K-012 beauftragt. Umsetzung im PR #236 (K-012, Abschnitt 5, zusammen mit `chevron-down` und `chevron-right`); mit dessen Merge ist der Vorschlag erledigt.
