---
title: Symbole des Termin-Details in K-012 Abschnitt 5
type: proposal
description: "calendar, clock und map-pin (20 px, `text.brand`) sowie ellipsis als Icon-Button „Weitere Aktionen“ in K-012 (#270)."
datum: 2026-12-17
betrifft: docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md (Abschnitt 5 „Symbole“)
art: änderung
status: offen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Der Product Owner hat in der Session zu Task 270 (2026-12-17) für das Termin-Detail entschieden: Angaben kompakt
mit Symbolen wie im Entwurf Richtung A statt Beschriftungen, und neben „Bearbeiten“ ein Menü „…“ mit Absagen und
Löschen. Der Wireframe `designs/wireframes/S239-termin-detail.*` (Generator `S239-termin-detail.py`) nutzt dafür
Symbole, die K-012 Abschnitt 5 so noch nicht führt:

- `calendar` für das Datum eines Termins. K-012 kennt `calendar` nur für Navigation und „Als Nächstes“.
- `clock` und `map-pin` in der Karte „Wann und wo“ mit 20 px in `text.brand`, wie im Entwurf (`.detail-facts .icon`
  in `designs/entwurf/richtung-a/style.css`). K-012 führt beide nur mit 16 px in `text.secondary` für Terminzeile
  und „Als Nächstes“.
- `ellipsis` als Icon-Button „Weitere Aktionen“, der ein Menü öffnet. K-012 kennt `ellipsis` nur als
  „Navigation Mehr“.

Die Farbe `text.brand` ist für Symbole erlaubt (K-012 Abschnitt 1, Tokentest „icons on backgrounds“).

## Vorschlag
Neue Zeilen in der Tabelle von K-012 Abschnitt 5:

| Verwendung | Lucide-Name | Größe | Farbe |
|---|---|---|---|
| Datum eines Termins (Termin-Detail) | `calendar` | 20 px | `text.brand` |
| Zeit eines Termins (Termin-Detail) | `clock` | 20 px | `text.brand` |
| Ort eines Termins (Termin-Detail) | `map-pin` | 20 px | `text.brand` |
| Weitere Aktionen (Menü öffnen) | `ellipsis` | 24 px (Icon-Button) | Textfarbe des Icon-Buttons |

Die bestehenden Zeilen „Zeit eines Termins“ und „Ort eines Termins“ (16 px, `text.secondary`) erhalten den Zusatz
„(Terminzeile, „Als Nächstes“)“.

## Wirkung
Keine neuen Lucide-Symbole im Frontend-Paket nötig (alle schon im Symbolsatz). Die Umsetzung des Details (#245)
importiert `calendar`, `clock`, `map-pin` und `ellipsis`. Tokentest unverändert.

## Entscheidung (Mensch)
