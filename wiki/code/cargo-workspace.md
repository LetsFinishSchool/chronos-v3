---
title: Cargo-Workspace und Architekturtest
type: code
description: "Aufbau des Cargo-Workspace mit acht Crates, Binary `chronos` und Architekturtest mit Positivliste samt Stolperstellen."
sources:
  - issue:#99
  - docs/arc42/05-bausteine/02-crate-zuschnitt.md
  - docs/arc42/09-entscheidungen/ADR-009-teststrategie-und-architekturregeln.md
  - Cargo.toml@380e69f
  - crates/chronos/tests/architecture.rs@380e69f
  - crates/chronos/src/main.rs@380e69f
  - rust-toolchain.toml@1c961a8
  - crates/chronos/tests/cli.rs@19720ed
  - issue:#113
  - crates/web/src/lib.rs
  - issue:#150
confidence: hoch
last-verified: 2026-12-06
---

# Cargo-Workspace und Architekturtest

Verbindlich ist der [Crate-Zuschnitt](../../docs/arc42/05-bausteine/02-crate-zuschnitt.md); diese Seite ist die Landkarte des Codes dazu (Stand #99). Seit #150 hat der Workspace **acht** Crates: `chronos-i18n` (`crates/i18n`) kam hinzu, Details in `code/uebersetzungen-server.md`.

## Aufbau
- Wurzel-`Cargo.toml`: `resolver = "3"`, `edition = "2024"`, `[workspace.package]` (Version, `publish = false`), `[workspace.dependencies]` für **alle** Abhängigkeiten (Workspace-Crates per `path`, fremde mit Version), `[workspace.lints]` (`unsafe_code = "forbid"`, `clippy::all = warn`). Jedes Crate erbt mit `x.workspace = true` und `[lints] workspace = true`.
- `rust-toolchain.toml`: 1.100.0 mit `rustfmt`, `clippy`; `rust-version` im Workspace gleich. Vorgabe des Product Owners in #99 (ursprünglich 1.95.0 im Ticket). Lokal fehlende Version: `rustup toolchain install 1.100.0 --profile minimal --component rustfmt --component clippy`.
- **Ungenutzte Abhängigkeiten:** Cargo ab 1.100 warnt bei Abhängigkeiten, die der Code nicht nutzt (Manifest-Warnung, `clippy -D warnings` fängt sie **nicht**, nur ein Blick auf `cargo build`). Leere Crates binden ihre erlaubten Kanten deshalb mit `use <crate> as _;` ein. Sobald echter Code die Kante nutzt, kann die Zeile weg.
- **Kanten erst mit dem Verbraucher:** Die Positivliste erlaubt `web`, `worker` und `chronos` die Kante zu `chronos-i18n`; in die `Cargo.toml` kommt sie erst, wenn Code sie nutzt (#23). Auch ein ungenutzter Eintrag in `[workspace.dependencies]` warnt Cargo.
- Crates unter `crates/<kurz>`, Paketname `chronos-<kurz>`, Bibliotheksname `chronos_<kurz>`. Das Binary heißt `chronos` (`crates/chronos/src/main.rs`).
- Modulkommentar jeder `lib.rs`/`main.rs`: ein Satz zum Zweck plus Verweis auf Kapitel 5. Die Listen „Zuständig / Nicht zuständig“ stehen bewusst nur in `docs/`, damit keine zweite, ungeprüfte Fassung driftet.

## Binary
- `chronos worker` ist seit #102 implementiert (`code/worker-and-outbox.md`); der frühere Exit-Code 69 („not implemented yet“) wird nicht mehr verwendet.
- **`chronos serve` (Stand #113, erweitert in #96):** liest zusätzlich `CHRONOS_ENV` (`Environment::from_env`, ungültig = `Failure::Config`, Exit 1, vor dem Datenbankzugriff) und übergibt `Frame::new(pool, environment)` an `chronos_web::serve`. Liest `CHRONOS_LISTEN` (Standard `127.0.0.1:8080`; ungültig = `Failure::Config`, Exit 1, noch **vor** dem Datenbankzugriff), prüft das Schema (`ensure_schema`), bindet den Listener, schreibt `chronos serve: listening on <Adresse>` auf stderr (der Test mit Port 0 liest die Adresse daraus) und ruft `chronos_web::serve(listener, &frontend_dir, frame, shutdown)`; vor dem Schema liest `frontend_dir()` `CHRONOS_FRONTEND_DIR` und verlangt dort eine `index.html` (sonst `Failure::Config`, Exit 1), siehe `code/frontend.md`. SIGTERM und Strg+C lösen Graceful Shutdown aus, Exit 0.
- **`crates/web`:** `router(frontend_dir, frame)` (seit #96, Operationsendpunkt siehe [HTTP-Endpunkt](http-endpunkt-operationen.md)) mit `GET /healthz` (200, `ok`, keine Prüfung) und der Frontend-Auslieferung, `serve(listener, frontend_dir, frame, shutdown)`. Tests: Szenario über `tower::ServiceExt::oneshot` mit temporärem Build-Verzeichnis, TCP-Test mit Port 0. Abhängigkeiten: `axum` 0.8, `tower-http` 0.7 (Feature `fs`), `tower` 0.5 (nur Dev, Feature `util`); `tokio` im Workspace um `net` und `signal` erweitert. Darauf baut #103 auf; der Operationsendpunkt (#96) ist umgesetzt. Details zur Auslieferung: `code/frontend.md`.
- Der SIGTERM-Test in `tests/cli.rs` sendet das Signal über das Programm `kill`, weil `unsafe_code = "forbid"` gilt.
- Ursprünglich verlangte #99 Exit-Code 2. Der Product Owner hat auf 69 umgestellt, weil clap bei Bedienfehlern (unbekannter Unterbefehl, falsches Argument, kein Unterbefehl) **ebenfalls** mit 2 endet und der Aufrufer beides nicht unterscheiden konnte. Ein Test sichert, dass Bedienfehler weiter mit 2 enden. Für eigene Exit-Codes nie 2 verwenden.
- `use chronos_domain as _;` in `main.rs` bleibt stehen, auch wenn es ungenutzt aussieht: Es linkt die Operationen (später über `inventory`).

## Architekturtest (`crates/chronos/tests/architecture.rs`)
- Die Positivliste steht als Konstante `ALLOWED` im Test und muss der Tabelle in Kapitel 5 gleichen. Neues Crate = Eintrag in `ALLOWED` **und** Freigabe des Zuschnitts durch den Product Owner.
- Liest `cargo metadata --no-deps`; zählt jede Kante zwischen Workspace-Crates, auch Dev- und Build-Abhängigkeiten.
- Prüft: Crates und Positivliste deckungsgleich, keine Kante außerhalb der Liste, keine Zyklen. Die Prüffunktionen haben eigene Tests an gebauten Graphen.
- **Kein `chrono` im Fachkern** (#240): `core_and_domain_do_not_depend_on_chrono` liest `cargo metadata --locked` mit Auflösung (Fremdcrates, ohne Dev-Abhängigkeiten) und prüft die erreichbaren Crates von `chronos-core` und `chronos-domain`. Siehe [Zeitgrundlage](zeit.md).
- **Zyklen:** Bei normalen Abhängigkeiten lehnt Cargo selbst ab (`error: cyclic package dependency`), der Test kommt gar nicht zum Laufen. Über **Dev-Abhängigkeiten** erlaubt Cargo Zyklen; die fängt erst der Test (`workspace_has_no_cycles`). Gegenprobe in #99: `chronos-core` mit Dev-Abhängigkeit auf `chronos-domain`.

## Prüfbefehle
```
cargo build --workspace --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked
```
`cargo-nextest` ist nicht vorinstalliert: `cargo install --locked cargo-nextest` (dauert einige Minuten). Gezielt einen Test: `cargo nextest run -E 'test(workspace_has_only_allowed_edges)'`.
