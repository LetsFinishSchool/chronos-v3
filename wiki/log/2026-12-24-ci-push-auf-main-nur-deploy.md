---
title: CI auf main testet nicht mehr, nur noch Image und Deploy
type: log
sources:
  - .github/workflows/ci.yml
---

# 2026-12-24: Push-Lauf auf main ohne Tests

Jeder Baum lief dreimal durch die Tests (PR, Merge-Queue, Push auf `main`). Der Push-Lauf prüfte denselben Baum wie die Queue (Squash ändert ihn nicht). Jetzt laufen bei `push` nur `changes`, `image` und `deploy`; `deploy` wartet nur noch auf `image`. Pflicht-Checks gelten weiter für PR und Queue.

Folge: Ein Push an der Queue vorbei (Admin-Bypass der Ruleset) wird ungetestet ausgerollt.
