---
title: Sitzungs- und Kontospeicher
type: code
sources:
  - issue:#307
  - issue:#320
  - issue:#381
  - issue:#158
  - issue:#156
  - docs/arc42/09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md
  - crates/core/src/session/
  - crates/core/src/accounts.rs
  - crates/chronos/migrations/20261204020000_session.sql
  - crates/chronos/tests/sessions.rs
confidence: hoch
last-verified: 2026-12-23
---

# Sitzungs- und Kontospeicher

Verbindlich ist ADR-008 Abschnitt 1. Diese Seite ist die Landkarte des Codes in `crates/core` (Stand #156). OIDC-Protokoll (#157), Cookie und Endpunkte (#158, siehe [Anmeldung im Web](anmeldung-und-sitzung-web.md)) und der Heartbeat-Ablauf (#159, siehe [Sitzungs-Heartbeat](session-heartbeat.md)) bauen darauf auf.

## Bausteine
- **`accounts::find_or_create_by_subject(conn, sub, display_name: Option<&str>) -> PersonId`**: legt beim ersten Login eine Person (`kind = 'person'`) mit dem Namen an. `INSERT … ON CONFLICT (oidc_subject) DO NOTHING RETURNING id`; bei Konflikt und vorhandenem Namen aus Keycloak `UPDATE person SET display_name = $2 WHERE oidc_subject = $1 AND display_name IS NULL`, dann `SELECT`. Ein gesetzter Name wird nie überschrieben, ein `NULL`-Bestandskonto bekommt ihn beim nächsten Login (#307). Spalte `person.display_name` (nullable, ohne `CHECK`, Migration `20261218010000_person_display_name.sql`); Lesen und Ändern folgen mit #308.
- **`session::SessionStore`** (Pool plus `SessionKeys`): `create`, `resolve`, `end`, `end_by_oidc_session`, `end_by_subject`, `delete_expired`, `claim_due_for_refresh`. **Jede Methode bekommt die Uhr als `SystemTime`**, Tests warten nie.
- **`SessionStore::sign_in(sub, display_name, operator, sid, refresh, now)`** (#158, Name seit #307, `operator` seit #320): `find_or_create_by_subject` plus Anlegen der Sitzung mit dem Betreiber-Merkmal. `create` (ohne Merkmal, für Tests und Bestehendes) legt immer `operator = false` an.
- **Betreiber-Merkmal (#320):** Spalte `session.operator boolean NOT NULL DEFAULT false` (Migration `20261219000000_session_operator.sql`) gehört zur **Sitzung**, nicht zur Person. `resolve` liest sie und baut `Principal::operator(id)` statt `Principal::person(id)`. `RefreshClaim::set_operator(bool)` schreibt in der Transaktion des Anspruchs und wirkt mit `store_refreshed`; ein verworfener Anspruch lässt das Merkmal unverändert. Rollenname-Standard `DEFAULT_OPERATOR_ROLE = "chronos-operator"`.
- **`SessionToken`**: 256 Bit aus `getrandom`, base64url ohne Auffüllung; `Debug` zeigt den Wert nicht. In der Datenbank steht nur `SHA-256` des Strings. Aus dem Cookie wird es mit `from_cookie_value` gebaut.
- **`SessionKeys`**: Kennung → 32 Byte plus aktuelle Kennung; `Debug` zeigt nur Kennungen. `SessionKeys::from_spec` liest das Umgebungsformat, `seal_text`/`open_text` verschlüsseln Cookie-Werte (#158).
- **`RefreshClaim`**: hält eine Transaktion mit `FOR UPDATE SKIP LOCKED`. Verwerfen (Drop) gibt die Zeile unverändert frei.
- **Tabellen** (Migration `20261204020000_session.sql`): `person.oidc_subject` (`UNIQUE`, nullable) und `session`. `session.person_id` löscht mit der Person (`ON DELETE CASCADE`).

## ID-Token (#381)
- Spalten `session.id_token_ciphertext`/`id_token_nonce` (nullable, `CHECK`: beide gesetzt oder beide `NULL`, Nonce 12 Byte; Migration `20261223120000_session_id_token.sql`). Gleicher Schlüssel (`key_id`) und gleiche zugehörige Daten (Token-Hash) wie das Refresh-Token; Bestandssitzungen behalten `NULL`.
- `create` und `sign_in` nehmen `id_token: Option<&str>` (nach `refresh_token`); `SessionStore::id_token(&SessionToken) -> Option<String>` entschlüsselt (`None` bei `NULL` oder unbekannter Sitzung, Chiffrat einer anderen Sitzung ist ein Fehler); `RefreshClaim::id_token()` für den Anspruch.
- `store_refreshed(refresh, id_token: Option<&str>, next)`: `Some` ersetzt das Token. `None` behält es, **verschlüsselt es aber mit dem aktuellen Schlüssel neu**, weil beide Chiffrate eine `key_id` teilen; ist das alte nicht lesbar, entfällt es (das rotierte Refresh-Token geht nicht verloren).
- Stolperstein: `CHECK (a IS NULL AND b IS NULL) OR (a IS NOT NULL AND octet_length(b) = 12)` lässt `a` ohne `b` durch, denn `octet_length(NULL) = 12` ist `NULL`, nicht falsch. `id_token_nonce IS NOT NULL` ausdrücklich prüfen.
- Der Logout nutzt das Token noch nicht (Folgeticket).

## Entscheidungen im Detail
- **Verschlüsselung:** AES-256-GCM (`aes-gcm` 0.11), 12-Byte-Nonce aus dem Betriebssystem je Verschlüsselung. Als zugehörige Daten dient der Token-Hash, ein Chiffrat lässt sich also nicht in eine andere Sitzung kopieren (Test `ciphertext_copied_to_another_session_is_rejected`). `key_id` je Zeile; `store_refreshed` verschlüsselt mit dem aktuellen Schlüssel neu, so wandern Zeilen bei Rotation von selbst.
- **Gleitende Sitzung:** abgelaufen ist `last_seen_at <= now − 30 Tage`; `last_seen_at` wird höchstens stündlich fortgeschrieben (`UPDATE … WHERE last_seen_at < jetzt`, damit eine spät eintreffende Anfrage den Wert nicht zurücksetzt).
- **Zeit ohne Zeitbibliothek:** `sqlx` hat hier keinen `chrono`/`time`-Typ aktiviert (ADR-012: `chrono` nur an den Rändern, Ausnahme in `deny.toml` offen) und kann `SystemTime` nicht binden. Zeitgrundlage für Termine: [Zeit](zeit.md) (die kurze SQL-Form hier ist ab Jahr 2255 ungenau, für Sitzungen unkritisch). Zeitpunkte gehen als Mikrosekunden seit der Epoche (`i64`) und werden in SQL mit `'epoch'::timestamptz + $n * interval '1 microsecond'` zurückgerechnet (exakt, anders als `to_timestamp(double)`).
- **`resolve`** liefert nur Principals der Art Person (Join auf `person.kind`); `Principal::person` bleibt `pub(crate)`, der `compile_fail`-Doctest ist grün.
- **Abweichung vom Ticket:** `RefreshClaim::mark_failed(now, next_refresh_at)` nimmt den Zeitpunkt des nächsten Versuchs entgegen. Mit der Signatur `mark_failed(now)` wäre die Sitzung sofort wieder fällig und der Heartbeat liefe in eine Schleife. Abstände (5, 15, 30 Minuten, danach stündlich, ADR-008) legt der Heartbeat fest (#159).
- **Entschlüsselungsfehler im Anspruch:** `refresh_token()` ist eine Methode, kein Teil von `claim_due_for_refresh`, damit der Heartbeat eine unlesbare Sitzung mit `end()` beenden kann und sie die Warteschlange nicht blockiert.
- Abfragen sind `sqlx::query` mit Literalen, keine `query!`-Makros: kein neuer Eintrag in `.sqlx`.

## Tests
`crates/chronos/tests/sessions.rs`, `accounts.rs`, `session_schema.rs` (`#[sqlx::test]`), Krypto und Token als Unit-Tests in `crates/core/src/session/`. Gezielt: `cargo nextest run -p chronos --test sessions`.

## Stolpersteine
- **Migrations-Zeitstempel parallel arbeitender Zweige:** Zwei Zweige mit gleicher Version machen `main` rot (#404: `session_id_token` wurde nach `20261223120000` verschoben); vor dem Merge `ls crates/chronos/migrations | cut -c1-14 | sort | uniq -d` prüfen. Ein geteilter lokaler Postgres, den ein anderer Worktree schon migriert hat, bricht `chronos migrate` mit „previously applied but has been modified“ (gleiche Version, anderer Inhalt) oder wegen fremder Versionen. Eigenen Container starten (`docker run … -p 127.0.0.1:54337:5432 -v tools/db/init-roles.sql:/docker-entrypoint-initdb.d/10-init-roles.sql:ro postgres:19`) und `DATABASE_URL`/`DATABASE_URL_APP` darauf richten. Mehrere `#[sqlx::test]`-Läufe gegen dieselbe Instanz stören sich außerdem („database is being accessed by other users“).
- **Datenschutz (QA-007):** Der Anzeigename steht in keinem Log; Fehlertexte des Kerns enthalten gebundene Werte nicht.
- **`aes-gcm` 0.11:** `Nonce` ist `Array<u8, U12>` (ohne Turbofish nutzen, `Nonce::<Aes256Gcm>` ist falsch), `Key::from_slice` ist veraltet (`&(*key).into()`).
- **Rootless Docker (Port nicht erreichbar):** Ersatz wie in `code/datenbank-und-migrationen.md`: Postgres-Container mit gemountetem Socket-Verzeichnis (`/tmp/c156pg`) und `?host=`-URL; Migration vor dem ersten Bauen mit `sqlx migrate run --source crates/chronos/migrations`, weil `db.rs` ein `query_scalar!` enthält.
- **Sperrdauer des Anspruchs:** `RefreshClaim` hält Zeilensperre und Pool-Verbindung über den ganzen Keycloak-Aufruf. In der Zeit warten `resolve` (stündliches Schreiben), `end`, `end_by_*` auf dieselbe Sitzung. Der HTTP-Aufruf braucht ein Zeitlimit (der Heartbeat setzt `refresh_timeout`), der Pool genug Verbindungen.
