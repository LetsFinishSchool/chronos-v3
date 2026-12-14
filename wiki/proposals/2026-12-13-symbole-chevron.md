---
title: Symbole chevron-right und chevron-down in K-012
datum: 2026-12-13
betrifft: docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
art: ergänzung
status: angenommen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Der Wireframe S10 (Unter-Teams-Baum) zeichnet einen Ein-/Ausklapp-Knopf mit einem Winkel nach rechts (eingeklappt) und nach unten (aufgeklappt). K-012 Abschnitt 5 kennt dafür kein Symbol, neue Symbole entstehen nur über ein Design-System-Ticket oder auf Entscheidung des Product Owners. Der PO hat am 2026-12-13 bei der Erprobung von Story #10 entschieden, beide Winkel aufzunehmen (Ticket #233).

## Vorschlag
In K-012 Abschnitt 5 (Symbole) zwei Zeilen ergänzen:

| Verwendung | Lucide-Name | Größe | Farbe |
|---|---|---|---|
| Unter-Teams aufgeklappt (einklappen) | `chevron-down` | 24 px (Knopf 24 × 24 px) | `text.secondary` |
| Unter-Teams eingeklappt (ausklappen) | `chevron-right` | 24 px (Knopf 24 × 24 px) | `text.secondary` |

Der Knopf trägt `aria-expanded` und einen `aria-label` mit Fluent-Schlüssel (Regel 8 in K-012), das Symbol ist dekorativ.

## Wirkung
- Frontend importiert `ChevronRight` und `ChevronDown` aus `@lucide/svelte` (Ticket #233).
- Der Wireframe-Generator zeichnet den Winkel bisher selbst (`Pen.chevron`); keine Änderung nötig, die Form entspricht dem Lucide-Symbol.
- Keine neue Abhängigkeit, Lizenz ISC wie der übrige Satz.

## Entscheidung (Mensch)
Product Owner 2026-12-13: angenommen, Übernahme in K-012 beauftragt. Umsetzung im PR #236 (K-012, Abschnitt 5, zusammen mit `trash-2`); mit dessen Merge ist der Vorschlag erledigt.
