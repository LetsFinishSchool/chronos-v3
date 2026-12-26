---
title: Identity-Adapter (OIDC-Client und Mock)
type: code
description: "OIDC-Client (ring + reqwest) und Mock-Dienst `test-support`: Fehlerabbildung, Rollen aus dem ID-Token und Stolpersteine."
sources:
  - issue:#307
  - issue:#157
  - issue:#319
  - issue:#381
  - issue:#382
  - docs/arc42/09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md
  - docs/arc42/05-bausteine/02-crate-zuschnitt.md
  - crates/adapters/src/identity/
confidence: mittel
last-verified: 2026-12-23
---

# Identity-Adapter (OIDC-Client und Mock)

Modul `chronos_adapters::identity`, Trait `IdentityProvider` (`begin_login`, `complete_login`, `refresh`, `verify_logout_token`, `end_session_url`), Implementierung `OidcClient`. Genutzt später von #156/#158/#159/#160.

**`end_session_url(uri, id_token_hint: Option<&str>)` (#382):** bei `Some` hängt der Client `id_token_hint` an, sonst unverändert (Keycloak fragt dann nach). Die Adresse enthält das Token; sie darf nicht geloggt werden.

**Bibliotheksentscheidung (#157):** eigener schmaler Client auf `reqwest` (Feature `rustls-no-provider`) und `ring`, kein `openidconnect`/`jsonwebtoken`. Gründe: `openidconnect` zieht `rsa` (RUSTSEC-2023-0071, vgl. [sqlx und rsa](../concepts/sqlx-und-rsa-advisory.md)) und `oauth2`; `jsonwebtoken` 12 braucht `aws_lc_rs` (C-Build) oder `rust_crypto` (ebenfalls `rsa`). Der Client prüft nur RS256 und ES256, der Algorithmus kommt aus dem Schlüssel (`alg: none` und Schlüsselverwechslung scheitern). `cargo deny check` bleibt grün, kein `aws-lc`, kein OpenSSL.

**Stolpersteine**
- `reqwest` mit `rustls-no-provider` braucht einen eigenen TLS-Stack: `rustls::ClientConfig` mit ring-Provider und `webpki-roots` über `use_preconfigured_tls` (`http_client` in `client.rs`). Jeder `reqwest::Client` im Crate muss so gebaut werden, sonst Panik „No rustls crypto provider“.
- Nur `webpki-roots`, keine Systemzertifikate: ein Keycloak mit interner CA ist nicht erreichbar (Betrieb, #139, ggf. konfigurierbar machen).
- `complete_login` hat zusätzlich `redirect_uri` (Keycloak vergleicht sie beim Code-Tausch); `code_from_callback(query, state)` prüft `state` und `error` im Callback (Abweichung vom Ticketvorschlag).
- JWKS-Neuladen bei unbekannter `kid` höchstens einmal je `jwks_refresh_cooldown` (Standard 30 s, auch Fehlversuche zählen, wegen des unauthentifizierten Back-Channel-Endpunkts #160); der Mock setzt 0. Eine Rotation kurz nach einem Abruf wird daher bis zum Ablauf abgelehnt.
- Fehlerabbildung beim Refresh: nur `invalid_grant` ist `Rejected`/`Reused`, alles andere (auch `invalid_client`, 429) ist `Unavailable`, damit keine Sitzung wegen Konfigurationsfehlern endet. „Reused“ wird am Text der Fehlerbeschreibung („reuse“, „already used“) erkannt, **nicht gegen echten Keycloak geprüft** (▲, manueller Test nach #139).
- `exp` ist für jedes Token Pflicht; `azp` muss, wenn vorhanden, zur `client_id` passen.
- Tracing-Test mit Log-Capture: parallele Tests brauchen einen globalen Subscriber, sonst cacht `tracing` „niemand hört zu“.

**Rollen (#319)**
- `Login::roles` kommt aus dem Claim `roles` des ID-Tokens (Array von Strings). Fehlt er: leere Liste. Falscher Typ (kein Array, Einträge keine Strings): ebenfalls leere Liste plus `tracing::warn!` ohne Inhalt, kein Fehler der Anmeldung (`roles_from` in `client.rs`).
- `Refreshed::roles` ist `Some`, wenn die Antwort einen ID-Token enthält, sonst `None` (Rollen unverändert lassen). Der ID-Token wird wie beim Login geprüft (Signatur, Aussteller, Zielgruppe, `exp`/`iat`); `Some(vec![])` heißt „alle Rollen entzogen“, nicht „unbekannt“.
- Ein ungültiger ID-Token bei der Erneuerung ist `RefreshError::Unavailable` (kein neuer Fehlertyp, der Worker bleibt unverändert): Die Sitzung endet nicht, der Heartbeat wiederholt. **Restrisiko:** Hat der Dienst das Refresh-Token schon rotiert, geht die rotierte Fassung verloren und der nächste Versuch ist `Reused`; wie beim Abbruch in [Sitzungs-Heartbeat](session-heartbeat.md).
- `Debug` von `Login` und `Refreshed` zeigt nur die Anzahl der Rollen, nie die Namen (Rollen gehören nicht in Logs).
- Mock: `set_roles(subject, &[..])` (ohne Aufruf fehlt der Claim; falsche Typen über `tweak_id_token`), `set_refresh_without_id_token(true)` für Erneuerungen ohne ID-Token.

**ID-Token (#381):** `Login.id_token: Secret` ist der rohe, geprüfte ID-Token-String; `Refreshed.id_token: Option<Secret>` ist `Some`, wenn die Antwort einen (geprüften) enthält, sonst `None` (Aufrufer behält das alte). `Debug` zeigt beide nur als `Secret(<redacted>)`; der Log-Test prüft sie mit.

**Anzeigename (#307):** `begin_login` fragt den Scope `openid profile` an. `complete_login` liefert `Login.display_name` aus den geprüften Claims des ID-Tokens: `name`, sonst `preferred_username`, getrimmt, leere ignoriert, auf 64 Zeichen (nicht Bytes) gekürzt (`display_name()` in `client.rs`); fehlende oder falsch typisierte Claims ergeben `None`, keinen Fehler. Keine weiteren Claims, nie im Log. Der Refresh liefert keinen Namen (Heartbeat aktualisiert nichts). Im Mock setzt `tweak_id_token` die Claims je Test.

**Mock** (`identity::mock`, Feature `test-support`, auch in den eigenen Tests des Crates): `MockIdentityService::start()` auf freiem Port, `config()`, `follow_login`, `set_fault`, `rotate_to`, `tweak_id_token`, `sign`/`sign_with`, `logout_token_claims`, `follow_logout`, `ended_sessions`. Der Mock-Logout-Endpunkt verhält sich wie Keycloak (#382): ein ausgestellter `id_token_hint` (mit passendem `client_id` und `post_logout_redirect_uri`) → 302 ohne Rückfrage und `sid` in `ended_sessions`, sonst 200 mit „Do you want to log out?“. Testschlüssel: zwei RSA-Schlüssel als DER in `crates/adapters/testdata/` (nur Testdaten) und ein erzeugter EC-Schlüssel. `chronos` aktiviert `test-support` nicht (`cargo tree -p chronos -f '{p} [{f}]'` zeigt `[]`).
