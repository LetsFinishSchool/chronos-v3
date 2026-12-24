---
title: Gast-Sitzungen (guest, GuestStore, Gast-Principal)
type: code
sources:
  - issue:#447
  - crates/chronos/migrations/20261224120000_guest.sql
  - crates/core/src/guest/store.rs
  - crates/core/src/guest/token.rs
  - crates/core/src/invite_links.rs
  - crates/core/src/actor.rs
  - crates/core/src/scope.rs
  - crates/domain/src/teams/membership.rs
  - crates/chronos/tests/guest_store.rs
  - docs/arc42/09-entscheidungen/ADR-008-sitzung-bff-und-gast-identitaet.md
confidence: hoch
last-verified: 2026-12-24
---

# Gast-Sitzungen (#447)

Grundlage für Gäste über Einladungslinks ([Einladungslinks](einladungslinks.md)). HTTP-Endpunkte und Cookie (#448) und der Gast-Zugriff in Operationen (#449) folgen.

- **Tabelle** `guest (person_id PK → person, link_id → invite_link, session_hash UNIQUE, return_hash UNIQUE, created_at, last_seen_at)`; beide Hashes 32 Byte (CHECK). Kein eigener Ablauf: Es gilt allein der Link.
- **`chronos_core::guest::GuestStore`** (Muster `SessionStore`, aber ohne Uhr-Parameter, die Zeit stellt die Datenbank):
  - `join(&InviteLink, name) -> (Cookie, Rückkehr)`: eine Transaktion mit `person (kind guest, display_name)`, `guest` und bei Team-Link `membership` genau in diesem Team (Unter-Teams erlaubt, keine Vererbung). Liest Ziel und Gültigkeit in der Transaktion per `find_valid_by_id` aus der Datenbank; vom übergebenen `InviteLink` zählt nur die Kennung (`link.target` ist beschreibbar, ein Widerruf zwischen `find_valid` und `join` ergibt `GuestError::LinkInvalid`). Name nach der Regel des Profils, Fehler `GuestError::Validation` mit `validation_error`, `field: "name"`.
  - `resolve(&GuestToken) -> Option<Principal>`: `None` für unbekannt, widerrufen, abgelaufen und gelöschtes Ziel (nicht unterscheidbar); prüft bei **jedem** Aufruf `is_valid`, schreibt `last_seen_at`.
  - `exchange_return` (neues Cookie, altes ungültig, Rückkehr-Token bleibt) und `rotate_return(PersonId)` (alter Rückkehr-Token ungültig). Beide `None` bei ungültigem Link.
- **`GuestToken`**: 256 Bit, `Debug` ohne Wert, `hash()` SHA-256.
- **Principal:** `guest_link() -> Option<InviteLinkId>`; nur `GuestStore::resolve` erzeugt Gäste mit Link (`pub(crate)`-Konstruktor, `compile_fail`-Doctests). Test-Gäste des Rahmens (`Frame::test_actor`) haben keinen Link.
- **`Scope::Participant`**: Person (auch Betreiber) oder Gast, nicht die Regel. `Authenticated` lehnt Gäste weiter ab. Ob ein Gast an ein Objekt darf, prüft die Operation über `guest_link()` (#449).
- **Mitgliedschaftsregel** (`teams/membership.rs`, Hilfe `counts_for`): Die Mitgliedschaft eines Gastes zählt in `is_member` und `teams_of` nur mit Gast-Zeile und gültigem Link; Widerruf eines Team-Links macht alle seine Gäste sofort wirkungslos. `inherits_membership` bleibt (Gäste erben nicht). `members_of` listet weiter rohe Zeilen.

## Abweichung vom Issue-Text: Linkgültigkeit liegt in `core`
`core` darf von keinem Workspace-Crate abhängen, `Principal` und `GuestStore` brauchen aber `InviteLinkId` und `is_valid`. Entscheidung PO (Rückfrage in der Session): Kennung, `InviteLink`, `find_valid` und `is_valid` wanderten von `chronos-domain` nach `chronos_core::invite_links` (Ziele als `Uuid`); `chronos_domain::invite_links` reicht Kennung und Gültigkeit weiter und behält die Operationen und den typisierten `InviteLinkTarget` (#444). Ebenso die Namensregel: `chronos_core::person_name::validate_person_name(name, field)`, `domain` delegiert (`display_name`). Erzeugen und Widerrufen (#444) kommen nach `domain` und nutzen die Typen aus `core`.

## Stolpersteine
- Tests mit Gästen, die Mitgliedschaften brauchen, müssen den Gast an einen gültigen Link binden (Hilfen in `teams.rs`, `team_list.rs`, `appointment_read.rs`, `message_list.rs`); eine rohe `membership`-Zeile ohne `guest`-Zeile zählt nicht.
- Team in Tests löschen heißt `deleted_at` **und** `deletion_group_id` setzen (CHECK `team_deletion_state`).
- Die volle `chronos`-Suite braucht lokal fast eine Stunde (819 Tests); gezielt mit `-E 'binary(...)'` laufen lassen und im Hintergrund starten.
