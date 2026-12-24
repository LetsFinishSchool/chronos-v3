---
title: Einladungslinks (Tabelle und Token)
type: code
sources:
  - issue:#443
  - crates/chronos/migrations/20261224100000_invite_link.sql
  - crates/core/src/invite_token.rs
  - crates/core/src/invite_links.rs
  - crates/chronos/tests/invite_link_schema.rs
  - crates/chronos/tests/invite_link_token.rs
  - docs/req42/05-modelle/M-002-berechtigungsmodell.md
confidence: hoch
last-verified: 2026-12-24
---

# Einladungslinks (Tabelle `invite_link`, `InviteToken`, Gültigkeit)

Nur Grundlage; Erzeugen und Widerrufen (#444) und Oberfläche folgen, die Gast-Sitzung steht in [Gäste](gaeste.md) (#447). Seit #447 liegt das Modul in `chronos_core::invite_links` (nicht mehr `chronos_domain`), Ziele sind `Uuid`. Entscheidungen PO 2026-12-23/24 (Feature #49): zwei Linkarten, je Ziel mehrere gleichzeitig, nur als Hash gespeichert (der Link ist nur beim Erzeugen sichtbar).

- **Tabelle** `invite_link (id, kind, team_id, appointment_id, token_hash bytea UNIQUE, created_by → person, created_at, expires_at NULL, revoked_at NULL)`. Bedingungen: `invite_link_kind_known`, `invite_link_target` (genau ein Ziel passend zur Art), `invite_link_expiry` (Team-Link hat `expires_at`, Termin-Link nicht; Zusatz zum Issue), `invite_link_token_hash_length` (32 Byte). Teilindizes je Ziel. Ein CHECK verwirft nur `FALSE`, daher überall `IS NOT NULL`/`IS NULL`; Postgres meldet bei mehreren verletzten Bedingungen nur eine, Tests prüfen den Namen deshalb nur dort, wo genau eine verletzt ist.
- **Token** `chronos_core::invite_token::InviteToken`: `generate()` (256 Bit `getrandom`, URL-sicher ohne Padding), `from_fragment`, `hash()` (SHA-256, öffentlich, weil `chronos-domain` die Suche macht), `Debug` ohne Wert. Muster `session/token.rs`.
- **Gültigkeit** nur über `chronos_core::invite_links`: `find_valid(conn, &token)`, `is_valid(conn, id)` und die Varianten `find_valid_at`/`is_valid_at` mit frei gewählter Zeit (`None` = `now()` der Datenbank). Eine SQL-Abfrage für alle: nicht widerrufen **und** bei Team-Links `team.deleted_at IS NULL` und `expires_at > Zeitpunkt`, bei Termin-Links `appointment.deleted_at IS NULL`, `ends_at IS NOT NULL` und `ends_at + 30 Tage > Zeitpunkt`. Die Grenze selbst gilt nicht mehr (offen am Ende). Ein Verschieben des Termins verschiebt den Ablauf, weil er nicht gespeichert ist.
- **Stolpersteine:** 30 Tage werden als `720 hours` gerechnet, nicht als `interval '30 days'` (das rechnet in der Zeitzone der Sitzung und verschöbe die Grenze über eine Zeitumstellung). Tests mit festem „jetzt“ brauchen Team-Link-Ablauf im Jahr 2096 (`FAR_FUTURE`), sonst läuft er gegen das echte `now()` der Datenbank ab; mit einem zu großen Wert scheitert `time::from_micros` (`TimeOutOfRange`).
- **Sicherheitstest QA-007** (`invite_link_token.rs`): 10 000 Token paarweise verschieden, URL-sicher, mindestens 128 Bit, `Debug` verrät nichts, Spaltenliste der Tabelle ohne Klartextspalte und `row_to_json` ohne Token, gespeichert ist genau der SHA-256, falsche Token (zufällig, leer, verlängert, Großschreibung, Hash als Token) finden nichts, widerrufene, abgelaufene, zu gelöschtem Team/Termin gehörende und Fristen-Links finden nichts, Grenze Terminende + 30 Tage auf die Mikrosekunde, Verschieben des Termins verschiebt den Ablauf.
