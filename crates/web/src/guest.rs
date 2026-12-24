//! Gast-Sitzung über einen Einladungslink (ADR-008 Abschnitt 2, ADR-007): Das Token aus dem
//! Fragment des Links wird gegen ein Gast-Cookie getauscht. Wie `/auth` sind die Endpunkte der
//! Rand des Web-Prozesses und keine Operationen.
//!
//! Ein unbekanntes, widerrufenes oder abgelaufenes Token ergibt immer dieselbe Antwort
//! (`not_found`). Weder Token noch Name stehen je im Log.

use std::sync::Arc;

use axum::{
    Router,
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode, header::SET_COOKIE},
    middleware,
    response::Response,
    routing::post,
};
use chronos_core::guest::{GuestError, GuestStore, GuestToken};
use chronos_core::invite_links::InviteLinkTarget;
use chronos_core::invite_token::InviteToken;
use chronos_core::{Error, ErrorCode};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::api;
use crate::auth::{Auth, cookie, require_origin};

const SESSION_PATH: &str = "/guest/session";
const RETURN_PATH: &str = "/guest/return";
const RETURN_LINK_PATH: &str = "/guest/return-link";

/// Die Körper sind kleine JSON-Objekte mit einem Token und einem Namen.
const BODY_LIMIT: usize = 8 * 1024;

pub(crate) fn routes(store: GuestStore, auth: Option<Arc<Auth>>) -> Router {
    let mut routes = Router::new()
        .route(SESSION_PATH, post(session))
        .route(RETURN_PATH, post(return_with_token))
        .route(RETURN_LINK_PATH, post(return_link))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(middleware::from_fn(api::framework_rejections_as_errors));
    if let Some(auth) = auth {
        routes = routes.layer(middleware::from_fn_with_state(auth, require_origin));
    }
    routes.with_state(store)
}

#[derive(Deserialize)]
struct SessionRequest {
    token: String,
    name: Option<String>,
}

#[derive(Deserialize)]
struct ReturnRequest {
    return_token: String,
}

/// Das Gast-Cookie der Anfrage, falls vorhanden.
pub(crate) fn cookie_token(headers: &HeaderMap) -> Option<GuestToken> {
    cookie::read(headers, cookie::GUEST).map(GuestToken::from_value)
}

fn reply(status: StatusCode, body: Value) -> Response {
    api::answer(status, body, Uuid::new_v4())
}

fn fail(error: &Error) -> Response {
    let correlation_id = Uuid::new_v4();
    api::answer(
        api::status_of(error.code),
        api::error_body(error, correlation_id),
        correlation_id,
    )
}

fn server_fault(error: &GuestError) -> Response {
    tracing::error!(%error, "guest session failed");
    api::error_response(ErrorCode::Internal)
}

fn not_found() -> Response {
    api::error_response(ErrorCode::NotFound)
}

fn with_cookie(mut response: Response, value: Option<axum::http::HeaderValue>) -> Response {
    match value {
        Some(value) => {
            response.headers_mut().append(SET_COOKIE, value);
            response
        }
        None => {
            tracing::error!("guest token is not a valid cookie value");
            api::error_response(ErrorCode::Internal)
        }
    }
}

async fn session(State(store): State<GuestStore>, headers: HeaderMap, body: Bytes) -> Response {
    let Ok(request) = serde_json::from_slice::<SessionRequest>(&body) else {
        return api::error_response(ErrorCode::InvalidParams);
    };
    let preview = match store
        .find_link(&InviteToken::from_fragment(request.token))
        .await
    {
        Ok(Some(preview)) => preview,
        Ok(None) => return not_found(),
        Err(error) => return server_fault(&error),
    };
    let link = preview.link.id;
    if let Some(cookie) = cookie_token(&headers) {
        match store.resolve(&cookie).await {
            Ok(Some(principal)) if principal.guest_link() == Some(link) => {
                return reply(StatusCode::OK, json!({ "state": "ready" }));
            }
            Ok(_) => {}
            Err(error) => return server_fault(&error),
        }
    }
    let Some(name) = request.name else {
        let kind = match preview.link.target {
            InviteLinkTarget::Team(_) => "team",
            InviteLinkTarget::Appointment(_) => "appointment",
        };
        return reply(
            StatusCode::OK,
            json!({
                "state": "needs_name",
                "kind": kind,
                "title": preview.title,
                "guests_only": preview.guests_only,
            }),
        );
    };
    let (cookie_value, return_token) = match store.join(&preview.link, &name).await {
        Ok(tokens) => tokens,
        Err(GuestError::LinkInvalid) => return not_found(),
        Err(GuestError::Validation(error)) => return fail(&error),
        Err(error) => return server_fault(&error),
    };
    let lifetime = match store.cookie_lifetime(link).await {
        Ok(lifetime) => lifetime,
        Err(error) => return server_fault(&error),
    };
    with_cookie(
        reply(
            StatusCode::OK,
            json!({ "state": "ready", "return_token": return_token.as_str() }),
        ),
        cookie::set(cookie::GUEST, cookie_value.as_str(), lifetime),
    )
}

async fn return_with_token(State(store): State<GuestStore>, body: Bytes) -> Response {
    let Ok(request) = serde_json::from_slice::<ReturnRequest>(&body) else {
        return api::error_response(ErrorCode::InvalidParams);
    };
    let cookie_value = match store
        .exchange_return(&GuestToken::from_value(request.return_token))
        .await
    {
        Ok(Some(token)) => token,
        Ok(None) => return not_found(),
        Err(error) => return server_fault(&error),
    };
    let lifetime = match store.resolve(&cookie_value).await {
        Ok(Some(principal)) => match principal.guest_link() {
            Some(link) => store.cookie_lifetime(link).await,
            None => return not_found(),
        },
        Ok(None) => return not_found(),
        Err(error) => Err(error),
    };
    let lifetime = match lifetime {
        Ok(lifetime) => lifetime,
        Err(error) => return server_fault(&error),
    };
    with_cookie(
        reply(StatusCode::OK, json!({ "state": "ready" })),
        cookie::set(cookie::GUEST, cookie_value.as_str(), lifetime),
    )
}

async fn return_link(State(store): State<GuestStore>, headers: HeaderMap) -> Response {
    let Some(cookie) = cookie_token(&headers) else {
        return api::error_response(ErrorCode::Unauthenticated);
    };
    let principal = match store.resolve(&cookie).await {
        Ok(Some(principal)) => principal,
        Ok(None) => return api::error_response(ErrorCode::Unauthenticated),
        Err(error) => return server_fault(&error),
    };
    match store.rotate_return(principal.id()).await {
        Ok(Some(token)) => reply(StatusCode::OK, json!({ "return_token": token.as_str() })),
        Ok(None) => not_found(),
        Err(error) => server_fault(&error),
    }
}
