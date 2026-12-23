---
title: Zustellziele (E-Mail-Adresse und Push-Abos)
type: code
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
confidence: hoch
last-verified: 2026-12-23
---

# Zustellziele einer Person (#328)

Gegenstück zur [Zustellung](zustellung.md) (Tabelle `notification`, #315): dort steht, was zugestellt wird, hier, wohin.

Wohin Benachrichtigungen gehen: eine E-Mail-Adresse und beliebig viele Push-Abos je Person. Bestätigungsmail und -token (#329), Oberfläche (#331) und das Versenden gehören nicht hierher.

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
