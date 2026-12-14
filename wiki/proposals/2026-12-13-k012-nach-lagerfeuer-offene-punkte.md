---
title: K-012 nach Lagerfeuer: Regel 7 und Symbole für „Konto“
datum: 2026-12-13
betrifft: docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
art: änderung
status: offen
---

## Beobachtung
Bei der Übernahme von Richtung A „Lagerfeuer“ in K-012 (#220) blieben zwei Stellen offen, die das Issue nicht verlangt hat (Review #220, Runden 2 und 3):

1. **Regel 7** („`brand.primary` im Dunkelmodus nicht auf `bg.muted`, unter 3 : 1“) und der Verweis darauf in Regel 9 stimmen nur für die heutigen Basiswerte (purple 500 auf neutral 700, 2,62 : 1). In A erreicht dunkel purple 400 auf `bg.muted` (ember 750) 5,33 : 1 und `bg.danger` (red 500) 3,74 : 1. Die Einschränkung schadet nicht, ihre Begründung ist aber für A falsch. Quelle: `designs/entwurf/richtung-a/tokens.json`, `designs/entwurf/tools/tokens.mjs`.
2. **„Konto“ in der Navigation:** In A ist „Konto“ ein Navigationspunkt mit `circle-user` (Leiste, Rail, Seitenleiste in `text.brand`) und `chevron-right` im Konto-Knopf der Seitenleiste (`designs/entwurf/richtung-a/index.html`, `style.css`). K-012 Abschnitt 5 kennt `circle-user` nur als Icon-Button des Konto-Menüs und `chevron-right` nur im Link.
3. **Regel 11 „fette Schrift“:** Im Menü „Mehr“ von A bekommt der aktive Eintrag Fläche und Balken, aber keine schwerere Schrift (`style.css`, `.menu-item[aria-current]`); Navigationspunkte und Leiste werden aktiv fetter. Umsetzung (#223, #226) sollte der Regel folgen, nicht der Referenz.

## Vorschlag
- Nach #221 (Tokens in `tokens.json`) Regel 7 mit dem Tokentest neu messen; trifft die Unterschreitung nicht mehr zu, Regel 7 streichen oder auf die tatsächlich knappen Paare umschreiben und den Halbsatz in Regel 9 anpassen.
- In K-012 Abschnitt 5 vor #226 ergänzen: „Navigation Konto | `circle-user` | 24 px (Navigation) | `text.secondary`, aktiv `text.brand`“ und `chevron-right` „16 px (Konto-Knopf der Seitenleiste) | `text.secondary`“.
- Punkt 3 ist keine Änderung an `docs/`, sondern ein Hinweis für #223/#226.

## Wirkung
Keine Änderung an Code bis #221/#226; danach Tokentest-Messung und gegebenenfalls Symbolliste im Frontend (`Icon`-Importe).

## Entscheidung (Mensch)

## Nachtrag 2026-12-14 (#221)
Tokentest mit Lagerfeuer-Werten gemessen: Kein Paar liegt unter Grenze + 0,15, dunkle `status.*` auf `bg.surface` sind nicht mehr knapp. Regel 7 stimmt damit nicht mehr und kann gestrichen werden (Halbsatz in Regel 9 anpassen).
