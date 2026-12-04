# [2026-12-04] ingest | #120 tokens.css aus tokens.json
Generator `generate-css.ts` und Skript `tokens:css`, committete `tokens.css`, Einbindung im Wurzel-Layout, Tests (Vitest, Playwright hell/dunkel). `code/frontend.md` ergänzt. Stolpersteine: Vitest leert CSS auch bei `?raw` (Option `css.include`); `#lib/*` kannte keine `.css`-Dateien.
