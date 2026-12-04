---
title: Übersetzungen im Server (chronos-i18n)
type: code
sources:
  - issue:#150
  - docs/arc42/09-entscheidungen/ADR-010-uebersetzungen-fluent.md
  - docs/arc42/05-bausteine/02-crate-zuschnitt.md
  - crates/i18n/src/lib.rs
  - https://crates.io/crates/fluent-bundle
  - https://github.com/projectfluent/fluent-rs
confidence: mittel
last-verified: 2026-12-04
---

# Übersetzungen im Server (chronos-i18n)

## Pflegestand der Fluent-Bibliotheken (ADR-010, Folgen; geprüft 2026-12-04)
| Crate | Version | Veröffentlicht | Bemerkung |
|---|---|---|---|
| `fluent-bundle` | 0.16.0 | 2025-05-22 | rund 27 Mio. Downloads |
| `fluent-syntax` | 0.12.0 | 2025-05-22 | wie oben |
| `fluent-langneg` | 0.13.1 (neuestes: 0.14.2, 2025-10-24) | 2024 | eigenes Repo `fluent-langneg-rs`, nicht archiviert; 0.14 nutzt ICU4X-Typen statt `unic-langid` und passt nicht zu `fluent-bundle` 0.16 (zwei `LanguageIdentifier`-Typen, doppelte Abhängigkeiten), deshalb 0.13.1 |
| `unic-langid` | 0.9.6 | 2025-05-09 | |

- Repo `projectfluent/fluent-rs`: nicht archiviert, letzter Commit 2026-09-27 (Lint-Pflege), 67 offene Issues. Die jüngste Veröffentlichung ist älter als ein Jahr, es gibt aber laufende Pflege; **kein Grund, den Task anzuhalten**. Beobachten: Fehlen weiterhin Veröffentlichungen, im Dependabot-Lauf auf Advisories achten.
- Baut mit Rust 1.100.0 ohne Warnungen im Workspace (`cargo build --workspace`, `cargo clippy`).
- Alle Versionen sind im Workspace mit `=` exakt festgelegt (Vorgabe #150).
