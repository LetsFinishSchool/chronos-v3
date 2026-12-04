# [2026-12-04] ingest | #106 Tokentest (Vitest)
Kontrasttest für `tokens.json` (WCAG 2.2 AA, 2 Modi, 2 Verläufe) mit Vitest, Aliasauflösung als Modul `resolve.ts`, CI-Schritt `test:unit`. `code/frontend.md` und `concepts/farb-und-token-system.md` aktualisiert. Stolperstein: `node:fs` im Test scheitert in `svelte-check` ohne `@types/node`, JSON-Import löst es.
