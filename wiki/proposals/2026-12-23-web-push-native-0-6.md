---
title: ADR-004 Punkt 5 nennt web-push-native 0.5, umgesetzt ist 0.6
type: proposal
description: "ADR-004 Punkt 5 nennt web-push-native 0.5, umgesetzt ist 0.6 (#326)."
datum: 2026-12-23
betrifft: docs/arc42/09-entscheidungen/ADR-004-sprache-und-laufzeit.md
art: änderung
status: offen
---

## Beobachtung
Task #326 setzt den Web-Push-Kanal um. `web-push-native` 0.5 zieht über `p256` 0.13 `crypto-bigint` 0.5.5 mit RUSTSEC-2026-0387 (Zeitvarianz bei konstantzeitigen Operationen); `cargo deny check` scheitert, die Meldung verlangt `crypto-bigint` ab 0.7.6. Version 0.6 der Bibliothek behebt das und besteht `cargo deny check`. Quelle: Issue #326, `Cargo.toml`.

## Vorschlag
In ADR-004 Punkt 5 „`web-push-native` 0.5“ durch „0.6“ ersetzen (Bedingungen unverändert).

## Wirkung
Nur die Versionsangabe; Kanal-Schnittstelle und Bedingungen bleiben. `jwt-simple` 0.12 bleibt (Panic-Falle: Längenprüfung des Schlüssels im Kanal).

## Entscheidung (Mensch)
