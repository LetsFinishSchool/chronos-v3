//! Endpunkt der Operationsschicht: `POST /api/v1/operations/{name}` (ADR-005, Punkt 6).
//!
//! Der Endpunkt leitet nur an den Rahmen weiter. Fachlogik, Berechtigung und Verlauf liegen
//! in `core` und `domain`; hier entstehen nur Korrelations-ID, Akteur und Antwortformat.

use std::sync::Arc;

use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, Request, State, rejection::PathRejection},
    http::{
        HeaderMap, StatusCode,
        header::{ALLOW, CACHE_CONTROL},
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use chronos_core::guest::GuestStore;
use chronos_core::{Error, ErrorCode, Frame, Principal, Registration, Run};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::auth::{Auth, NO_STORE, SessionLookup, require_origin};
use crate::guest;
use crate::{Instance, InstanceLabel};

const OPERATIONS_PATH: &str = "/api/v1/operations/{name}";
const SESSION_PATH: &str = "/api/v1/session";
const INSTANCE_PATH: &str = "/api/v1/instance";

/// Jede Antwort trägt die ID. Ein vom Client geschickter Kopf gleichen Namens wird nie gelesen:
/// Die ID steht im Verlauf (QA-002), der Client soll sie nicht wählen können.
const CORRELATION_HEADER: &str = "x-correlation-id";

/// Gleich dem Standard von axum; explizit, damit die Grenze dokumentiert und nicht an die
/// axum-Version gekoppelt ist.
pub(crate) const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

#[derive(Clone)]
struct ApiState {
    frame: Frame,
    guests: GuestStore,
    /// Ohne `Auth` gibt es keine Sitzungen (nur außerhalb der Produktion).
    auth: Option<Arc<Auth>>,
    instance: Instance,
}

pub(crate) fn routes(
    frame: Frame,
    auth: Option<Arc<Auth>>,
    guests: GuestStore,
    instance: Instance,
) -> Router {
    let mut routes = Router::new()
        .route(OPERATIONS_PATH, post(call_operation))
        .route(SESSION_PATH, get(session_state))
        .route(INSTANCE_PATH, get(instance_label))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(middleware::from_fn(framework_rejections_as_errors));
    if let Some(auth) = &auth {
        routes = routes.layer(middleware::from_fn_with_state(
            Arc::clone(auth),
            require_origin,
        ));
    }
    routes.with_state(ApiState {
        frame,
        guests,
        auth,
        instance,
    })
}

/// Antwort im Fehlerformat für einen Fehler, den ein Layer vor dem Handler erkennt.
pub(crate) fn error_response(code: ErrorCode) -> Response {
    let correlation_id = Uuid::new_v4();
    answer(
        status_of(code),
        error_body(&Error::new(code), correlation_id),
        correlation_id,
    )
}

/// Antwort für jeden Pfad unter `/api`, den kein Endpunkt bedient.
pub(crate) async fn route_not_found() -> Response {
    error_response(ErrorCode::UnknownRoute)
}

/// Methodenprüfung und Bodygrenze beantwortet axum, bevor der Handler läuft. Der Layer ersetzt
/// diese Antworten durch das Fehlerformat; der Handler selbst liefert diese Status nie.
pub(crate) async fn framework_rejections_as_errors(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    let code = match response.status() {
        StatusCode::METHOD_NOT_ALLOWED => ErrorCode::MethodNotAllowed,
        StatusCode::PAYLOAD_TOO_LARGE => ErrorCode::PayloadTooLarge,
        _ => return response,
    };
    let correlation_id = Uuid::new_v4();
    let mut replacement = answer(
        status_of(code),
        error_body(&Error::new(code), correlation_id),
        correlation_id,
    );
    if let Some(allowed) = response.headers().get(ALLOW) {
        replacement.headers_mut().insert(ALLOW, allowed.clone());
    }
    replacement
}

/// Für das Frontend: Welche Instanz ist das? Öffentlich, auch die Startseite Abgemeldeter fragt
/// danach; deshalb weder Sitzung noch Akteur und außer Name und öffentlichem Schlüssel keine Angabe.
async fn instance_label(State(state): State<ApiState>) -> Response {
    let mut body = json!({ "label": state.instance.label.map(InstanceLabel::as_str) });
    if let Some(key) = &state.instance.vapid_public_key {
        body["vapidPublicKey"] = json!(key);
    }
    answer(StatusCode::OK, body, Uuid::new_v4())
}

/// Für das Frontend: Gibt es eine gültige Sitzung? Immer 200; ob die Person nicht angemeldet
/// ist, ist kein Fehler. Der Test-Principal zählt nicht, er ist keine Sitzung.
async fn session_state(State(state): State<ApiState>, headers: HeaderMap) -> Response {
    let correlation_id = Uuid::new_v4();
    let lookup = match &state.auth {
        Some(auth) => auth.lookup(&headers).await,
        None => Ok(SessionLookup::NoCookie),
    };
    match lookup {
        Ok(lookup) => answer(
            StatusCode::OK,
            json!({ "authenticated": matches!(lookup, SessionLookup::Found(_)) }),
            correlation_id,
        ),
        Err(error) => {
            tracing::error!(%correlation_id, %error, "session lookup failed");
            let error = Error::new(ErrorCode::Internal);
            answer(
                status_of(error.code),
                error_body(&error, correlation_id),
                correlation_id,
            )
        }
    }
}

async fn call_operation(
    State(state): State<ApiState>,
    headers: HeaderMap,
    name: Result<Path<String>, PathRejection>,
    body: Bytes,
) -> Response {
    let correlation_id = Uuid::new_v4();
    // Ein nicht dekodierbarer Name ist nie registriert, also eine unbekannte Operation.
    let name = name.ok().map(|Path(name)| name);
    match execute(&state, &headers, name.as_deref(), &body, correlation_id).await {
        Ok(result) => answer(StatusCode::OK, result, correlation_id),
        Err(error) => {
            if hides_details(error.code) {
                tracing::error!(%correlation_id, operation = ?name, %error, "operation failed");
            }
            answer(
                status_of(error.code),
                error_body(&error, correlation_id),
                correlation_id,
            )
        }
    }
}

async fn execute(
    state: &ApiState,
    headers: &HeaderMap,
    name: Option<&str>,
    body: &[u8],
    correlation_id: Uuid,
) -> Result<Value, Error> {
    let principal = principal(state, headers).await?;
    let name = name.ok_or_else(|| Error::new(ErrorCode::UnknownOperation))?;
    let params = serde_json::from_slice(body).map_err(|_| malformed_body(name))?;
    let outcome = state
        .frame
        .execute(&principal, name, params, correlation_id, Run::Apply)
        .await?;
    Ok(outcome.result)
}

/// Eine unbekannte Operation bleibt `unknown_operation`, auch wenn der Body nicht lesbar ist:
/// Der Rahmen würde sie sonst gar nicht erst erreichen und der Client bekäme den falschen Grund.
fn malformed_body(name: &str) -> Error {
    let code = if Registration::find(name).is_some() {
        ErrorCode::InvalidParams
    } else {
        ErrorCode::UnknownOperation
    };
    Error::new(code).with("operation", name)
}

/// Quellen des Akteurs in dieser Reihenfolge: das Sitzungs-Cookie einer Person, das Gast-Cookie,
/// im Testmodus der Test-Principal. Dieser gilt nur, wenn die Anfrage gar kein Cookie trägt; ein
/// ungültiges Cookie fällt nie auf ihn zurück. Der Rahmen verweigert den Test-Principal in
/// Produktion, dann ist die Anfrage nicht angemeldet.
async fn principal(state: &ApiState, headers: &HeaderMap) -> Result<Principal, Error> {
    let mut cookie_seen = false;
    if let Some(auth) = &state.auth {
        match auth.lookup(headers).await {
            Ok(SessionLookup::Found(principal)) => return Ok(principal),
            // Unbekannt, beendet oder abgelaufen: nur ein gültiges Gast-Cookie rettet die Anfrage.
            Ok(SessionLookup::Unknown) => cookie_seen = true,
            Ok(SessionLookup::NoCookie) => {}
            Err(error) => {
                tracing::error!(%error, "session lookup failed");
                return Err(Error::new(ErrorCode::Internal));
            }
        }
    }
    if let Some(cookie) = guest::cookie_token(headers) {
        return match state.guests.resolve(&cookie).await {
            Ok(Some(principal)) => Ok(principal),
            // Unbekannt, widerrufen oder abgelaufen sieht gleich aus.
            Ok(None) => Err(Error::new(ErrorCode::Unauthenticated)),
            Err(error) => {
                tracing::error!(%error, "guest lookup failed");
                Err(Error::new(ErrorCode::Internal))
            }
        };
    }
    if cookie_seen {
        return Err(Error::new(ErrorCode::Unauthenticated));
    }
    match state.frame.test_principal().await {
        Err(error) if error.code == ErrorCode::TestPrincipalForbidden => {
            Err(Error::new(ErrorCode::Unauthenticated))
        }
        other => other,
    }
}

/// Bewusst ohne Auffangzweig: Ein neuer Fehlercode zwingt zu einer Entscheidung über den Status.
/// Berechtigung (403) und Konflikt (409) haben noch keinen Code; sie kommen mit ihm hierher.
pub(crate) const fn status_of(code: ErrorCode) -> StatusCode {
    match code {
        ErrorCode::Unauthenticated => StatusCode::UNAUTHORIZED,
        ErrorCode::TestPrincipalForbidden | ErrorCode::InvalidOrigin => StatusCode::FORBIDDEN,
        ErrorCode::NotFound | ErrorCode::UnknownOperation | ErrorCode::UnknownRoute => {
            StatusCode::NOT_FOUND
        }
        ErrorCode::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
        ErrorCode::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        ErrorCode::InvalidParams | ErrorCode::ValidationError => StatusCode::UNPROCESSABLE_ENTITY,
        ErrorCode::ReadOnly => StatusCode::SERVICE_UNAVAILABLE,
        ErrorCode::Database | ErrorCode::Internal => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

/// Fehler im Server verraten dem Client nichts außer dem Code (etwa den SQLSTATE).
const fn hides_details(code: ErrorCode) -> bool {
    matches!(code, ErrorCode::Database | ErrorCode::Internal)
}

pub(crate) fn error_body(error: &Error, correlation_id: Uuid) -> Value {
    let params = if hides_details(error.code) {
        Default::default()
    } else {
        error.params.clone()
    };
    json!({
        "code": error.code,
        "params": params,
        "correlation_id": correlation_id,
    })
}

/// Jede Antwort der API hängt von der Sitzung ab und wird nie zwischengespeichert.
pub(crate) fn answer(status: StatusCode, body: Value, correlation_id: Uuid) -> Response {
    let mut response = (
        status,
        [(CORRELATION_HEADER, correlation_id.to_string())],
        Json(body),
    )
        .into_response();
    response.headers_mut().insert(CACHE_CONTROL, NO_STORE);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_faults_expose_only_the_code() {
        let error = Error::new(ErrorCode::Database).with("sqlstate", "23503");
        let body = error_body(&error, Uuid::nil());
        assert_eq!(body["code"], "database");
        assert_eq!(body["params"], json!({}));
    }

    #[test]
    fn client_errors_keep_their_params() {
        let error = Error::new(ErrorCode::ValidationError)
            .with("field", "name")
            .with("reason", "empty");
        let body = error_body(&error, Uuid::nil());
        assert_eq!(
            body["params"],
            json!({ "field": "name", "reason": "empty" })
        );
        assert_eq!(body["correlation_id"], Uuid::nil().to_string());
    }

    #[test]
    fn error_codes_map_to_the_agreed_statuses() {
        let expected = [
            (ErrorCode::Unauthenticated, 401),
            (ErrorCode::TestPrincipalForbidden, 403),
            (ErrorCode::InvalidOrigin, 403),
            (ErrorCode::NotFound, 404),
            (ErrorCode::UnknownOperation, 404),
            (ErrorCode::UnknownRoute, 404),
            (ErrorCode::MethodNotAllowed, 405),
            (ErrorCode::PayloadTooLarge, 413),
            (ErrorCode::InvalidParams, 422),
            (ErrorCode::ValidationError, 422),
            (ErrorCode::ReadOnly, 503),
            (ErrorCode::Database, 500),
            (ErrorCode::Internal, 500),
        ];
        for (code, status) in expected {
            assert_eq!(status_of(code).as_u16(), status, "{}", code.as_str());
        }
    }
}
