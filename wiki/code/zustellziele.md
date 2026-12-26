---
title: Zustellziele (E-Mail-Adresse und Push-Abos)
type: code
description: "E-Mail-Adresse und Push-Abos je Person: Modul `notification_targets` und die Operationen `person.*email` und `push_subscription.*`."
sources:
  - issue:#328
  - issue:#383
  - crates/chronos/migrations/20261218130000_notification_targets.sql
  - crates/domain/src/notification_targets/mod.rs
  - crates/domain/src/notification_targets/email.rs
  - crates/domain/src/notification_targets/push.rs
  - crates/domain/src/notification_targets/targets.rs
  - crates/chronos/tests/notification_targets_schema.rs
  - crates/chronos/tests/person_email.rs
  - crates/chronos/tests/push_subscription.rs
  - crates/chronos/src/instance_config.rs
  - docs/arc42/08-konzepte/K-002-berechtigung-und-zugang.md
  - issue:#329
  - crates/domain/src/notification_targets/confirmation.rs
  - crates/domain/src/notification_targets/confirmation_mail.rs
  - crates/chronos/migrations/20261223000002_email_confirmation.sql
  - crates/chronos/tests/email_confirmation.rs
  - crates/chronos/tests/worker/email_confirmation.rs
  - issue:#522
  - crates/domain/src/notification_targets/guest.rs
  - crates/chronos/tests/guest_notification_targets.rs
confidence: hoch
last-verified: 2026-12-25
---

# Zustellziele einer Person (#328)

Gegenstück zur [Zustellung](zustellung.md) (Tabelle `notification`, #315): dort steht, was zugestellt wird, hier, wohin.

Wohin Benachrichtigungen gehen: eine E-Mail-Adresse und beliebig viele Push-Abos je Person. Oberfläche (#331) und das Versenden gehören nicht hierher.

- **Modul:** neues `chronos_domain::notification_targets` statt `teams` oder Konto-Code. Nicht `notifications`: Das belegt #315 (`notifications.rs`, Tabelle `notification`). Dateien `email.rs`, `push.rs`, `targets.rs`.
- **Migration:** `person.notify_email`, `notify_email_confirmed_at` (beide `NULL` erlaubt), `person_notify_email_length` (1 bis 254 Zeichen), `person_notify_email_confirmed_needs_address` (CHECK verwirft nur `FALSE`, daher `… IS NULL OR notify_email IS NOT NULL`). Tabelle `push_subscription (id, person, endpoint UNIQUE + CHECK https, p256dh, auth, user_agent, created_at, last_used_at)`. Die Grenze von 10 Abos steht nur im Code.
- **Scope:** alle Operationen außer `remove_expired` sind `Authenticated` und wirken auf die aufrufende Person (keine Person-Kennung als Parameter); Gäste und Regel bekommen `not_found`.
- **`person.set_email`:** Prüfung `validate_email` (getrimmt; `empty`, `too_long` mit `max`, `invalid`; genau ein `@` mit nicht leerem Text davor und danach, das ist strenger als das Ticket). Setzt die Bestätigung **immer** zurück, auch bei gleicher Adresse. Ereignis `person.email_changed` mit nur `{ id }`: Verbraucher (#329) liest die Adresse aus `person`. Verlauf: `new_state` nur `{ "changed": ["email"] }`, ohnehin speichert `history` keine Zustände (K-004).
- **`person.clear_email`:** idempotent, ohne Adresse weder Verlauf noch Ereignis, **kein** Ereignis auch mit Adresse (das Ticket nennt keines; #329 muss offene Token zur gelöschten Adresse selbst ungültig machen).
- **`person.notification_targets`** (lesend) und die Ausgabe von `set_email`/`clear_email`: `{ email, email_confirmed, push_count }`.
- **`push_subscription.add`:** `endpoint` (https, höchstens 2048 Zeichen), `p256dh`, `auth` (nicht leer, höchstens 256), `user_agent` (optional, auf 255 Zeichen gekürzt). Ablauf: **`SELECT … FOR UPDATE` auf die Personenzeile** serialisiert gleichzeitige Aufrufe derselben Person (sonst überschreiten zwei parallele `add` die Grenze), bekannter Endpunkt zählt nicht zur Grenze, dann `INSERT … ON CONFLICT (endpoint) DO UPDATE … WHERE person = EXCLUDED.person RETURNING id`. Keine Zeile zurück heißt: Endpunkt gehört einer anderen Person, `validation_error` Feld `endpoint`, Grund `taken`. Weitere Gründe: `not_https`, `empty`, `too_long`, `limit_reached` (mit `max`). Ausgabe `{ id }`.
- **`push_subscription.remove`:** nur eigene; fremd und unbekannt sind beide `not_found`. **`push_subscription.list`:** `id`, `user_agent`, `created_at` (RFC 3339 UTC), ohne Endpunkt und Schlüssel. **`push_subscription.remove_expired`:** `Scope::Rule`, über HTTP nie ausführbar (404 mit Test-Principal), unbekannte Kennung ist kein Fehler (Worker und Zustellung können sich überholen).
- **`push_subscription.find`** (#383): Eingabe `{ endpoint }` (gleiche Prüfung wie `add`, Fehler `validation_error` am Feld `endpoint`), Ausgabe `{ id }` oder `{ id: null }`. Unbekannter und fremder Endpunkt geben dieselbe Antwort (kein Hinweis auf fremde Abos). Lesend, `Authenticated`, ohne Verlauf. Zweck: Das Gerät kennt nur den Endpunkt (`pushManager.getSubscription()`) und braucht die Abo-ID für „Gerät entfernen“ (#331); der Endpunkt bleibt so aus `list` heraus (geheime URL, bewusste Entscheidung des PO).
- **Verlauf:** Aktionen `person.set_email`, `person.clear_email`, `push_subscription.add|remove|remove_expired` (`find` schreibt nichts); Tests suchen den gesamten Verlauf und die Outbox nach Adresse, Endpunkt und Schlüsseln ab.
- **VAPID-Schlüssel:** `GET /api/v1/instance` liefert `vapidPublicKey` nur, wenn `CHRONOS_VAPID_PUBLIC_KEY` im Web-Prozess gesetzt ist (leer zählt als nicht gesetzt, kein base64url ist ein Startfehler). `chronos_web::router`/`serve` nehmen dafür eine `Instance { label, vapid_public_key }` statt `Option<InstanceLabel>`. Helm: `push.publicKey`, Variable nur bei gesetztem Wert, nur im Web-Pod.
- **Tests:** `notification_targets_schema.rs`, `person_email.rs`, `push_subscription.rs` (inklusive 14 gleichzeitiger `add` mit genau 10 Erfolgen), `auth_http.rs`/`cli.rs`/Web-Unit-Tests für den Endpunkt.
- **Stolperstein lokale Datenbank:** `cargo run -- migrate` kompiliert die `query!`-Makros gegen die noch leere Datenbank und scheitert. Mit neuer Datenbank erst `cargo sqlx migrate run --source crates/chronos/migrations`, danach `cargo sqlx prepare`. Ein eigener Postgres-Container auf anderem Port (`docker run … -p 127.0.0.1:54428:5432`, Rollen aus `tools/db/init-roles.sql`) hilft, wenn der gemeinsame Server auf 54329 abstürzt.

## Bestätigung der Adresse (#329)
- **Tabelle `email_confirmation`** (Migration `20261223000002`): `id`, `person`, `email` (die Adresse zur Anfrage), `token_hash` (SHA-256, UNIQUE), `expires_at` (24 h), `used_at`, `created_at`. Das Token (32 Zufallsbytes, base64url) steht nie im Klartext in der Tabelle, in `history` oder im Log.
- **`person.request_email_confirmation`** (`Authenticated`, wirkt auf die Anruferin): ohne Adresse `validation_error`/`missing`, bestätigt `already_confirmed`, mehr als 5 ungenutzte Bestätigungen in der letzten Stunde `rate_limited` (Feld `email`, `max`). Sperre `FOR UPDATE` auf der Personenzeile serialisiert parallele Anfragen. **`person.set_email` ruft denselben Code in derselben Transaktion** (Abweichung vom Ticket, das den Weg über `person.email_changed` nennt: so entsteht kein Verbraucher mehr und kein Fenster ohne Bestätigung). Folge: Eine Adresse setzen kann ebenfalls `rate_limited` scheitern, dann bleibt die alte Adresse.
- **`person.confirm_email`** (`token`): fremdes oder unbekanntes Token `not_found` (kein Unterschied sichtbar, das Token wird nicht verbraucht); `used`, `expired`, `address_changed` (Adresse seit der Anfrage geändert oder entfernt) als `validation_error` mit Feld `token`.
- **Token nur bis zum Versand:** Das Ereignis `person.email_confirmation_requested` trägt `secret_token`. Neue Konvention in `core::outbox`: Payload-Felder mit Präfix `secret_` (`SECRET_PAYLOAD_PREFIX`) entfernt der Rahmen beim Markieren als verarbeitet. Das **Entfernen im Planer ginge nicht** (der Worker hält `FOR NO KEY UPDATE` auf der Zeile, ein `UPDATE` aus `notification.plan` auf anderer Verbindung hängt). Der Planer legt den Link (`params.url` = `/profil/email-bestaetigen#token=…`) in `notification.params`; `notification.settle` (nicht bei `retry`) und `notification.recover` entfernen `url` aus den Parametern, sobald die Zeile endgültig ist. Zeilen, die nie versandt werden (`skipped`), bekommen den Link gar nicht.
- **`ChannelPolicy::UnconfirmedEmail`** am `Planner` (Konstante `POLICY`, Vorgabe `Targets`): nur E-Mail an die unbestätigte Adresse, kein Push, kein Rückfall. `notification.claim` liefert für diese Art die Adresse nur, solange die Bestätigung offen ist und noch zur aktuellen Adresse passt; sonst `skipped`/`no_target`.
- **Texte und Link:** `notification-person-email-confirmation-requested-title|body` in `i18n/{de,en}/notifications.ftl`. Der Renderer bekommt mit `with_public_url` (Worker: `CHRONOS_PUBLIC_URL`, im Helm-Chart schon gesetzt) das Argument `public_url`; der Text setzt `{ $public_url }{ $url }` zusammen. Ohne die Variable enthielte die Mail einen relativen Link.
- **Tests:** `tests/email_confirmation.rs` (Operationen, Rate-Limit, Token), `tests/worker/email_confirmation.rs` (Ende zu Ende mit Test-Kanal, nichts anderes an die unbestätigte Adresse, Token nur bis zum Versand, Fehlversand, Adresse vor Versand geändert).
- **Stolperstein:** Ein zweiter, noch gültiger Link bleibt nach der Bestätigung durch den ersten gültig, solange die Adresse gleich ist.

## Gast-Operationen (#522)
- **`guest.set_email`, `guest.clear_email`, `guest.push_subscription_add`, `guest.push_subscription_remove`** (`notification_targets/guest.rs`), `Scope::Participant`. Gleiche Parameter und Ausgaben wie die Konto-Operationen; die Logik liegt geteilt in `email::set|clear` und `push::add|remove` (der Verlaufsname wird übergeben: `guest.*`).
- **Gast-Prüfung `guest(ctx)`:** Kind `Guest` **und** Link am Principal **und** `guest`-Zeile zu diesem Link **und** `invite_links::is_valid`. Alles andere (Person, Betreiber, Regel, Test-Gast ohne Link, abgelaufener/widerrufener Link, anonymisierter Gast) ist `not_found`. Tests brauchen deshalb Gäste aus `GuestStore::join`+`resolve`, nicht `Frame::test_actor(Guest)`.
- Die Konto-Operationen (`person.*`, `push_subscription.*`) lehnen Gäste weiter ab (`not_found`); die Gast-Operationen lehnen Personen ab.
- Adresse unbestätigt bis zur Bestätigung; `guest.set_email` fordert die Bestätigungsmail an (wie `person.set_email`). **Offene Lücke:** `person.confirm_email` ist `Authenticated`, ein Gast kann den Link der Mail also noch nicht einlösen. Kein Task der Story #502 deckt das ab; Rückfrage an den PO.
- Verlauf: Akteur ist die Gast-Person (`history.actor`), Aktionen `guest.set_email|clear_email|push_subscription_add|push_subscription_remove`; Adresse und Schlüssel stehen nie darin.
- Tests: `crates/chronos/tests/guest_notification_targets.rs` (12).
