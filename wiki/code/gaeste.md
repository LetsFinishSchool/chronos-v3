---
title: Gast-Sitzungen (guest, GuestStore, Gast-Principal)
type: code
sources:
  - issue:#449
  - crates/domain/src/appointments/access.rs
  - crates/chronos/tests/guest_access.rs
  - issue:#447
  - issue:#448
  - issue:#451
  - crates/web/src/guest.rs
  - crates/chronos/tests/guest_http.rs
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
last-verified: 2026-12-27
---

# Gast-Sitzungen (#447)

Grundlage für Gäste über Einladungslinks ([Einladungslinks](einladungslinks.md)). HTTP-Endpunkte und Cookie stehen seit #448 (unten); der Gast-Zugriff in Operationen (#449) folgen.

- **Tabelle** `guest (person_id PK → person, link_id → invite_link, session_hash UNIQUE, return_hash UNIQUE, created_at, last_seen_at)`; beide Hashes 32 Byte (CHECK). Kein eigener Ablauf: Es gilt allein der Link.
- **`chronos_core::guest::GuestStore`** (Muster `SessionStore`, aber ohne Uhr-Parameter, die Zeit stellt die Datenbank):
  - `join(&InviteLink, name) -> (Cookie, Rückkehr)`: eine Transaktion mit `person (kind guest, display_name)`, `guest` und bei Team-Link `membership` genau in diesem Team (Unter-Teams erlaubt, keine Vererbung). Liest Ziel und Gültigkeit in der Transaktion per `find_valid_by_id` aus der Datenbank; vom übergebenen `InviteLink` zählt nur die Kennung (`link.target` ist beschreibbar, ein Widerruf zwischen `find_valid` und `join` ergibt `GuestError::LinkInvalid`). Name nach der Regel des Profils, Fehler `GuestError::Validation` mit `validation_error`, `field: "name"`.
  - `resolve(&GuestToken) -> Option<Principal>`: `None` für unbekannt, widerrufen, abgelaufen und gelöschtes Ziel (nicht unterscheidbar); prüft bei **jedem** Aufruf `is_valid`, schreibt `last_seen_at`.
  - `exchange_return` (neues Cookie, altes ungültig, Rückkehr-Token bleibt) und `rotate_return(PersonId)` (alter Rückkehr-Token ungültig). Beide `None` bei ungültigem Link.
- **`GuestToken`**: 256 Bit, `Debug` ohne Wert, `hash()` SHA-256.
- **Principal:** `guest_link() -> Option<InviteLinkId>`; nur `GuestStore::resolve` erzeugt Gäste mit Link (`pub(crate)`-Konstruktor, `compile_fail`-Doctests). Test-Gäste des Rahmens (`Frame::test_actor`) haben keinen Link.
- **`Scope::Participant`**: Person (auch Betreiber) oder Gast, nicht die Regel. `Authenticated` lehnt Gäste weiter ab. Ob ein Gast an ein Objekt darf, prüft die Operation über `guest_link()` (#449).
- **Mitgliedschaftsregel** (`teams/membership.rs`, Hilfe `counts_for`): Die Mitgliedschaft eines Gastes zählt in `is_member` und `teams_of` nur mit Gast-Zeile und gültigem Link; Widerruf eines Team-Links macht alle seine Gäste sofort wirkungslos. `inherits_membership` bleibt (Gäste erben nicht). `members_of` listet weiter rohe Zeilen.

## HTTP (#448, `crates/web/src/guest.rs`)
- `GuestStore::find_link(&InviteToken) -> Option<LinkPreview { link, title, guests_only }>` (Termintitel oder Teamname; `guests_only` bei Termin-Link und Unter-Team) und `cookie_lifetime(link)` (Restlaufzeit nach `invite_links::remaining_lifetime`, Max-Age des Cookies). `web` darf `sqlx` nicht nutzen, deshalb liegt beides in `core`.
- `chronos_web::router(frontend, frame, auth, guests, instance)` und `serve` bekommen den `GuestStore` von `chronos` (`main.rs`). Die Routen gibt es **auch ohne `Auth`** (Testmodus, E2E); die Origin-Prüfung `require_origin` gilt auf `/guest` nur mit `Auth`.
- `POST /guest/session {token, name?}`: ungültig → 404 `not_found` (immer gleich, Körper bis auf die Korrelations-ID); gültig ohne Cookie dieses Links und ohne Namen → `needs_name {kind, title, guests_only}`; mit Namen → `join`, Cookie `__Host-chronos_guest` (`Secure; HttpOnly; SameSite=Lax; Path=/`, Max-Age bis Linkablauf), `ready {return_token}` (nur hier); mit Cookie dieses Links → `ready`. Ein Cookie eines anderen Links zählt nicht. Ungültiger Name: 422 `validation_error` am Feld `name`. Körper ohne `token`: 422 `invalid_params`.
- `POST /guest/return {return_token}` → neues Cookie, `ready`; sonst 404. `POST /guest/return-link` nur mit gültigem Gast-Cookie (sonst 401 `unauthenticated`), rotiert und liefert `return_token`.
- **`api::principal`:** Sitzungs-Cookie hat Vorrang; dann das Gast-Cookie (unbekannt, widerrufen, abgelaufen → 401); ein ungültiges Sitzungs-Cookie plus gültiges Gast-Cookie gilt als Gast; ohne beide Cookies der Test-Principal im Testmodus. Ein ungültiges Cookie fällt nie auf ihn zurück.
- `Referrer-Policy: no-referrer` auf `/gast`, `/beitreten`, `/gast/zurueck` und darunter (`NO_REFERRER_PAGES` in `lib.rs`). Test `neither_tokens_nor_names_reach_the_log` fängt das Log auf TRACE ab.
- Stolperstein Tests: Ein Termin wird in Tests mit `deleted_at` **und** `deletion_group_id` gelöscht (CHECK `appointment_deletion_state`). Der Test-Router braucht jetzt einen `GuestStore` (`GuestStore::new(pool)`; ohne Datenbankzugriff genügt `db::connect_lazy`). Bei hoher Rechnerlast laufen `sqlx::test`s in `PoolTimedOut`; einzeln wiederholen.

## Frontend (#451)
Die Seiten `/gast`, `/beitreten` und `/gast/zurueck` stehen in [Frontend-Gerüst](frontend.md#gast-einstieg-451). Der Server liefert sie als `gast/index.html` usw. aus (`/gast` leitet per 307 auf `/gast/`).

## Abweichung vom Issue-Text: Linkgültigkeit liegt in `core`
`core` darf von keinem Workspace-Crate abhängen, `Principal` und `GuestStore` brauchen aber `InviteLinkId` und `is_valid`. Entscheidung PO (Rückfrage in der Session): Kennung, `InviteLink`, `find_valid` und `is_valid` wanderten von `chronos-domain` nach `chronos_core::invite_links` (Ziele als `Uuid`); `chronos_domain::invite_links` reicht Kennung und Gültigkeit weiter und behält die Operationen und den typisierten `InviteLinkTarget` (#444). Ebenso die Namensregel: `chronos_core::person_name::validate_person_name(name, field)`, `domain` delegiert (`display_name`). Erzeugen und Widerrufen (#444) kommen nach `domain` und nutzen die Typen aus `core`.

## Termin-Zugang für Konten (#531)
Tabelle und Prüfung für Konten, die über einen Termin-Gastlink Antworten übernehmen: siehe [Termine](termine.md#termin-zugang-einer-person-531). Entstehen soll er nur in `guest.claim` (#463).

## Stolpersteine
- Tests mit Gästen, die Mitgliedschaften brauchen, müssen den Gast an einen gültigen Link binden (Hilfen in `teams.rs`, `team_list.rs`, `appointment_read.rs`, `message_list.rs`); eine rohe `membership`-Zeile ohne `guest`-Zeile zählt nicht.
- Team in Tests löschen heißt `deleted_at` **und** `deletion_group_id` setzen (CHECK `team_deletion_state`).
- Die volle `chronos`-Suite braucht lokal fast eine Stunde (819 Tests); gezielt mit `-E 'binary(...)'` laufen lassen und im Hintergrund starten.

## Gast-Zugriff in Operationen (#449)
- **Eine Regel:** `chronos_domain::appointments::may_access(db, principal, appointment)` in `appointments/access.rs`. Termin und Team müssen leben; dann Gast mit gültigem Termin-Link genau dieses Termins (`find_valid_by_id`, Ziel aus der Datenbank), oder `is_member` (Gast-Mitglied flach, nur mit gültigem Team-Link), oder Konto-Termin-Zugang (#531). Operationen prüfen nicht selbst.
- **Positivliste:** `appointment.get`, `appointment.list`, `team.list`, `response.set`, `response.summary`. Alle anderen Operationen lehnen Gäste mit `not_found` ab; der Test `every_operation_off_the_positive_list_refuses_guests` erzeugt Beispielparameter aus dem Schema. `message.list` stand auf `Scope::Public` und wurde `Authenticated`, bis Nachrichten für Gäste kommen (F-010).
- **Scopes:** get/list/set/summary `Scope::Participant`; `team.list` bleibt `Public` (die Abfrage nimmt nur den Aufrufer).
- **`appointment.list`:** Termin-Gast sieht nur seinen Termin (`list_rows` mit zusätzlicher Terminliste), Gast-Mitglied die Termine seines Teams, nicht die von Unter- oder Oberteam.
- **`response.summary`:** Gäste mit Antwort stehen mit `guest: true` in `accepted`/`declined`, nie in `open`.
- **Stolperstein:** Test-Gäste des Rahmens (`test_actor(Guest)`) haben keinen Link; für Zugriffstests Gäste über `GuestStore::join` und `resolve` erzeugen.
