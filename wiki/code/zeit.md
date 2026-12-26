---
title: Zeitgrundlage (jiff, Zeitzonen, timestamptz)
type: code
description: "`chronos_core::time` mit `jiff` und eingebetteter Zeitzonendatenbank, Umgang mit Ortszeit und Stolpersteine."
sources:
  - issue:#240
  - docs/arc42/09-entscheidungen/ADR-012-zeitbibliothek.md
  - docs/arc42/08-konzepte/K-007-mehrsprachigkeit-und-zeitzonen.md
  - crates/core/src/time.rs@ce1e7a2
  - crates/chronos/tests/time.rs@ce1e7a2
  - crates/chronos/tests/architecture.rs@ce1e7a2
confidence: hoch
last-verified: 2026-12-14
---

# Zeitgrundlage

Verbindlich sind ADR-012 und K-007. Diese Seite ist die Landkarte des Codes (Stand #240). Tabelle und Typen des Termins folgen mit #241, Zeitzone von Team und Person mit #16.

## Bausteine (`chronos_core::time`)
- **Abhängigkeiten:** `jiff` 1.1 (Feature `tzdb-bundle-always`) und `jiff-tzdb` 1 (nur für `VERSION`), beide im Workspace deklariert. Das Modul re-exportiert `Timestamp`, `TimeZone` und `civil`, damit `chronos-domain` keine eigene `jiff`-Abhängigkeit braucht.
- **`zone(name) -> Result<TimeZone, UnknownTimeZone>`:** löst nur über `TimeZoneDatabase::bundled()` auf (einmal in `OnceLock`). `jiff::tz::db()` nähme zuerst die Systemdatenbank des Images. Die Suche ignoriert Groß- und Kleinschreibung (jiff).
- **`resolve_local(civil::DateTime, &TimeZone) -> Result<Timestamp, TimeOutOfRange>`:** „compatible“ (RFC 5545): Lücke → Zeitpunkt nach der Lücke, Überlappung → erster Zeitpunkt. **Abweichung vom Ticket:** `Result` statt `Timestamp`, weil `compatible()` am Rand des Bereichs (Jahr ±9999) fehlschlagen kann; Panik in der Bibliothek wäre schlechter.
- **`micros(Timestamp) -> i64`, `from_micros(i64)`:** Epochen-Mikrosekunden für `timestamptz`.
- **`tzdb_version()`:** `jiff_tzdb::VERSION` (IANA-Release, `2026f`); `serve` loggt sie als `tzdb_version` (Level info) **nach** der Zeile „listening on …“, weil die CLI-Tests die erste stderr-Zeile als Adresse lesen.

## Stolpersteine
- **Genauigkeit der SQL-Form:** Die kurze Form aus den Sitzungen (`n * interval '1 microsecond'`) rechnet in `double precision` und ist ab 2^53 µs (rund Jahr 2255) ungenau (Befund in #240). Die exakte Form für Termine steht an einer Stelle: im Doc von `time::micros` (Test: `crates/chronos/tests/time.rs`). `session/store.rs` bleibt bei der kurzen Form, seine Werte liegen nahe „jetzt“.
- **Sitzungs-Hilfen nicht zusammengeführt:** `session::micros` nimmt `SystemTime` (öffentliche Signaturen, `SessionError::TimeOutOfRange` auch für Zeiten vor der Epoche); eine Umstellung auf `Timestamp` änderte Verhalten und Tests. Daher getrennte Hilfen; spätere Aufräumarbeit.
- **Nachweis „eingebettete Datenbank“** ist schwach: Der Test `zone_data_is_the_embedded_data` vergleicht Offsets mit der aus `jiff_tzdb::get` gebauten Zone; stimmt die Systemdatenbank überein, unterscheidet er nicht. Verlässlich ist die Bauart (`zone` kennt nur `bundled()`).
- **Obergrenze:** `Timestamp` endet bei `9999-12-30T22:00:00Z` (Sekunde 253402207200); PostgreSQL reicht bis 4713 v. Chr. zurück, jiff weiter (Jahr −9999).
- **`chrono`** darf nicht in `chronos-core`/`chronos-domain` (auch nicht über `sqlx`); der Architekturtest prüft die aufgelöste Kette ohne Dev-Abhängigkeiten über `cargo metadata --locked`. `sqlx` braucht dafür kein Feature `chrono`, `deny.toml` hat keine Ausnahme dafür.

## Tests
Unit-Tests in `crates/core/src/time.rs` (Berlin: Winter, Sommer, Lücke 2027-03-28T02:30 → 01:30Z, Überlappung 2027-10-31T02:30 → 00:30Z), `crates/chronos/tests/time.rs` (Datenbank-Roundtrip, braucht `DATABASE_URL`), `tests/cli.rs` (Logeintrag), `tests/architecture.rs` (Regel plus Test der Prüfung).
