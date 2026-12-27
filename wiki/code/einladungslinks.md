---
title: Einladungslinks (Tabelle, Token und Operationen)
type: code
description: "Tabelle `invite_link`, `InviteToken` (nur Hash gespeichert), Ablaufregeln und die Operationen für Termin-Gastlink und Team-Link."
sources:
  - issue:#443
  - issue:#444
  - issue:#453
  - issue:#463
  - crates/domain/src/invite_links/claim.rs
  - crates/chronos/tests/guest_claim.rs
  - crates/domain/src/invite_links/redeem.rs
  - crates/chronos/tests/team_link_redeem.rs
  - crates/chronos/migrations/20261224100000_invite_link.sql
  - crates/core/src/invite_token.rs
  - crates/core/src/invite_links.rs
  - crates/chronos/tests/invite_link_schema.rs
  - crates/chronos/tests/invite_link_token.rs
  - crates/domain/src/invite_links/create.rs
  - crates/domain/src/invite_links/list.rs
  - crates/domain/src/invite_links/revoke.rs
  - crates/chronos/tests/invite_link_operations.rs
  - docs/req42/05-modelle/M-002-berechtigungsmodell.md
confidence: hoch
last-verified: 2026-12-24
---

# Einladungslinks (Tabelle `invite_link`, `InviteToken`, Gültigkeit)

Grundlage (#443) und Operationen `invite_link.create|list|revoke` (#444); Team-Beitritt `team_link.preview|redeem` (#453), Gast-Zweig (#448) und Oberfläche (#446) folgen. Entscheidungen PO 2026-12-23/24 (Feature #49): zwei Linkarten, je Ziel mehrere gleichzeitig, nur als Hash gespeichert (der Link ist nur beim Erzeugen sichtbar). Seit #447 liegen Kennung, `InviteLink`, `find_valid` und `is_valid` in `chronos_core::invite_links` (Ziele dort als `Uuid`); `chronos_domain::invite_links` führt Erzeugen, Auflisten und Widerrufen und gibt Kennung und Gültigkeit von `core` weiter. Die Gast-Sitzung steht in [Gäste](gaeste.md).

- **Tabelle** `invite_link (id, kind, team_id, appointment_id, token_hash bytea UNIQUE, created_by → person, created_at, expires_at NULL, revoked_at NULL)`. Bedingungen: `invite_link_kind_known`, `invite_link_target` (genau ein Ziel passend zur Art), `invite_link_expiry` (Team-Link hat `expires_at`, Termin-Link nicht; Zusatz zum Issue), `invite_link_token_hash_length` (32 Byte). Teilindizes je Ziel. Ein CHECK verwirft nur `FALSE`, daher überall `IS NOT NULL`/`IS NULL`; Postgres meldet bei mehreren verletzten Bedingungen nur eine, Tests prüfen den Namen deshalb nur dort, wo genau eine verletzt ist.
- **Token** `chronos_core::invite_token::InviteToken`: `generate()` (256 Bit `getrandom`, URL-sicher ohne Padding), `from_fragment`, `hash()` (SHA-256, öffentlich, weil `chronos-domain` die Suche macht), `Debug` ohne Wert. Muster `session/token.rs`.
- **Gültigkeit** nur über `chronos_core::invite_links`: `find_valid(conn, &token)`, `is_valid(conn, id)` und die Varianten `find_valid_at`/`is_valid_at` mit frei gewählter Zeit (`None` = `now()` der Datenbank). Eine SQL-Abfrage für alle: nicht widerrufen **und** bei Team-Links `team.deleted_at IS NULL` und `expires_at > Zeitpunkt`, bei Termin-Links `appointment.deleted_at IS NULL`, `ends_at IS NOT NULL` und `ends_at + 30 Tage > Zeitpunkt`. Die Grenze selbst gilt nicht mehr (offen am Ende). Ein Verschieben des Termins verschiebt den Ablauf, weil er nicht gespeichert ist.
- **Stolpersteine:** 30 Tage werden als `720 hours` gerechnet, nicht als `interval '30 days'` (das rechnet in der Zeitzone der Sitzung und verschöbe die Grenze über eine Zeitumstellung). Tests mit festem „jetzt“ brauchen Team-Link-Ablauf im Jahr 2096 (`FAR_FUTURE`), sonst läuft er gegen das echte `now()` der Datenbank ab; mit einem zu großen Wert scheitert `time::from_micros` (`TimeOutOfRange`).
- **Sicherheitstest QA-007** (`invite_link_token.rs`): 10 000 Token paarweise verschieden, URL-sicher, mindestens 128 Bit, `Debug` verrät nichts, Spaltenliste der Tabelle ohne Klartextspalte und `row_to_json` ohne Token, gespeichert ist genau der SHA-256, falsche Token (zufällig, leer, verlängert, Großschreibung, Hash als Token) finden nichts, widerrufene, abgelaufene, zu gelöschtem Team/Termin gehörende und Fristen-Links finden nichts, Grenze Terminende + 30 Tage auf die Mikrosekunde, Verschieben des Termins verschiebt den Ablauf.

## Operationen (#444)

Alle `Scope::Authenticated`; Eingabe von `create` und `list` ist `{ team_id }` **oder** `{ appointment_id }` (beides oder nichts: `invalid_params`, bei HTTP 422).

- **Berechtigung** (`require_member` in `invite_links/mod.rs`): nur `ActorKind::Person` und Mitglied des Ziel-Teams (keine Vererbung zwischen Teams, #481). Ein Gast hat zwar eine `membership`-Zeile und würde von `is_member` durchgelassen, bekommt aber `not_found`, deshalb die ausdrückliche Prüfung der Akteur-Art. Nichtmitglied, Gast, Unbekanntes und Gelöschtes sehen dasselbe `not_found`; die Prüfung kommt vor den Fachregeln, damit ein Nichtmitglied keinen Fachfehler sieht.
- **`create`** sperrt das Team geteilt (`lock_member_team_shared`), dann den Termin `FOR SHARE` (Team vor Termin). Termin-Link nur für `meeting` und nicht abgesagt (`validation_error` an `appointment`, Grund `no_response`/`cancelled`). `expires_at` der Antwort: Team-Link jetzt + 720 Stunden, Termin-Link Terminende + 720 Stunden. `guests_only` = Team hat `parent_team_id`. Token nur in der Antwort; Verlauf (`invite_link.create`) und Ereignis (`invite_link.created`) tragen Art und Ziel.
- **`list`** ist lesend und darf deshalb nicht sperren: `require_member_read` nutzt `is_member` ohne Sperre (`lock_member_team_shared` scheitert in der Lese-Transaktion mit `read_only`). Zustand `revoked` vor `expired` vor `active`, höchstens 100, neueste zuerst, `created_by` ist `person.display_name` oder `null`.
- **`revoke`** setzt `revoked_at` nur, wenn es noch leer ist (`UPDATE … WHERE revoked_at IS NULL`); nur dann Verlauf `invite_link.revoke` und Ereignis `invite_link.revoked`, ein zweiter Aufruf ändert nichts. Auch bei gelöschtem Termin darf ein Mitglied widerrufen.
- **Verlauf** speichert keine Zustände (`history` hat nur Akteur, Aktion, Objekt, Korrelation, Bündel), `previous_state`/`new_state` einer `Change` landen nirgends in der Tabelle.
- **Tests** `invite_link_operations.rs`: Hash-Speicherung, Token nirgends außer in der Antwort (Suche über `history`, `outbox`, `invite_link`, Liste), `not_found`-Gleichheit, Fristen, Liste, Idempotenz, Schema-Snapshot, HTTP. Gelöschte Ziele im Test über `team.delete` und `appointment.delete` herstellen; ein direktes `deleted_at` verletzt `team_deletion_state`.

## Team-Beitritt mit Konto (#453)

`invite_links/redeem.rs`, Tests `team_link_redeem.rs`.

- **`team_link.preview`** (`Scope::Public`, lesend): `{ token }` → `{ team_name, guests_only }`. Unbekannt, widerrufen, abgelaufen, Termin-Link, gelöschtes Team: immer dasselbe `not_found`.
- **`team_link.redeem`** (`Scope::Authenticated`): nur `ActorKind::Person` (Gast: `not_found`). Ablauf: `find_valid` → Team-Link? → Team `FOR SHARE` (wie `team.create`; fehlt die Zeile, weil gelöscht: `not_found`) → Unter-Team: `validation_error` Feld `token`, Grund `guests_only` (auch für Mitglieder, vor der Mitgliedschaftsprüfung) → `is_member` (nur eigene Zeile im Team, keine Vererbung seit #481; wer nur in einem Unter-Team ist, tritt dem Wurzel-Team bei) → sonst `add_member`. Ausgabe `{ team_id, joined }`.
- **Verlauf/Ereignis nur beim ersten Beitritt:** Aktion `team.member_add`, Objekt `team`, Ereignis `team.member_added` mit `team_id`, `person_id`, `via: "link"`, `link_id` (Task #462 plant daraus die Benachrichtigung).
- **Teststolpern:** Zum Erzeugen eines Unter-Team-Links muss der Ersteller im Unter-Team selbst Mitglied sein (Mitgliedschaft im Oberteam genügt nicht, es gibt keine Vererbung). `outbox` hat die Spalte `event`, nicht `name`. Nebenläufigkeitstest wie bei `team.delete` (`person`-Zeile `FOR UPDATE` festhalten).
- **Festlegungen in `docs/` (seit #532):** Zugangsarten, Link-Token als Hash, Gastdaten und Anonymisierung, Konto nach `guest.claim` stehen in [K-002](../../docs/arc42/08-konzepte/K-002-berechtigung-und-zugang.md); letztes Mitglied, Mitgliederliste und Hinzufügen zu Unter-Teams in [M-002](../../docs/req42/05-modelle/M-002-berechtigungen.md); Empfänger der Team- und Termin-Ereignisse einschließlich Gästen in [M-004](../../docs/req42/05-modelle/M-004-benachrichtigungsmatrix.md). Folgearbeit am Code (nicht Teil von #532): Anonymisierung der Gastdaten, Konto-Zugang nur zum Termin nach `guest.claim`, Empfänger für Gäste im Planer.

## `guest.claim` (#463)
- **`guest.claim`** (`Scope::Authenticated`, schreibend, `crates/domain/src/invite_links/claim.rs`): Parameter `return_token` **oder** `link_token` (genau eines, sonst `validation_error` Feld `token`, Grund `exactly_one`). Ausgabe `{ team_id, appointment_id, responses_taken_over, responses_dropped }` (nicht zutreffendes Ziel `null`).
- **Ablauf:** Rückkehr-Token → Zeile `guest` `FOR UPDATE` (zwei gleichzeitige Übernahmen: nur eine findet die Zeile) → Link muss gelten, sonst `not_found` (falsch, verbraucht, widerrufen, abgelaufen: nicht unterscheidbar). Dann je Linkart: Team-Link = `join_root_team` (gemeinsam mit `team_link.redeem`, Unter-Team: `guests_only` am Feld `return_token`/`link_token`), Termin-Gastlink = Team `FOR SHARE`, Linkprüfung erneut, `grant_appointment_access` (#531). Danach Antworten: `INSERT … ON CONFLICT DO NOTHING` ins Konto, Gast-Zeilen löschen (Konto gewinnt den Konflikt).
- **Auflösen der Gast-Identität:** `guest`-Zeile (Cookie- und Rückkehr-Hash) und Mitgliedschaften der Gast-Person gelöscht, Push-Abos und offene E-Mail-Bestätigungen gelöscht, `person.display_name`/`notify_email` leer. Die Person bleibt als Akteur im Verlauf. Nachrichten (`message.author_id`) werden noch nicht übertragen.
- **Verlauf/Ereignis:** Aktion `guest.claim`, Objekt `invite_link` (Kennung des Links), Ereignis `guest.claimed` mit Person, Link, Team, Termin.
- **Stolperstein:** Gäste als Aufrufer bekommen `not_found` (Scope `Authenticated`). Beim Kompilieren der `query!`-Makros braucht der Build `DATABASE_URL` mit migrierter Datenbank, sonst folgen viele Folgefehler (`!`-Typ).
