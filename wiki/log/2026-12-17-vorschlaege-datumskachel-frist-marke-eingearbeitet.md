# [2026-12-17] promote | Vorschläge Datumskachel-Tokens und Art Frist/Marke

Auftrag des PO (2026-12-17): angenommene Vorschläge in `docs/` einarbeiten und löschen.

- `docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md`: Layoutmaße um `size.date-tile` (52 px) und `size.date-tile-large` (68 px) ergänzt.
- `docs/req42/08-terminologie/glossar.md`: „Frist/Marke“ als interner Begriff, nicht in der Oberfläche („Mit Ende“ / „Nur Zeitpunkt“).
- Vorschläge `2026-12-15-token-datumskachel.md` und `2026-12-15-art-frist-marke-nicht-sichtbar.md` gelöscht; Index, `wiki/code/frontend.md` und `wiki/code/wireframes.md` verweisen jetzt auf `docs/`.
- Story-239-Text und Wireframes S14/S15 waren bereits angepasst (#278), die Tokens stehen seit #277 in `tokens.json`; die Wireframe-Skripte lesen sie bereits (`T.px`). Kein Folgetask nötig.
