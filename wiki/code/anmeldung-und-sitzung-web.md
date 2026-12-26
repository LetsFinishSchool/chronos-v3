---
title: Anmeldung, Abmeldung und Sitzung im Web-Prozess
type: code
description: "Endpunkte `/auth/login|callback|logout` und `/api/v1/session`, Cookies, Origin-Prüfung, Konfiguration und Testmodus."
sources:
  - issue:#158
  - issue:#160
  - issue:#162
  - issue:#224
  - issue:#307
  - issue:#320
  - issue:#382
  - issue:#448
  - docs/arc42/09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md
  - docs/req42/06-qualitaet/QA-007-sicherheit-und-datenschutz.md
  - crates/web/src/auth/
  - crates/web/src/api.rs
  - crates/web/src/instance.rs
  - crates/chronos/src/instance_config.rs
  - crates/chronos/src/auth_config.rs
  - crates/chronos/tests/auth_http.rs
  - https://openid.net/specs/openid-connect-backchannel-1_0.html
  - crates/core/src/session/keys.rs
confidence: hoch
last-verified: 2026-12-20
---

# Anmeldung, Abmeldung und Sitzung im Web-Prozess (#158, #160)

Verbindlich sind ADR-008 Abschnitt 1 und QA-007. Diese Seite ist die Landkarte des Codes. Speicher: [Sitzungs- und Kontospeicher](sitzungen-und-konten.md), Protokoll: [Identity-Adapter](identity-adapter.md), Operationsendpunkt: [HTTP-Endpunkt](http-endpunkt-operationen.md).

## Endpunkte (Rand des BFF, keine Operationen)
- `GET /auth/login?return_to=`: `begin_login`, Anmeldezustand verschlüsselt ins Cookie `__Host-chronos_login` (10 Minuten), 303 zum Identitätsdienst. `return_to` nur ein Pfad mit `/` am Anfang, nicht `//`; zusätzlich verboten: `\` und Steuerzeichen (Browser lesen `/\evil.example` als `//evil.example`). Sonst `/`.
- `GET /auth/callback`: prüft den Anmeldezustand (Cookie vorhanden, entschlüsselbar, nicht abgelaufen) und `state`, tauscht den Code, `SessionStore::sign_in` (Konto anlegen oder finden, Anzeigename aus `Login.display_name` vorbelegen, solange die Person keinen hat, Sitzung erzeugen; #307), setzt `__Host-chronos_session`, 303 nach `return_to`. Das Anmeldezustands-Cookie wird in **jedem** Ausgang gelöscht (ein Versuch).
- **Fehlerabbildung** (Ursache nur im Log): `/?login=denied` bei `error` im Callback und bei `IdentityError::Rejected` (Code verweigert); `/?login=failed` bei allem anderen (fremder oder fehlender `state`, fehlendes oder abgelaufenes Cookie, Dienst nicht erreichbar, ungültige Antwort, Datenbankfehler).
- `POST /auth/logout`: liest **vor** dem Beenden das ID-Token (`SessionStore::id_token`; kein Token gespeichert → ohne Hinweis; Lesefehler → ohne Hinweis und Warnung im Log), löscht die Sitzung (schlägt das fehl: Fehler 500, Cookie bleibt), löscht das Cookie, 303 zum End-Session-Endpunkt mit Rückkehr nach `/` und `id_token_hint` (#382: Keycloak beendet seine Sitzung dann ohne Zusatzklick; die Antwort trägt `no-store` und `Referrer-Policy: no-referrer`, weil das Token in der Adresse steht; Sitzungen ohne Token von vor #381 bestätigen weiter bei Keycloak). Ob Keycloak ein altes Token noch annimmt, ist auf staging zu prüfen (Heartbeat erneuert es). Ist der Dienst dort nicht erreichbar, geht es nach `/`. Ohne Sitzung gleicher Ablauf.
- `POST /auth/backchannel-logout` (#160, OIDC Back-Channel Logout 1.0): ruft **Keycloak** auf, nicht der Browser. Kein Cookie, **keine Origin-Prüfung** (Route steht in `auth::routes` bewusst außerhalb der `require_origin`-Schicht; das signierte Token ist der Nachweis). Körper `application/x-www-form-urlencoded` mit genau einem Feld `logout_token` (höchstens 16 KiB). `IdentityProvider::verify_logout_token` prüft; mit `sid` endet `end_by_oidc_session` (nur diese Sitzungen), nur mit `sub` `end_by_subject` (alle der Person); sind beide da, gilt `sid`. Antworten, alle mit `Cache-Control: no-store` und leerem Körper: 200 (auch für Unbekanntes, idempotent), 400 für alles Ungültige (falscher Inhaltstyp, Feld fehlt oder doppelt, Körper zu groß, Token ungültig), 500 bei Datenbankfehler und wenn der Identitätsdienst für die Schlüssel nicht erreichbar ist (`IdentityError::Unavailable`, Keycloak darf wiederholen). Die Ursache steht nur im Log, nie ein Token. Chronos wiederholt nichts; Sicherheitsnetz ist der Heartbeat ([Sitzungs-Heartbeat](session-heartbeat.md)).
- **Betreiber (#320):** Der Callback setzt `operator = login.roles.contains(Auth::operator_role)` und übergibt es an `sign_in`; der Name kommt aus `CHRONOS_OPERATOR_ROLE` (Standard `chronos-operator`, `Auth::with_operator_role`). Der Heartbeat zieht das Merkmal bei jeder Erneuerung mit `Refreshed::roles = Some` nach (`HeartbeatConfig::operator_role`, `Some(vec![])` entzieht), ohne ID-Token bleibt es. Sichtbarkeit regelt allein `Scope::Operator` (`not_found` für andere), `/session` verrät nichts.
- `GET /api/v1/session` → `{"authenticated": bool}`, immer 200 (Datenbankfehler: 500 im Fehlerformat). Zeigt nur die **Sitzung**, nie den Test-Principal.

## Instanzkennzeichnung (#224)
- `GET /api/v1/instance` → `{"label":"staging"}` oder `{"label":null}`, immer 200, **ohne Sitzung** und ohne Cookie (die Startseite Abgemeldeter fragt es ab), sonst nichts im Körper. Handgeschrieben wie `/session`, daher **nicht** in `schema.json` und nicht im erzeugten Client; ein `getInstance` im Frontend-Paket gehört zur Anzeige des Bands (eigener Task). Antwort trägt wie alles unter `/api` `no-store`; andere Methoden: `method_not_allowed` 405.
- **Konfiguration:** `CHRONOS_INSTANCE_LABEL`, optional, nur `staging` gültig; jeder andere Wert (auch leer oder `Staging`) und ein nicht-UTF-8-Wert ist ein Startfehler (Exit 1, Meldung `CHRONOS_INSTANCE_LABEL: unknown_instance_label value=…`). Gelesen in `chronos serve` (`instance_config::load`) direkt nach `CHRONOS_ENV`, vor der Datenbank. Typ `chronos_web::InstanceLabel`; `router(…, auth, instance)` und `serve(…, auth, instance, shutdown)` bekommen `Option<InstanceLabel>`.
- **Nicht `CHRONOS_ENV`:** Staging läuft als `production`; das Band darf den Test-Principal nie freischalten (CLI-Test `serve_with_instance_label_staging_reports_it_and_keeps_production_rules`). Der Worker liest die Variable nicht.
- **Helm:** [Image und Deployment](image-und-deployment.md).

## Cookies
`__Host-chronos_session` (Wert = `SessionToken`) und `__Host-chronos_login`; beide `Secure; HttpOnly; SameSite=Lax; Path=/`, kein `Domain`. Sitzungs-Cookie `Max-Age` 400 Tage: Über das Ende entscheidet der Server (30 Tage Leerlauf), das Cookie darf nie früher ablaufen. Der Anmeldezustand (`state`, `nonce`, PKCE-Verifier, Ziel, Ablaufzeit) ist JSON, verschlüsselt mit `SessionKeys::seal_text` (AES-256-GCM wie das Refresh-Token, Zweck `chronos-login-state` als zugehörige Daten, Format `nonce.chiffrat.kennung`, nur `A–Z a–z 0–9 - _ .`). Die Ablaufzeit steckt zusätzlich im Inhalt, `Max-Age` steuert nur der Client. Cookies werden von Hand gelesen und geschrieben (`auth/cookie.rs`), keine Cookie-Bibliothek.

## Principal-Quelle und Testmodus
Seit #448 prüft `api::principal` nach dem Sitzungs-Cookie das Gast-Cookie `__Host-chronos_guest` (Einzelheiten und Endpunkte `/guest/*`: [Gäste](gaeste.md)); ein ungültiges Sitzungs-Cookie allein ergibt weiter 401, mit gültigem Gast-Cookie gilt der Gast. Die Aussagen unten gelten für das Sitzungs-Cookie.

`api::principal`: Sitzungs-Cookie vorhanden → nur die Sitzung zählt; unbekannt, beendet oder abgelaufen ergibt dieselbe Antwort (401 `unauthenticated`), ein ungültiges Cookie fällt **nie** auf den Test-Principal zurück. Ohne Cookie gilt der Testmodus (`CHRONOS_ENV` ungleich Produktion), sonst 401. Alle Antworten unter `/api` und alle `/auth`-Antworten tragen `Cache-Control: no-store`; die Seitenregel in `lib.rs` überschreibt einen gesetzten Wert nicht mehr.

## CSRF
Middleware `require_origin` (gilt für die Browser-Routen, **nicht** für den Back-Channel-Logout): Jede Anfrage mit unsicherer Methode (nicht GET/HEAD/OPTIONS/TRACE) auf `/api/v1/…`, `/auth/…` und `/guest/…` muss `Origin` gleich der Herkunft von `CHRONOS_PUBLIC_URL` tragen, sonst 403 `invalid_origin` (Fehlerformat, vor allem anderen). **Ohne `Auth` (Testmodus ohne Konfiguration) gibt es keine Prüfung und keine `/auth`-Routen.**

## Konfiguration (`crates/chronos/src/auth_config.rs`)
`CHRONOS_PUBLIC_URL`, `CHRONOS_OIDC_ISSUER`, `CHRONOS_OIDC_CLIENT_ID`, `CHRONOS_OIDC_CLIENT_SECRET` (oder `…_FILE`, nur eines von beiden; ein Zeilenende am Ende fällt weg), `CHRONOS_SESSION_KEYS`, optional `CHRONOS_OPERATOR_ROLE` (Standard `chronos-operator`; leer oder mit Leer-/Steuerzeichen ist Exit 1, geprüft in `serve` und `worker` vor der Datenbank, auch ohne Anmeldekonfiguration). Format der Schlüssel: `kennung:base64,kennung2:base64`, je 32 Byte (`openssl rand -base64 32`), Kennung aus `A–Z a–z 0–9 - _`; der **erste** Eintrag ist der aktuelle (Rotation: neuen vorn eintragen, alten dahinter lassen). Produktion verlangt alles, sonst darf alles fehlen (dann keine Anmeldung); eine halbe Konfiguration ist Exit 1. Meldungen nennen nie einen Wert. Die Konfiguration wird vor der Datenbank geprüft. `OidcClient::new` fragt den Dienst nicht ab: Ein Ausfall beim Start hindert `serve` nicht. `serve` richtet seit #158 das Logging ein (JSON, stderr), vorher gab es dort keinen Subscriber.

## Aufbau
`chronos_web::router(frontend_dir, frame, Option<Auth>)` und `serve(…, auth, …)`. `Auth::new(public_url, OidcClient, SessionStore, SessionKeys)`, `with_clock` für Tests. `web` darf `sqlx` nicht nutzen (`deny.toml`), deshalb baut `chronos` den `SessionStore`; `SessionStore::sign_in` in `core` bündelt Konto und Sitzung. `IdentityProvider` ist nicht dyn-tauglich (`impl Future`), `Auth` nutzt daher den konkreten `OidcClient`.

## Tests
`crates/chronos/tests/auth_http.rs` (Betreiber: Test-Operation `auth_probe.operator_only` mit `Scope::Operator`, im Binary per `register_operation!`), (`#[sqlx::test]`, Mock-Dienst, Cookie-Behälter, geteilte Uhr), Unit-Tests in `crates/web/src/auth/`, `crates/chronos/src/auth_config.rs`, `core::session::keys`, `cli.rs` (Exit 1, Testmodus, echtes `serve` gegen den Mock). `chronos` bindet den Mock nur als Dev-Abhängigkeit (`test-support`).

## Stolpersteine
- **`serve` in Produktion braucht die Konfiguration.** Tests und `frontend/playwright.config.ts`, die `serve` ohne `CHRONOS_ENV` starten, bekommen Wegwerfwerte; mit Konfiguration verlangen POSTs einen `Origin` (die `cli.rs`-Hilfe sendet ihn).
- **Staging:** Das Helm-Chart setzt die Variablen seit #162 (Secret `chronos-oidc` von Hand, siehe [Image und Deployment](image-und-deployment.md)). Fehlt das Secret im Cluster, startet der Pod nicht und der Deploy (`--atomic`) rollt zurück.
- Der Test mit dem Anmeldezustands-Cookie prüft Ablauf mit der Uhr des `Auth`, der Mock prüft Token gegen die echte Zeit.
- `cargo deny check` verlangte `serde_json` ab 1.0.157 (RUSTSEC-2026-0649 und -0650, kein Code betroffen); `cargo update -p serde_json` hat es behoben, `Cargo.lock` ist die einzige Änderung.
- **Back-Channel-Logout in Tests:** Der Mock signiert Tokens (`logout_token_claims`, `sign`, `sign_with`); mehrere Sitzungen derselben Person entstehen mit `mock.set_user(sub, sid)` vor dem nächsten `sign_in`. Gegen echten Keycloak noch nicht geprüft (Logout-URL im Client: #139); Keycloak sendet `sid` und `sub` zusammen, dann gilt nur `sid`.
