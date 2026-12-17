---
title: Tokens size.date-tile und size.date-tile-large für die Datumskachel
datum: 2026-12-15
betrifft: designs/tokens/tokens.json, docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
art: neu
status: offen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Die Datumskachel (Wochentag, Tag, Monat) ist seit Task 269 eine Komponente in S105
(`designs/wireframes/generator/S105-basiskomponenten.py`, Abschnitt „Datumskachel“). Sie steht in jeder
Terminzeile (52 px), in „Als Nächstes“ und im Termin-Detail (68 px). Beide Maße haben kein Token; Wireframes
S239-terminliste und S239-termin-detail (bis Task 270: S239-termine-ansehen) nennen sie als feste Werte. Der
Entwurf Richtung A führt sie schon als
`size.date-tile` (52px) und `size.date-tile-large` (68px) in `designs/entwurf/richtung-a/tokens.json`.
Nach den Regeln in `designs/README.md` werden fehlende Tokens nicht im Wireframe-Task erfunden.

## Vorschlag
In `designs/tokens/tokens.json` unter `size`:

```json
"date-tile": { "$type": "dimension", "$value": "52px", "$description": "Datumskachel in der Terminzeile" },
"date-tile-large": { "$type": "dimension", "$value": "68px", "$description": "Datumskachel bei „Als Nächstes“ und im Termin-Detail" }
```

Danach `tokens:css` laufen lassen und die Wireframes S105/S239 auf `{size.date-tile}` und
`{size.date-tile-large}` umstellen (sie lesen das Maß dann aus `tokens.json`).

## Wirkung
Eigener Design-System-Task vor der Umsetzung der Terminliste (#245). Tokentest unverändert (nur Maße, keine
Farben). K-012 braucht keinen neuen Abschnitt; die Größen stehen wie `size.control` nur in den Tokens.

## Entscheidung (Mensch)
