---
title: Symbolsatz (Lucide) im Design-System
type: concept
description: "Symbolsatz Lucide im Design-System: Größen, Farben nur über `text.*`, Symbolliste und `icons.py` für Wireframes."
sources:
  - issue:#167
  - docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
  - designs/tokens/tokens.json
  - designs/wireframes/generator/icons.py
  - frontend/app/src/lib/tokens/contrast.test.ts
  - issue:#168
  - frontend/app/src/lib/components/Icon.svelte
  - issue:#233
  - issue:#220
  - issue:#269
  - issue:#270
  - issue:#445
confidence: mittel
last-verified: 2026-12-24
---

# Symbolsatz (Lucide)

Entscheidung des Product Owners vom 2026-12-04 (Ticket 167): **Lucide** (ISC, Linienstil), im Frontend über `@lucide/svelte` mit nur namentlich importierten Symbolen. Freigegeben am 2026-12-06 und in `docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md` umgesetzt (Abschnitte 1, 2 Regel 8 und 5). Eingebunden in `frontend/` seit #168: Komponente `Icon`, Strich 2 px über `nonScalingStroke`, `npm audit` ohne Funde; Einzelheiten in [Frontend-Gerüst](../code/frontend.md).

## Tokens
- `size.icon-sm|md|lg` = 16 / 20 / 24 px in `designs/tokens/tokens.json`, als `--size-icon-*` in `tokens.css`. Fließtext/Badge/Feldfehler 16, Button 20, Alert/Icon-Button/Schließen 24.
- **Keine neuen Farbtokens:** Symbole erben die Textfarbe (`currentColor`) und nutzen `text.primary|secondary|brand|info|success|warning|danger`. Der Tokentest hat dafür die Regel „icons on backgrounds“ (3 : 1 auf jedem `bg.*`, beide Modi; `ICON_COLORS` in `contrast.test.ts`; die Regel „text on backgrounds“ verlangt für dieselben Tokens ohnehin 4,5 : 1, die Icon-Regel hält die erlaubte Farbliste fest); `text.muted` ist nur für Deaktiviertes und nicht enthalten. Seit #220 erlaubt K-012 auf den eigenen Flächen `bg.accent` und `bg.staging` nur deren Partnertexte `text.on-accent` und `text.on-staging` als Symbolfarbe (etwa „Als Nächstes“, leere Teamliste).

## Symbolliste
`info`, `circle-check`, `triangle-alert`, `circle-x` (Alerts, Feldfehler), `x` (Schließen), `circle-user` (Konto-Menü für S29), `plus`, `check`, `pencil`, `refresh-cw`, `trash-2` (Löschen, seit #185 auf Wunsch des PO 2026-12-12 in `icons.py` und S105, seit #236 in K-012). `chevron-right` (eingeklappt) und `chevron-down` (aufgeklappt) für „Ein-/Ausklappen“ im Team-Baum (Entscheidung des PO 2026-12-13, Ticket 233; Größe `lg`, `text.secondary`; seit #236 in K-012). Seit #220 (Richtung „Lagerfeuer“) außerdem in K-012: `calendar`, `users`, `ellipsis` (Navigation, 24 px; „Mehr“ erst ab mehr als vier Bereichen), `log-out` (Menüeintrag, 24 px), `chevron-right` (Link, 16 px), `arrow-right` (Button, 20 px); `size.icon-lg` gilt damit auch für Navigation und Menüeinträge. Der Prototyp nutzt zusätzlich `log-in` am Anmelden-Button, `circle-user` als Navigationspunkt „Konto“ (Leiste, Rail, Seitenleiste in `text.brand`) und `chevron-right` im Konto-Knopf der Seitenleiste; beide stehen seit 2026-12-14 in K-012 Abschnitt 5 (PO-Entscheidung). Neue nur über ein Design-System-Ticket oder Entscheidung des PO.

Seit #269 (PO-Freigabe in der Session 2026-12-15, Auftrag gilt als Freigabe für K-012): `calendar-plus` (Termin anlegen, Button 20 / Icon-Button 24 px), `chevron-left` (Rücklink, 16 px), `clock` und `map-pin` (Zeit und Ort eines Termins, 16 px, `text.secondary`), `ban` (Badge „Termin abgesagt“, 16 px); `users` zusätzlich 16 px für das Team in „Als Nächstes“. Geometrie aus `@lucide/svelte` 1.89.0 (in `node_modules` des Haupt-Checkouts, der Worktree hat keine).

Seit #270: `ellipsis` auch in `icons.py` und S105, für den Icon-Button „Weitere Aktionen“ im Termin-Detail (Menü mit Absagen und Löschen, PO 2026-12-17). Drei Kreise mit r = 1; in Feather hieß es `more-horizontal` (MIT). K-012 führt `ellipsis` nur als „Navigation Mehr“; die neue Verwendung und `calendar`/`clock`/`map-pin` mit 20 px in `text.brand` in der Karte „Wann und wo“ stehen als [Vorschlag](../proposals/2026-12-17-symbole-termin-detail.md).

Seit #445: `link` (Menüeintrag „Link teilen“, 24 px), `copy` und `share-2` (Buttons „Kopieren“ und „Teilen“, 20 px) in `icons.py` und S105, Geometrie aus lucide-static 1.87.0; [Vorschlag](../proposals/2026-12-24-symbole-link-teilen.md) für K-012.

## Wireframes
- `designs/wireframes/generator/icons.py` enthält die Lucide-Pfade (lucide-static 1.87.0) und flacht sie zu Linienzügen ab, weil Excalidraw keine SVG-Pfade kennt; `wirelib.py` hat dafür `polyline`. Lizenzvermerk im Modul, Wortlaut in `LICENSE-lucide.txt` daneben: `info`, `check`, `plus`, `x`, `triangle-alert` und `circle-x` stammen aus Feather (MIT), der Rest ist ISC.
- **Stolperstein:** Lucide zeichnet Punkte (`M12 8h.01`) über die runde Linienkappe; Excalidraw hat keine Kappen, `icons.draw` zeichnet sie als gefüllten Kreis mit 2 px.
- S105 zeigt die Symbole in Alert, Schließen-Buttons, Feldfehlern, Buttons und im Abschnitt „Symbole“; S9 nutzt dieselben Zeichner und wurde neu erzeugt.
