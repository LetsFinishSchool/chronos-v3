---
title: Profil (person.get_profile, person.update_profile)
type: code
description: "Operationen `person.get_profile` und `person.update_profile` mit Namens- und Sprachregel, nur für die eigene Person."
sources:
  - issue:#308
  - crates/domain/src/persons/mod.rs
  - crates/domain/src/persons/get.rs
  - crates/domain/src/persons/update.rs
  - crates/chronos/tests/person_profile.rs
  - docs/arc42/05-bausteine/02-crate-zuschnitt.md
confidence: hoch
last-verified: 2026-12-18
---

# Profil (#308)

Modul `chronos_domain::persons`: Anzeigename (`person.display_name`, #307) und Sprache (`person.language`, #150) der angemeldeten Person lesen und ändern. Aufruf auch über HTTP (`POST /api/v1/operations/{name}`, siehe [HTTP-Endpunkt](http-endpunkt-operationen.md)).

## Operationen
- **`person.get_profile`** (`Mode::Read`, Eingabe `{}`): `{ display_name: string|null, language: string|null }`.
- **`person.update_profile`** (`Mode::Write`): Eingabe `{ display_name, language: string|null }`, beide Felder werden immer zusammen gesetzt; Ausgabe wie `get_profile`.
- **Nur die eigene Person:** Es gibt keine Personenkennung als Eingabe, beide Operationen arbeiten auf `ctx.principal()`. Scope `Authenticated` genügt: Er lehnt Gast und Regel ab (`not_found`, Test `guest_is_refused_by_the_frame`).
- **No-op:** Gleiche (getrimmte) Werte schreiben weder Verlauf noch Ereignis. Die Zeile wird per `FOR UPDATE` gelesen; in der lesenden Transaktion von `get_profile` geht das nicht, daher zwei Abfragen in `read_profile`.
- **Verlauf/Ereignis:** Aktion `person.update_profile`, Objekt `person`; Ereignis `person.profile_updated` nur mit `id`, ohne Name und Sprache (QA-007). Kein Verbraucher.

## Prüfregeln
- Name: getrimmt, nicht leer, höchstens `PERSON_NAME_MAX_CHARS = 64` Zeichen (Unicode-Zeichen); `validation_error` mit `field: "display_name"`, `reason: "empty"|"too_long"`, `max`.
- Sprache: `null` heißt „Browsersprache“. Sonst 2 bis 35 Zeichen, nur ASCII-Buchstaben, Ziffern und `-`, erstes Zeichen ein Buchstabe; sonst `field: "language"`, `reason: "invalid"`.
- **Abweichung:** `domain` kennt `chronos-i18n` nicht (Crate-Zuschnitt), deshalb nur die Form, nicht der Katalog. Ein unbekanntes, wohlgeformtes Tag fällt über `Catalog::resolve` auf `de` zurück ([Übersetzungen](uebersetzungen-server.md)). Der Migrationskommentar in `20261204010000_person_language.sql` („gegen die Kataloge geprüft“) bleibt unverändert, Migrationen sind unveränderlich.

## Schema und Stolpersteine
- Ausgabefelder sind immer vorhanden, auch als `null`: `#[schemars(required, schema_with = ...)]`, sonst fiele `null` aus dem Schema (wie bei `team.list`).
- Neue Operationen müssen in `crates/chronos/tests/cli.rs` (`schema_lists_the_registered_operations`) eingetragen werden; außerdem `.sqlx` (`cargo sqlx prepare --workspace`) und Frontend-Typen (`chronos schema > frontend/packages/api/schema.json`, `npm -w @chronos/api run generate`).
- Lokal: eigenen Postgres-Container verwenden, `sqlx migrate run --source crates/chronos/migrations`, bevor die Makros bauen (sonst Henne-Ei mit `chronos migrate`).
- Tests: `cargo nextest run -p chronos -E 'binary(person_profile)'` (`test(...)` filtert nur Testnamen).
- `language` ist Pflichtfeld der Eingabe (`required`, `deserialize_with`): ein fehlendes Feld ist `invalid_params`, es löscht die Sprache nicht still. Löschen heißt `null`.
- Oberfläche und Anwendung der Sprache: siehe [Frontend](frontend.md), Abschnitt „Profilseite und Sprache (#310)“. Das erzeugte Eingabeschema verliert dort die Null bei `language`.
