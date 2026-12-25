---
title: Gast-Einstieg im Frontend (#451)
type: log
sources:
  - issue:#451
---

# [2026-12-24] ingest | #451 Frontend: Gast-Einstieg mit Namensschritt und Rückkehr-Link

Einstieg der Gastseiten als zweiter Vite-Build ohne SvelteKit (`/gast`, `/beitreten`, `/gast/zurueck`), Logik in `@chronos/api` (`guest.ts`), eigener Katalog `guest.ftl`, Budget G-5 in `bundle-size` (36,96 KB von 60 KB). Abweichungen vom Wireframe S51 (keine Webschriften, kein Hinweis „Cookie verloren“, Terminseite folgt in #452) stehen in `wiki/code/frontend.md`, Abschnitt „Gast-Einstieg (#451)“.
