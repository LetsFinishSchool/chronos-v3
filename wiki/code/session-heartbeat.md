---
title: Sitzungs-Heartbeat im Worker
type: code
description: "Heartbeat im Worker (`refresh_next`, `run_heartbeat`): Wartezeiten, Stopp mit Gnadenfrist, Alarm und Konfiguration."
sources:
  - issue:#159
  - issue:#162
  - docs/arc42/09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md
  - docs/arc42/05-bausteine/02-crate-zuschnitt.md
  - crates/worker/src/heartbeat.rs@835be13
  - crates/chronos/src/auth_config.rs
  - crates/chronos/src/heartbeat_config.rs@835be13
  - crates/chronos/tests/worker/heartbeat.rs@835be13
  - crates/chronos/tests/cli.rs@835be13
confidence: hoch
last-verified: 2026-12-10
---

# Sitzungs-Heartbeat im Worker

Verbindlich ist ADR-008 Abschnitt 1 („Heartbeat“, „Weicher Ausfall“, „Festgelegte Werte“). Diese Seite ist die Landkarte des Codes (Stand #159). Speicher: [Sitzungs- und Kontospeicher](sitzungen-und-konten.md), Protokoll: [Identity-Adapter](identity-adapter.md), Einbettung in den Prozess: [Worker und Outbox](worker-and-outbox.md).

## Bausteine (`crates/worker/src/heartbeat.rs`)
- **`refresh_next(store, identity, config, now, shutdown) -> Step`**: beansprucht die älteste fällige Sitzung (`claim_due_for_refresh`, `SKIP LOCKED`), ruft `IdentityProvider::refresh` und beendet den Anspruch. `Step`: `Idle`, `Renewed`, `Ended` (Dienst lehnt ab: `Rejected`/`Reused`), `Discarded` (Token nicht entschlüsselbar, kein Aufruf), `Retrying`, `Interrupted`.
- **`run_heartbeat(store, identity, clock, config, shutdown)`**: Schleife; nach einem Schritt sofort die nächste Sitzung, bei `Idle` oder Speicherfehler `poll_interval` warten (Stopp unterbricht das Warten).
- **`Clock`** (`SystemClock`): Die Uhr ist überall ein Parameter, Tests bewegen sie von Hand und warten nie.
- Der Worker kennt weder `sqlx` noch Keycloak-Details: nur `SessionStore` aus `core` und das Trait aus `adapters` (Kanten laut Kapitel 5).

## Verhalten
- **Erfolg:** rotiertes Token verschlüsselt speichern, `next_refresh_at = jetzt + 6 h`, `refresh_failed_since` löschen.
- **`Unavailable`** (auch Zeitüberschreitung der Hülle, `refresh_timeout` 30 s): Sitzung bleibt, `mark_failed(now, now + Wartezeit)`. Wartezeiten 5, 15, 30 Minuten, danach stündlich. **Kein Zähler in der Datenbank:** der Schritt folgt aus der Zeit seit `refresh_failed_since` (`HeartbeatConfig::retry_delay`; Versuche liegen bei 0, 5, 20, 50, 110 … Minuten, ein verspäteter Versuch bleibt auf dem richtigen Schritt). Ein Ausfall von Stunden wiederholt stündlich weiter, es gibt keinen eigenen „nächsten Zyklus“.
- **`Rejected`/`Reused`/unlesbares Token:** Sitzung wird gelöscht; `SessionStore::resolve` liefert danach `None` (im Web 401, Endpunkt #158).
- **Abgelaufen** (30 Tage Leerlauf): wird von `claim_due_for_refresh` nie beansprucht; die Zeile bleibt bis zur Bereinigung (#33).
- **Mehrere Worker:** Die Zeilensperre des Anspruchs genügt; der zweite Läufer sieht die Zeile nicht (Test mit 300 ms langsamem Refresh: eine Sitzung, zwei Läufer, genau ein Aufruf; zwei Sitzungen, zwei Läufer, beide werden erneuert, das fällt ohne `SKIP LOCKED` durch).
- **Stopp:** `shutdown` unterbricht das Warten sofort. Läuft gerade ein Refresh, bekommt er `shutdown_grace` (5 s), dann wird er verworfen und die Sitzung bleibt unverändert. Grund: Hat Keycloak das Token schon rotiert und wir speichern es nicht, wäre der nächste Versuch eine „Wiederverwendung“ und beendete die Sitzung. **Restrisiko:** bricht die Gnadenfrist ab, während Keycloak schon rotiert hat, geht genau diese Sitzung verloren. Dasselbe gilt, wenn `store_refreshed` nach erfolgreichem Aufruf an einem Datenbankfehler scheitert oder eine Antwort nach der Zeitüberschreitung schon rotiert hatte: Das nächste Mal kommt `Reused` und die Sitzung endet (bewusst nicht wiederholt, der Anspruch ist beim Speichern verbraucht).
- **Alarm:** `AlarmTracker` im Speicher des Prozesses, **nach der Uhr geprüft** (in jedem Durchlauf der Schleife, auch im Leerlauf), nicht nach einem Fehlschlag: Die Versuche einer Serie liegen bei 0, 5, 20, 50, 110 Minuten, keiner auf der vollen Stunde. `failing_since` beginnt beim ersten Fehlschlag nach dem letzten Erfolg; ab `alarm_after` (1 h) und danach höchstens alle `alarm_interval` (1 h) schreibt der Worker einen `error`-Eintrag mit `alarm = "oidc_heartbeat_failing"` (`ALARM_FIELD_VALUE`). Zurückgesetzt bei `Renewed` und `Ended`: Ein Dienst, der antwortet (auch mit Ablehnung), ist nicht ausgefallen. **Verfall:** Liegt der letzte Fehlschlag länger als `2 × late_retry_delay` zurück, sind die fehlschlagenden Sitzungen weg (abgemeldet, abgelaufen) und die Serie gilt als beendet; sonst erbte ein späterer Einzelfehler das Alter der alten Serie. Pro Worker-Instanz (mehrere Instanzen können je Stunde mehrere Einträge schreiben), nach Neustart beginnt die Stunde neu. Weiterleitung an den Betreiber ist nicht Teil von #159.
- **Logs ohne Tokens:** `Secret` zeigt sich redigiert, Meldungen nennen nur Grund und Wartezeit (Test im Prozess prüft, dass das Refresh-Token nicht im Log steht).

## Konfiguration
- **Zeiten** (`crates/chronos/src/heartbeat_config.rs`, nur `chronos worker`): `CHRONOS_HEARTBEAT_INTERVAL_SECS` (21600), `CHRONOS_HEARTBEAT_RETRY_SECS` (`300,900,1800`; leer heißt keine frühen Wiederholungen, nur `LATE_RETRY`), `CHRONOS_HEARTBEAT_LATE_RETRY_SECS` (3600). Poll-Takt, Zeitlimits, Alarm-Zeiten sind Standardwerte in `HeartbeatConfig`, nicht per Umgebung einstellbar. **Das Intervall wirkt nur auf Erneuerungen:** der erste Termin einer neuen Sitzung kommt aus der Konstante `REFRESH_INTERVAL` in `SessionStore::create` (#156); wer das Intervall senkt, sieht den ersten Heartbeat trotzdem nach 6 h. Das Helm-Chart setzt diese Variablen nicht; die Standardwerte gelten.
- **Identität und Schlüssel** liest der Worker mit demselben Code wie `serve` (`auth_config::load_identity`, siehe [Anmeldung im Web](anmeldung-und-sitzung-web.md)): `CHRONOS_OIDC_ISSUER`, `CHRONOS_OIDC_CLIENT_ID`, `CHRONOS_OIDC_CLIENT_SECRET` oder `_FILE` (Pflicht, der Client ist vertraulich) und `CHRONOS_SESSION_KEYS` im Format `kennung:base64,kennung:base64` (je 32 Byte, **der erste Eintrag ist der aktuelle**, `SessionKeys::from_spec`). Eine Variable `CHRONOS_SESSION_KEY_CURRENT` gibt es nicht. Die Public-URL braucht der Worker nicht; das Chart setzt sie seit #162 trotzdem, zusammen mit den übrigen Variablen (siehe [Image und Deployment](image-und-deployment.md)).
- **Ohne jede Identitätsvariable bleibt der Heartbeat aus** (Info-Log), in jeder Umgebung; anders als `serve` erzwingt `CHRONOS_ENV=production` hier nichts (sonst bräche jeder Worker ohne Identität ab, etwa lokal). Sobald eine gesetzt ist, ist die halbe Konfiguration ein Fehler (Exit 1, Meldungen nennen nur Variablennamen).

## Tests
- Unit (`heartbeat.rs`): Wartezeiten, Alarmfolge nach der Uhr, Verfall einer Serie.
- `crates/chronos/tests/worker/heartbeat.rs` (`#[sqlx::test]`, Mock aus `chronos-adapters` mit Feature `test-support` als Dev-Abhängigkeit von `chronos`): jeder Punkt aus „Fertig, wenn“, Schleife mit Log-Capture, Stopp bei hängendem Refresh (`Probe` bremst den Aufruf), Gnadenfrist.
- `tests/cli.rs`: echter Prozess gegen den Mock im Testprozess und eigene Test-Datenbank (Migrationsrolle als `DATABASE_URL_APP`), Erneuerung und SIGTERM mit Exit 0; halbe Konfiguration → Exit 1.

## Stolpersteine
- `sqlx` 0.9 verlangt `&'static str` für `query_scalar` (kein `format!`); in Tests zwei feste Abfragen.
- `Duration * u64` gibt es nicht (nur `u32`); Testhelfer `minutes(n)`.
- Der Mock-Fehler `Timeout` antwortet erst nach 30 s; der Client bricht nach `request_timeout` (Standard 5 s) ab. Tests, die den Stopp prüfen, setzen `request_timeout` hoch.
- Ein seriell abgearbeiteter Ausfall kostet je Sitzung bis zu `request_timeout`; bei sehr vielen Sitzungen dauert ein Durchgang entsprechend (bei den erwarteten Größen unkritisch, nicht gemessen).

## Betreiber-Merkmal bei der Erneuerung (#320)
`refresh_next` setzt bei `Refreshed::roles = Some` das Merkmal der Sitzung neu (`RefreshClaim::set_operator(roles.contains(HeartbeatConfig::operator_role))`, wirksam mit `store_refreshed`); `Some(vec![])` entzieht, ohne ID-Token (`None`) bleibt es. Rollenname: `CHRONOS_OPERATOR_ROLE`, siehe [Anmeldung im Web](anmeldung-und-sitzung-web.md).

## ID-Token bei der Erneuerung (#381)
`refresh_next` reicht `Refreshed::id_token` an `store_refreshed` weiter: mit Token wird das gespeicherte ersetzt, ohne bleibt es (und wird bei Schlüsselrotation neu verschlüsselt). Tests: `a_renewal_with_an_id_token_replaces_the_stored_one`, `a_renewal_without_an_id_token_keeps_the_stored_one` (der Mock bekommt per `tweak_id_token` eine fortlaufende `jti`, damit sich Token unterscheiden).
