---
title: plan-feature merged grüne PRs selbst und räumt Agent-Umgebungen auf
type: log
sources:
  - session:2026-12-24 (Vorgabe des PO)
---

# 2026-12-24: Session darf mergen und aufräumen

Der PO erlaubt der `plan-feature`-Session (Orchestrator), einen gemeldeten PR selbst zu mergen, wenn er weder Wireframe noch Änderungen in `docs/` enthält (CI grün, `CLEAN`). Danach räumt die Session auf: Worktree und herdr-Pane des Agenten (`herdr worktree remove`, nur bei sauberem `git status`) und dessen Postgres-Container (`issue-<N>-pg`). Wireframe- und `docs/`-PRs mergt weiter nur der PO (siehe `wiki/lessons/wireframes-und-docs-nur-po-merge.md`).

Aufgeräumt: #138, #422, #423, #427, #428 (alle gemergt). Skill `plan-feature` angepasst.
