---
title: Antworten (Datenmodell)
type: code
sources:
  - issue:#300
  - crates/chronos/migrations/20261218140000_response.sql
  - crates/domain/src/responses/mod.rs
  - crates/chronos/tests/responses_schema.rs
  - crates/chronos/tests/responses.rs
  - docs/req42/05-modelle/M-001-fachdatenmodell.md
  - docs/req42/05-modelle/M-003-zustaende.md
  - docs/arc42/08-konzepte/K-001-fachmodell-und-persistenz.md
confidence: hoch
last-verified: 2026-12-18
---

# Antworten (Tabelle `response`, Modul `responses`)

- **Tabelle** (Migration `20261218140000_response.sql`): `response (id, appointment_id → appointment, person_id → person, status, created_at, updated_at)`, eindeutig je `(appointment_id, person_id)` (Bedingung `response_appointment_person_key`, `23505`), Index `response_person` auf `person_id`. Bedingung `response_status_known` (`accepted`, `declined`, `23514`).
- **Festlegungen (PO 2026-12-18):** Nur gegebene Antworten haben eine Zeile; „offen“ ist die Differenz zu den Mitgliedern des Teams (abgeleitet, kein Zustand `open`). „Zeitweise“ kommt später per Migration an der Bedingung. Kein Hinweistext. Löschzustand (#199) und Gast-Schlüssel (#51) folgen per Migration, deshalb der Surrogat-Schlüssel `id` neben dem eindeutigen Paar.
- **Code:** `chronos_domain::responses` mit `ResponseStatus` (`Serialize`/`JsonSchema`, `snake_case`, englische Doc-Kommentare), `ResponseId`, `Response` (Zeiten als `Timestamp`), `upsert_response`, `find_response(appointment, person)`, `list_responses_of_appointment` (`sqlx::query!` auf `&mut PgConnection`). Keine Berechtigungs- oder Terminprüfung; das gehört in die Operationen (#301).
- **Upsert:** `INSERT … ON CONFLICT (appointment_id, person_id) DO UPDATE SET status, updated_at = now()`, danach `find_response`. `created_at` und `id` bleiben. **Stolperstein:** `now()` ist der Beginn der Transaktion; setzt und ändert man innerhalb **einer** Transaktion, ist `updated_at` gleich `created_at`. Der Test arbeitet deshalb mit einzelnen Anweisungen auf einer Verbindung (jede in eigener Transaktion).
- **Unbekannter Termin oder Person:** der Fremdschlüssel meldet `23503` als `sqlx::Error`; die Operationen prüfen vorher. `find_response` filtert noch nicht nach gelöschten Terminen, weil die Tabelle keinen Löschzustand trägt.
- **Tests:** `responses_schema.rs` (Status, Eindeutigkeit, Fremdschlüssel, Vorgaben), `responses.rs` (anlegen und ändern, finden, auflisten, Fremdschlüssel über das Modul).
