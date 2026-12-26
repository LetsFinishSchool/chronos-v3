---
title: Token size.wide-max für zweispaltige Ansichten (Termin-Detail)
type: proposal
description: "Token `size.wide-max` mit 1040 px für das zweispaltige Termin-Detail (#270)."
datum: 2026-12-17
betrifft: designs/tokens/tokens.json, docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
art: neu
status: offen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Der Product Owner hat in der Session zu Task 270 (2026-12-17) für das Termin-Detail auf Desktop zwei Spalten wie
im Entwurf Richtung A gewählt (links Angaben, „Deine Antwort“, Nachrichten; rechts Antwortübersicht, 3 : 2).
`size.content-max` (720 px) ist dafür zu schmal. Der Entwurf nutzt `size.wide-max` 1040 px
(`designs/entwurf/richtung-a/tokens.json`, `.column-wide` in `designs/entwurf/richtung-a/style.css`), das in
`designs/tokens/tokens.json` fehlt. Der Wireframe `designs/wireframes/S239-termin-detail.*` (Generator
`S239-termin-detail.py`, Konstante `WIDE_MAX`) nennt das Maß deshalb als festen Wert. Fehlende Tokens werden nach
`designs/README.md` nicht im Wireframe-Task erfunden.

## Vorschlag
In `designs/tokens/tokens.json` unter `size`:

```json
"wide-max": { "$type": "dimension", "$value": "1040px", "$description": "Höchstbreite zweispaltiger Ansichten wie das Termin-Detail" }
```

Danach `tokens:css` laufen lassen und den Wireframe S239-termin-detail auf `{size.wide-max}` umstellen.

In `designs/README.md`, Abschnitt Wireframes, Punkt „App-Rahmen“: „… zeigen den Inhalt in der mittigen Spalte
(`size.content-max`, zweispaltige Ansichten wie das Termin-Detail `size.wide-max`).“

## Wirkung
Eigener Design-System-Task vor der Umsetzung des Termin-Details (#245). Bei 1280 px wirkt das Maß noch nicht (die
Spalte ist dort 920 px), erst bei breiteren Fenstern. Tokentest unverändert (nur ein Maß).

## Entscheidung (Mensch)
