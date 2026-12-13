---
title: Symbole chevron-right und chevron-down in K-012
datum: 2026-12-13
betrifft: docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
art: änderung
status: offen
---

## Beobachtung
Der Team-Baum (Wireframe S10, Ticket 233) braucht einen Knopf zum Ein- und Ausklappen von Unter-Teams. Der Symbolsatz kennt dafür kein Symbol. Der Product Owner hat am 2026-12-13 entschieden, `chevron-right` (eingeklappt) und `chevron-down` (aufgeklappt) aufzunehmen. Die Symboltabelle in K-012 Abschnitt 5 nennt sie noch nicht.

## Vorschlag
In der Symboltabelle von K-012 eine Zeile ergänzen:

> | Ein-/Ausklappen | `chevron-right` (eingeklappt), `chevron-down` (aufgeklappt) | 24 px (Icon-Button, Größe `lg`) | `text.secondary` |

## Wirkung
Das Frontend-Ticket 233 importiert beide Symbole namentlich aus `@lucide/svelte`. Keine weiteren Folgen: Größe und Farbregeln gelten wie für `pencil`; `text.secondary` ist eine erlaubte Symbolfarbe.

## Entscheidung (Mensch)
