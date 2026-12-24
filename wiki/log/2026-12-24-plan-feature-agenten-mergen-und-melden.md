# [2026-12-24] ingest | plan-feature: Agenten mergen selbst, Session lässt sich melden

- Regel PO (2026-12-24): Die Agenten der `plan-feature`-Session mergen ihre PRs selbst, wenn kein Wireframe (`designs/`, Titel „Wireframe“) und keine Änderung unter `docs/` dabei ist. Wireframe- und `docs/`-PRs merged nur der PO (siehe `lessons/wireframes-und-docs-nur-po-merge.md`).
- Skill `plan-feature` angepasst: Schritt 4 mit zweitem Hintergrund-Befehl je Agent (meldet PR erstellt, beobachtet CI), Tabelle Meldung → Reaktion, Regeln zum Merge.
- Beobachtung aus #138: PR 433 war grün, wurde durch Merge von main mit Konflikt und roter Frontend-CI überholt; Agent per `herdr agent prompt` zum Rebase aufgefordert.
