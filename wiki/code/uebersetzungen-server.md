---
title: Übersetzungen im Server (chronos-i18n)
type: code
description: "Crate `chronos-i18n` (Fluent, `Catalog`, Rückfall `de`, Paritätstest), `person.language` und Pflegestand der Bibliotheken."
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

## Aufbau (Stand #150)
- Crate `crates/i18n` (`chronos-i18n`), keine Abhängigkeit zu anderen Workspace-Crates. Noch **kein** Verbraucher: `web`, `worker` und `chronos` tragen die Kante erst mit dem ersten Verbraucher (#23) in ihre `Cargo.toml` ein, sonst warnt Cargo vor ungenutzten Abhängigkeiten. Aus dem gleichen Grund steht `chronos-i18n` noch nicht in `[workspace.dependencies]`. Erlaubt sind die Kanten schon in der Positivliste des Architekturtests.
- Kataloge: `i18n/<sprache>/notifications.ftl` (`de`, `en`), eingebettet mit `include_str!` über die Tabelle `SOURCES` in `crates/i18n/src/catalog.rs`. Eine neue Sprache braucht Verzeichnis plus Tabelleneintrag. `ui.ftl` liest nur der Client. Die Dateien enthalten bis #23 nur einen Kommentarkopf.
- API: `Catalog::new()`, `languages()`, `resolve(Option<&str>) -> Language`, `message(&Language, id, &Args) -> Result<String, Error>`; `Catalog::from_sources` für Tests. `Args` (`text`, `number`) und `Error` sind eigene Typen, damit Fluent nicht aus dem Crate herausragt (`cargo-deny` erlaubt `fluent-bundle` nur mit `wrappers = ["chronos-i18n"]`).
- **Rückfall:** `resolve` liefert bei fehlendem, leerem oder ungültigem Wunsch und bei Sprachen ohne Katalog `de`. `message` nutzt bei fehlender Nachricht den Katalog `de`; fehlt sie auch dort, `Error::MessageNotFound { id }`. Fehlende Variable → `Error::Format` statt eines Textes mit Platzhalter.
- `use_isolating = false`: Die Fluent-Isolationszeichen würden unsichtbar in E-Mails und Push-Texte gelangen.
- **Stolperstein:** `fluent-langneg` 0.14 nutzt ICU4X-Typen, `fluent-bundle` 0.16 `unic-langid`; mit 0.14 passen die `LanguageIdentifier`-Typen nicht zusammen und `Cargo.lock` hat Duplikate. Deshalb 0.13.1.
- **Paritätstest:** `crates/i18n/tests/catalog_parity.rs` prüft mit `fluent-syntax` jede `*.ftl` unter `i18n/*/` (außer `ui.ftl`, außer Dateien, die nur in `de` stehen). Gemeldet werden Syntaxfehler, fehlende oder zusätzliche Nachrichten und abweichende Variablen (auch in Selektoren, Attributen und Funktionsargumenten). Fixtures in `tests/fixtures/`.
- **Konto:** Migration `20261204010000_person_language.sql` (`person.language text`, `NULL` = nicht gewählt, kein `CHECK`); Test `crates/chronos/tests/person_language.rs`. Lesen und Schreiben kommt mit #30, Verwendung mit #23.
- **Stolperstein Migrationen:** `sqlx::migrate!()` bettet beim Kompilieren ein; eine neue Migration löst keinen Neubau aus. Wer lokal `chronos migrate` ausführt, ohne dass sich Code geändert hat, `touch crates/chronos/src/main.rs`. Tests (`#[sqlx::test]`) bauen bei geänderten Testdateien ohnehin neu.
- Rootless Docker mit pasta: Port 54329 nicht erreichbar, Socket-Notlösung wie in `datenbank-und-migrationen.md` (erneut bestätigt, #150).
