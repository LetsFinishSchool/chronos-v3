---
title: HTTP-Endpunkt für Operationen
type: code
description: "`POST /api/v1/operations/{name}` mit Fehlerformat, Statusabbildung, Korrelations-ID und Test-Principal."
sources:
  - issue:#158
  - issue:#96
  - docs/arc42/09-entscheidungen/ADR-005-operationsschicht.md
  - docs/req42/06-qualitaet/QA-002-nachvollziehbarkeit.md
  - crates/web/src/api.rs
  - crates/web/src/lib.rs
  - crates/chronos/src/main.rs
  - crates/chronos/tests/team_http.rs
  - crates/chronos/tests/cli.rs
confidence: hoch
last-verified: 2026-12-08
---

# HTTP-Endpunkt für Operationen (#96)

- **Pfad:** `POST /api/v1/operations/{name}` (ADR-005, Punkt 6), Body = JSON der Parameter (leerer oder ungültiger Body ist `invalid_params`, bei unbekannter Operation aber `unknown_operation`, auch für Operationen ohne Parameter: `{}` senden), Antwort 200 mit dem JSON-Ergebnis. Ein einziger generischer Handler in `crates/web/src/api.rs`, keine Fachlogik und keine Liste von Operationen; die Endpunktbeschreibung liefert `chronos schema` (#117). Stapel- und Vorschau-Endpunkt gibt es nicht (`Run::Apply` fest).
- **Router:** `chronos_web::router(frontend_dir, frame)` und `serve(listener, frontend_dir, frame, shutdown)` bekommen den `Frame`. Alles andere unter `/api` ist `unknown_route` 404, andere Methoden auf dem Operationspfad sind 405 (im Fehlerformat).
- **Korrelations-ID:** je Anfrage `Uuid::new_v4()` im Server, im Antwortkopf `X-Correlation-Id` (auch bei Fehlern), im Fehlerkörper, in `history` und `outbox`. Ein Kopf des Clients wird nie gelesen.
- **Fehlerformat:** `{ "code", "params", "correlation_id" }`. Status über ein `match` ohne Auffangzweig auf `ErrorCode` (neuer Code zwingt zur Entscheidung): `unauthenticated` 401, `test_principal_forbidden` 403, `not_found`/`unknown_operation` 404, `invalid_params`/`validation_error` 422, `read_only` 503, `unknown_route` 404, `method_not_allowed` 405, `payload_too_large` 413, `database`/`internal` 500 (ohne `params`, Einzelheiten nur im Log).
- **Abweichung vom Vorschlag im Issue:** 403 (Berechtigung) und 409 (Konflikt) haben **keinen** Fehlercode (der 403-Zweig gehört zu `test_principal_forbidden`, den `principal()` vorher auf 401 abbildet, er ist im Server nicht erreichbar); #93/#94 erzeugen nur `validation_error` und `not_found` (außerhalb des Bereichs ist absichtlich `not_found`). Kommt ein Code dazu, im `match` ergänzen. Neu in `core`: `ErrorCode::Unauthenticated`.
- **Akteur bis #29:** `Frame::test_principal()` je Anfrage; lehnt der Rahmen ab (Produktion), antwortet der Server 401. `chronos serve` liest `CHRONOS_ENV` (`Environment::from_env`, **ohne Angabe Produktion**, unbekannter Wert bricht den Start mit Exit 1 ab). Lokal also `CHRONOS_ENV=development` (oder `test`) setzen, sonst antwortet jede Operation mit 401.
- **405, 413, 404 und 400:** axum beantwortet falsche Methode und zu großen Body (Grenze `MAX_BODY_BYTES`, 2 MiB) vor dem Handler. Ein Layer um die Operationsroute (`framework_rejections_as_errors`) ersetzt diese Antworten durch das Fehlerformat mit neuer Korrelations-ID (`method_not_allowed` 405 mit `Allow: POST`, `payload_too_large` 413). Jeder andere Pfad unter `/api` (auch kodierte Schreibweisen wie `/%61pi/x`) antwortet `unknown_route` 404 (`api::route_not_found`); der Code ist bewusst nicht `not_found`, das einen fehlenden Gegenstand meint. Ein nicht dekodierbarer Operationsname (`/api/v1/operations/%FF`) ist `unknown_operation` 404. Damit steht jede Antwort unter `/api` im Fehlerformat. Das Log trägt die Korrelations-ID nur bei `database`/`internal` (kein Anfrage-Span).
- **Seit #158:** Der Akteur kommt aus dem Sitzungs-Cookie, der Test-Principal nur ohne Cookie; schreibende Anfragen prüfen `Origin` (`invalid_origin` 403), Antworten tragen `no-store`; `router`/`serve` bekommen `Option<Auth>`. Siehe [Anmeldung im Web](anmeldung-und-sitzung-web.md).
- **Für #29 (Content-Type, Stand #96):** Der Handler prüft den `Content-Type` nicht (`Bytes` nimmt jeden Typ); mit Cookie-Sitzung ist das für CSRF zu bedenken. Bis dahin legt `principal()` bei jeder Anfrage per `INSERT … ON CONFLICT DO NOTHING` die Test-Person an, auch bei lesenden Operationen.
- **Tests:** `crates/chronos/tests/team_http.rs` (Szenarien mit `tower::ServiceExt::oneshot` und `#[sqlx::test]`; liegt in `chronos`, weil `web` und `domain` nur dort zusammen erlaubt sind, Architekturtest), `cli.rs` (`serve` ohne `CHRONOS_ENV` → 401, mit `test` → 200), Unit-Tests in `crates/web` ohne Datenbank (`db::connect_lazy` mit Produktions-Frame).
- **Frontend:** `@chronos/api` ruft jetzt `/api/v1/operations/{name}` auf.
