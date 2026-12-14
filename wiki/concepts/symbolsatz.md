---
title: Symbolsatz (Lucide) im Design-System
type: concept
sources:
  - issue:#167
  - wiki/proposals/2026-12-04-symbolsatz-lucide.md
  - docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
  - designs/tokens/tokens.json
  - designs/wireframes/generator/icons.py
  - frontend/app/src/lib/tokens/contrast.test.ts
  - issue:#168
  - frontend/app/src/lib/components/Icon.svelte
  - issue:#233
  - wiki/proposals/2026-12-13-symbole-chevron.md
  - issue:#220
confidence: mittel
last-verified: 2026-12-13
---

# Symbolsatz (Lucide)

Entscheidung des Product Owners vom 2026-12-04 (Ticket 167): **Lucide** (ISC, Linienstil), im Frontend über `@lucide/svelte` mit nur namentlich importierten Symbolen. Freigegeben am 2026-12-06 und in `docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md` umgesetzt (Abschnitte 1, 2 Regel 8 und 5); Vorschlag: [Symbolsatz Lucide in K-012](../proposals/2026-12-04-symbolsatz-lucide.md). Eingebunden in `frontend/` seit #168: Komponente `Icon`, Strich 2 px über `nonScalingStroke`, `npm audit` ohne Funde; Einzelheiten in [Frontend-Gerüst](../code/frontend.md).

## Tokens
- `size.icon-sm|md|lg` = 16 / 20 / 24 px in `designs/tokens/tokens.json`, als `--size-icon-*` in `tokens.css`. Fließtext/Badge/Feldfehler 16, Button 20, Alert/Icon-Button/Schließen 24.
- **Keine neuen Farbtokens:** Symbole erben die Textfarbe (`currentColor`) und nutzen `text.primary|secondary|brand|info|success|warning|danger`. Der Tokentest hat dafür die Regel „icons on backgrounds“ (3 : 1 auf jedem `bg.*`, beide Modi; `ICON_COLORS` in `contrast.test.ts`; die Regel „text on backgrounds“ verlangt für dieselben Tokens ohnehin 4,5 : 1, die Icon-Regel hält die erlaubte Farbliste fest); `text.muted` ist nur für Deaktiviertes und nicht enthalten. Seit #220 erlaubt K-012 auf den eigenen Flächen `bg.accent` und `bg.staging` nur deren Partnertexte `text.on-accent` und `text.on-staging` als Symbolfarbe (etwa „Als Nächstes“, leere Teamliste).

## Symbolliste
`info`, `circle-check`, `triangle-alert`, `circle-x` (Alerts, Feldfehler), `x` (Schließen), `circle-user` (Konto-Menü für S29), `plus`, `check`, `pencil`, `refresh-cw`, `trash-2` (Löschen, seit #185 auf Wunsch des PO 2026-12-12 in `icons.py` und S105; K-012 steht noch aus, siehe [Vorschlag](../proposals/2026-12-12-symbol-trash-2.md)). `chevron-right` (eingeklappt) und `chevron-down` (aufgeklappt) für „Ein-/Ausklappen“ im Team-Baum (Entscheidung des PO 2026-12-13, Ticket 233; Größe `lg`, `text.secondary`; K-012 steht noch aus, siehe [Vorschlag](../proposals/2026-12-13-symbole-chevron.md)). Seit #220 (Richtung „Lagerfeuer“) außerdem in K-012: `calendar`, `users`, `ellipsis` (Navigation, 24 px; „Mehr“ erst ab mehr als vier Bereichen), `log-out` (Menüeintrag, 24 px), `chevron-right` (Link, 16 px; die Zeile für Ein-/Ausklappen im Team-Baum fehlt weiter), `arrow-right` (Button, 20 px); `size.icon-lg` gilt damit auch für Navigation und Menüeinträge. Der Prototyp nutzt zusätzlich `log-in` am Anmelden-Button, `circle-user` als Navigationspunkt „Konto“ (Leiste, Rail, Seitenleiste in `text.brand`) und `chevron-right` im Konto-Knopf der Seitenleiste; diese Verwendungen stehen nicht in K-012 und brauchen vor #226 ein Design-System-Ticket oder eine PO-Entscheidung. Neue nur über ein Design-System-Ticket oder Entscheidung des PO.

## Wireframes
- `designs/wireframes/generator/icons.py` enthält die Lucide-Pfade (lucide-static 1.87.0) und flacht sie zu Linienzügen ab, weil Excalidraw keine SVG-Pfade kennt; `wirelib.py` hat dafür `polyline`. Lizenzvermerk im Modul, Wortlaut in `LICENSE-lucide.txt` daneben: `info`, `check`, `plus`, `x`, `triangle-alert` und `circle-x` stammen aus Feather (MIT), der Rest ist ISC.
- **Stolperstein:** Lucide zeichnet Punkte (`M12 8h.01`) über die runde Linienkappe; Excalidraw hat keine Kappen, `icons.draw` zeichnet sie als gefüllten Kreis mit 2 px.
- S105 zeigt die Symbole in Alert, Schließen-Buttons, Feldfehlern, Buttons und im Abschnitt „Symbole“; S9 nutzt dieselben Zeichner und wurde neu erzeugt.
