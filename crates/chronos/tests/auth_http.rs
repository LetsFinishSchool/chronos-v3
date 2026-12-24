//! Anmeldung, Abmeldung und Sitzung über HTTP (#158) gegen echtes PostgreSQL und den Mock des
//! Identitätsdienstes. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use chronos_adapters::identity::mock::{Fault, KidMode, MockIdentityService, MockKey};
use chronos_adapters::identity::{LoginRequest, OidcClient, Secret};
use chronos_core::schema::JsonSchema;
use chronos_core::session::{KEY_LEN, SessionKeys, SessionStore, SessionToken};
use chronos_core::{
    Context, Environment, Error, Frame, Mode, Operation, Scope, register_operation,
};
use chronos_web::{Instance, InstanceLabel};
// Bindet `chronos-domain` ein, damit die Team-Operationen im Verzeichnis der Operationen stehen.
use chronos_domain as _;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use tracing::instrument::WithSubscriber;

const NO_FRONTEND: &str = "/nonexistent-frontend";
const PUBLIC_URL: &str = "https://chronos.test";
const SESSION_COOKIE: &str = "__Host-chronos_session";
const LOGIN_COOKIE: &str = "__Host-chronos_login";

/// Gemeinsame Uhr von Test und Server, damit Ablauf ohne Warten prüfbar ist.
#[derive(Clone)]
struct Clock(Arc<Mutex<SystemTime>>);

impl Clock {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(SystemTime::now())))
    }

    fn advance(&self, by: Duration) {
        *self.0.lock().unwrap() += by;
    }

    fn now(&self) -> SystemTime {
        *self.0.lock().unwrap()
    }
}

struct World {
    pool: PgPool,
    mock: MockIdentityService,
    clock: Clock,
    app: Router,
}

impl World {
    async fn new(pool: PgPool) -> Self {
        Self::with_environment(pool, Environment::Production).await
    }

    async fn with_environment(pool: PgPool, environment: Environment) -> Self {
        Self::build(pool, environment, None).await
    }

    async fn build(pool: PgPool, environment: Environment, operator_role: Option<&str>) -> Self {
        let mock = MockIdentityService::start().await;
        let clock = Clock::new();
        let keys = SessionKeys::new("k1", [("k1".to_owned(), [7; KEY_LEN])]).unwrap();
        let auth = chronos_web::Auth::new(
            PUBLIC_URL,
            OidcClient::new(mock.config()).unwrap(),
            SessionStore::new(pool.clone(), keys.clone()),
            keys,
        )
        .unwrap()
        .with_clock({
            let clock = clock.clone();
            move || clock.now()
        });
        let auth = match operator_role {
            Some(role) => auth.with_operator_role(role),
            None => auth,
        };
        let app = chronos_web::router(
            Path::new(NO_FRONTEND),
            Frame::new(pool.clone(), environment),
            Some(auth),
            chronos_core::guest::GuestStore::new(pool.clone()),
            Instance {
                label: Some(InstanceLabel::Staging),
                vapid_public_key: Some(VAPID_PUBLIC_KEY.to_owned()),
            },
        );
        Self {
            pool,
            mock,
            clock,
            app,
        }
    }

    fn browser(&self) -> Browser {
        Browser {
            app: self.app.clone(),
            cookies: BTreeMap::new(),
        }
    }

    async fn sessions(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM session")
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn persons(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM person WHERE kind <> 'rule'")
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    /// Meldet den Browser an und liefert die Antwort des Callbacks.
    async fn sign_in(&self, browser: &mut Browser, return_to: Option<&str>) -> Reply {
        let login = browser.get(&login_path(return_to)).await;
        let query = self.follow(&login).await;
        browser.get(&format!("/auth/callback?{query}")).await
    }

    /// Tut, was der Browser beim Identitätsdienst tut, und liefert die Abfrage des Callbacks.
    async fn follow(&self, login: &Reply) -> String {
        self.mock
            .follow_login(&LoginRequest {
                url: login.location().to_owned(),
                state: String::new(),
                nonce: String::new(),
                pkce_verifier: Secret::new(""),
            })
            .await
    }
}

fn login_path(return_to: Option<&str>) -> String {
    match return_to {
        None => "/auth/login".to_owned(),
        Some(value) => format!(
            "/auth/login?return_to={}",
            url::form_urlencoded::byte_serialize(value.as_bytes()).collect::<String>()
        ),
    }
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }

    /// Der Fehlerkörper ohne die Korrelations-ID, die je Anfrage neu ist.
    fn without_correlation(&self) -> (StatusCode, Value) {
        let mut body = self.json();
        assert!(body["correlation_id"].is_string());
        body.as_object_mut().unwrap().remove("correlation_id");
        (self.status, body)
    }

    fn location(&self) -> &str {
        self.headers[header::LOCATION].to_str().unwrap()
    }

    fn set_cookies(&self) -> Vec<String> {
        self.headers
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|value| value.to_str().unwrap().to_owned())
            .collect()
    }

    /// Der `Set-Cookie`-Kopf des Cookies `name`, wenn die Antwort ihn setzt.
    fn set_cookie(&self, name: &str) -> Option<String> {
        self.set_cookies()
            .into_iter()
            .find(|cookie| cookie.starts_with(&format!("{name}=")))
    }
}

/// Ein Cookie-Behälter wie im Browser: übernimmt `Set-Cookie`, schickt `Cookie` zurück.
struct Browser {
    app: Router,
    cookies: BTreeMap<String, String>,
}

impl Browser {
    async fn get(&mut self, path: &str) -> Reply {
        self.send(Request::builder().uri(path), Body::empty()).await
    }

    /// Ruft eine Operation auf, mit dem `Origin` der öffentlichen Adresse.
    async fn call(&mut self, name: &str, params: Value) -> Reply {
        self.post(
            &format!("/api/v1/operations/{name}"),
            Some(PUBLIC_URL),
            &params.to_string(),
        )
        .await
    }

    async fn post(&mut self, path: &str, origin: Option<&str>, body: &str) -> Reply {
        let mut request = Request::builder()
            .method(Method::POST)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(origin) = origin {
            request = request.header(header::ORIGIN, origin);
        }
        self.send(request, Body::from(body.to_owned())).await
    }

    async fn send(&mut self, mut request: axum::http::request::Builder, body: Body) -> Reply {
        if !self.cookies.is_empty() {
            let cookie = self
                .cookies
                .iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join("; ");
            request = request.header(header::COOKIE, cookie);
        }
        let response = self
            .app
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let (parts, body) = response.into_parts();
        let reply = Reply {
            status: parts.status,
            headers: parts.headers,
            body: to_bytes(body, usize::MAX).await.unwrap().to_vec(),
        };
        for cookie in reply.set_cookies() {
            let (pair, attributes) = cookie.split_once(';').unwrap();
            let (name, value) = pair.split_once('=').unwrap();
            if attributes.contains("Max-Age=0") {
                self.cookies.remove(name);
            } else {
                self.cookies.insert(name.to_owned(), value.to_owned());
            }
        }
        reply
    }
}

fn assert_host_cookie_attributes(cookie: &str) {
    for attribute in ["Secure", "HttpOnly", "SameSite=Lax", "Path=/"] {
        assert!(
            cookie.split("; ").any(|part| part == attribute),
            "`{attribute}` fehlt in `{cookie}`"
        );
    }
    assert!(!cookie.contains("Domain"), "{cookie}");
}

#[sqlx::test]
async fn login_redirects_to_the_identity_service_and_keeps_the_state_encrypted(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();

    let reply = browser.get("/auth/login").await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER);
    assert!(reply.location().starts_with(world.mock.issuer()));
    assert_eq!(reply.headers[header::CACHE_CONTROL], "no-store");
    let cookie = reply.set_cookie(LOGIN_COOKIE).expect("login state cookie");
    assert_host_cookie_attributes(&cookie);
    assert!(cookie.contains("Max-Age=600"), "{cookie}");
    let location = url::Url::parse(reply.location()).unwrap();
    for (key, value) in location.query_pairs() {
        if matches!(key.as_ref(), "state" | "nonce") {
            assert!(!cookie.contains(value.as_ref()), "{key} steht im Klartext");
        }
    }
    assert!(reply.set_cookie(SESSION_COOKIE).is_none());
}

#[sqlx::test]
async fn login_while_the_identity_service_is_down_leads_to_failed(pool: PgPool) {
    let world = World::new(pool).await;
    world.mock.set_discovery_down(true);
    let mut browser = world.browser();

    let reply = browser.get("/auth/login").await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER);
    assert_eq!(reply.location(), "/?login=failed");
    assert!(reply.set_cookies().is_empty());
}

#[sqlx::test]
async fn callback_sets_the_session_cookie_and_redirects_to_return_to(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();

    let reply = world.sign_in(&mut browser, Some("/teams?tab=1")).await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER);
    assert_eq!(reply.location(), "/teams?tab=1");
    assert_eq!(reply.headers[header::CACHE_CONTROL], "no-store");
    let session = reply.set_cookie(SESSION_COOKIE).expect("session cookie");
    assert_host_cookie_attributes(&session);
    let login_state = reply
        .set_cookie(LOGIN_COOKIE)
        .expect("login state is cleared");
    assert!(
        login_state.starts_with(&format!("{LOGIN_COOKIE}=;")),
        "{login_state}"
    );
    assert!(login_state.contains("Max-Age=0"));
    assert_eq!(world.sessions().await, 1);
    assert_eq!(world.persons().await, 1);
    let value = session
        .split_once('=')
        .and_then(|(_, rest)| rest.split(';').next())
        .expect("cookie value");
    let keys = SessionKeys::new("k1", [("k1".to_owned(), [7; KEY_LEN])]).unwrap();
    let id_token = SessionStore::new(world.pool.clone(), keys)
        .id_token(&SessionToken::from_cookie_value(value))
        .await
        .unwrap()
        .expect("the ID token is stored");
    assert_eq!(id_token.split('.').count(), 3);
    assert!(browser.cookies.contains_key(SESSION_COOKIE));
    assert!(!browser.cookies.contains_key(LOGIN_COOKIE));
}

async fn stored_display_name(world: &World) -> Option<String> {
    sqlx::query_scalar("SELECT display_name FROM person WHERE oidc_subject = 'user-1'")
        .fetch_one(&world.pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn login_prefills_the_display_name_once_and_keycloak_never_overwrites_it(pool: PgPool) {
    let world = World::new(pool).await;
    world
        .mock
        .tweak_id_token(|claims| claims["name"] = json!("Ada Lovelace"));
    world.sign_in(&mut world.browser(), None).await;
    assert_eq!(
        stored_display_name(&world).await.as_deref(),
        Some("Ada Lovelace")
    );

    world
        .mock
        .tweak_id_token(|claims| claims["name"] = json!("Augusta King"));
    world.sign_in(&mut world.browser(), None).await;

    assert_eq!(
        stored_display_name(&world).await.as_deref(),
        Some("Ada Lovelace")
    );
}

#[sqlx::test]
async fn login_uses_preferred_username_without_name_and_leaves_null_without_both(pool: PgPool) {
    let world = World::new(pool).await;
    world.sign_in(&mut world.browser(), None).await;
    assert_eq!(stored_display_name(&world).await, None);

    world
        .mock
        .tweak_id_token(|claims| claims["preferred_username"] = json!("ada"));
    world.sign_in(&mut world.browser(), None).await;

    assert_eq!(stored_display_name(&world).await.as_deref(), Some("ada"));
}

#[sqlx::test]
async fn second_login_of_the_same_user_is_the_same_person(pool: PgPool) {
    let world = World::new(pool).await;

    world.sign_in(&mut world.browser(), None).await;
    world.sign_in(&mut world.browser(), None).await;

    let persons: i64 =
        sqlx::query_scalar("SELECT count(*) FROM person WHERE oidc_subject = 'user-1'")
            .fetch_one(&world.pool)
            .await
            .unwrap();
    assert_eq!(persons, 1);
    assert_eq!(world.persons().await, 1);
    assert_eq!(world.sessions().await, 2);
}

#[sqlx::test]
async fn foreign_state_leads_to_failed_without_a_session(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    let login = browser.get("/auth/login").await;
    let query = world.follow(&login).await;
    let tampered = query
        .split('&')
        .map(|pair| match pair.split_once('=') {
            Some(("state", _)) => "state=other".to_owned(),
            _ => pair.to_owned(),
        })
        .collect::<Vec<_>>()
        .join("&");

    let reply = browser.get(&format!("/auth/callback?{tampered}")).await;

    assert_eq!(reply.location(), "/?login=failed");
    assert!(reply.set_cookie(SESSION_COOKIE).is_none());
    assert_eq!(world.sessions().await, 0);
    assert!(
        !browser.cookies.contains_key(LOGIN_COOKIE),
        "one attempt only"
    );
}

#[sqlx::test]
async fn missing_or_damaged_login_state_leads_to_failed(pool: PgPool) {
    let world = World::new(pool).await;
    let mut starter = world.browser();
    let login = starter.get("/auth/login").await;
    let query = world.follow(&login).await;

    let mut without = world.browser();
    let reply = without.get(&format!("/auth/callback?{query}")).await;
    assert_eq!(reply.location(), "/?login=failed");

    let mut damaged = world.browser();
    let value = &starter.cookies[LOGIN_COOKIE];
    damaged
        .cookies
        .insert(LOGIN_COOKIE.to_owned(), format!("{value}x"));
    let reply = damaged.get(&format!("/auth/callback?{query}")).await;
    assert_eq!(reply.location(), "/?login=failed");

    let mut plain = world.browser();
    plain
        .cookies
        .insert(LOGIN_COOKIE.to_owned(), "state.nonce.verifier".to_owned());
    let reply = plain.get(&format!("/auth/callback?{query}")).await;
    assert_eq!(reply.location(), "/?login=failed");

    assert_eq!(world.sessions().await, 0);
}

#[sqlx::test]
async fn login_state_older_than_ten_minutes_is_refused(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    let login = browser.get("/auth/login").await;
    let query = world.follow(&login).await;
    world.clock.advance(Duration::from_secs(10 * 60 + 1));

    let reply = browser.get(&format!("/auth/callback?{query}")).await;

    assert_eq!(reply.location(), "/?login=failed");
    assert_eq!(world.sessions().await, 0);
}

#[sqlx::test]
async fn code_refused_by_the_identity_service_leads_to_denied(pool: PgPool) {
    let world = World::new(pool).await;
    world.mock.set_fault(Some(Fault::InvalidGrant));

    let reply = world.sign_in(&mut world.browser(), None).await;

    assert_eq!(reply.location(), "/?login=denied");
    assert!(reply.set_cookie(SESSION_COOKIE).is_none());
    assert_eq!(world.sessions().await, 0);
}

#[sqlx::test]
async fn error_reported_in_the_callback_leads_to_denied(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    let login = browser.get("/auth/login").await;
    let state = url::Url::parse(login.location())
        .unwrap()
        .query_pairs()
        .find(|(key, _)| key == "state")
        .unwrap()
        .1
        .into_owned();

    let reply = browser
        .get(&format!("/auth/callback?error=access_denied&state={state}"))
        .await;

    assert_eq!(reply.location(), "/?login=denied");
    assert_eq!(world.sessions().await, 0);
}

#[sqlx::test]
async fn identity_service_outage_during_the_exchange_leads_to_failed(pool: PgPool) {
    let world = World::new(pool).await;
    world.mock.set_fault(Some(Fault::ServerError));

    let reply = world.sign_in(&mut world.browser(), None).await;

    assert_eq!(reply.location(), "/?login=failed");
    assert_eq!(world.sessions().await, 0);
}

#[sqlx::test]
async fn return_to_outside_this_site_becomes_the_start_page(pool: PgPool) {
    let world = World::new(pool).await;
    for target in [
        "https://evil.example",
        "//evil.example",
        "/\\evil.example",
        "evil.example",
    ] {
        let reply = world.sign_in(&mut world.browser(), Some(target)).await;
        assert_eq!(reply.status, StatusCode::SEE_OTHER, "{target}");
        assert_eq!(reply.location(), "/", "{target}");
        assert!(reply.set_cookie(SESSION_COOKIE).is_some(), "{target}");
    }
    let reply = world.sign_in(&mut world.browser(), None).await;
    assert_eq!(reply.location(), "/");
}

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

#[sqlx::test]
async fn operation_runs_as_the_signed_in_person(pool: PgPool) {
    let world = World::new(pool).await;
    let mut first = world.browser();
    world.sign_in(&mut first, None).await;
    world.mock.set_user("user-2", "sid-2");
    let mut second = world.browser();
    world.sign_in(&mut second, None).await;

    let created = first
        .call("team.create", json!({ "name": "Jugendchor" }))
        .await;

    assert_eq!(created.status, StatusCode::OK, "{:?}", created.json());
    let actor: uuid::Uuid = sqlx::query_scalar("SELECT actor FROM history")
        .fetch_one(&world.pool)
        .await
        .unwrap();
    let owner: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM person WHERE oidc_subject = 'user-1'")
            .fetch_one(&world.pool)
            .await
            .unwrap();
    assert_eq!(actor, owner);
    let mine = first.call("team.list", json!({})).await;
    assert_eq!(mine.json()["teams"].as_array().unwrap().len(), 1);
    let theirs = second.call("team.list", json!({})).await;
    assert_eq!(theirs.json(), json!({ "teams": [] }));
    assert_eq!(mine.headers[header::CACHE_CONTROL], "no-store");
}

#[sqlx::test]
async fn request_without_a_session_is_401_in_production(pool: PgPool) {
    let world = World::new(pool).await;

    let reply = world.browser().call("team.list", json!({})).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.json()["code"], "unauthenticated");
    assert_eq!(reply.headers[header::CACHE_CONTROL], "no-store");
}

#[sqlx::test]
async fn expired_session_is_401_and_looks_like_an_unknown_one(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    assert_eq!(
        browser.call("team.list", json!({})).await.status,
        StatusCode::OK
    );

    // Die Sitzung gleitet: jede Nutzung verschiebt das Ende, aber nur höchstens stündlich.
    world.clock.advance(29 * DAY);
    assert_eq!(
        browser.call("team.list", json!({})).await.status,
        StatusCode::OK
    );
    world.clock.advance(29 * DAY);
    assert_eq!(
        browser.call("team.list", json!({})).await.status,
        StatusCode::OK
    );

    world.clock.advance(30 * DAY + Duration::from_secs(1));
    let expired = browser.call("team.list", json!({})).await;
    let mut forged = world.browser();
    forged
        .cookies
        .insert(SESSION_COOKIE.to_owned(), "never-issued".to_owned());
    let unknown = forged.call("team.list", json!({})).await;
    let none = world.browser().call("team.list", json!({})).await;

    assert_eq!(expired.status, StatusCode::UNAUTHORIZED);
    assert_eq!(expired.without_correlation(), unknown.without_correlation());
    assert_eq!(expired.without_correlation(), none.without_correlation());
    assert!(expired.set_cookies().is_empty() && unknown.set_cookies().is_empty());
}

#[sqlx::test]
async fn test_mode_is_a_second_source_and_never_mixed_with_a_session(pool: PgPool) {
    let world = World::with_environment(pool, Environment::Test).await;

    let without_cookie = world.browser().call("team.list", json!({})).await;
    assert_eq!(without_cookie.status, StatusCode::OK);

    let mut forged = world.browser();
    forged
        .cookies
        .insert(SESSION_COOKIE.to_owned(), "never-issued".to_owned());
    let invalid = forged.call("team.list", json!({})).await;
    assert_eq!(invalid.status, StatusCode::UNAUTHORIZED);
    assert_eq!(invalid.json()["code"], "unauthenticated");

    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    browser
        .call("team.create", json!({ "name": "Kinderchor" }))
        .await;
    let own = browser.call("team.list", json!({})).await;
    assert_eq!(own.json()["teams"].as_array().unwrap().len(), 1);
    let test_principal = world.browser().call("team.list", json!({})).await;
    assert_eq!(test_principal.json(), json!({ "teams": [] }));
}

#[sqlx::test]
async fn session_endpoint_answers_200_with_the_right_value_for_both_states(pool: PgPool) {
    let world = World::with_environment(pool, Environment::Test).await;

    let mut browser = world.browser();
    let anonymous = browser.get("/api/v1/session").await;
    assert_eq!(anonymous.status, StatusCode::OK);
    assert_eq!(anonymous.json(), json!({ "authenticated": false }));
    assert_eq!(anonymous.headers[header::CACHE_CONTROL], "no-store");

    world.sign_in(&mut browser, None).await;
    let signed_in = browser.get("/api/v1/session").await;
    assert_eq!(signed_in.status, StatusCode::OK);
    assert_eq!(signed_in.json(), json!({ "authenticated": true }));
    assert_eq!(signed_in.headers[header::CACHE_CONTROL], "no-store");

    let mut forged = world.browser();
    forged
        .cookies
        .insert(SESSION_COOKIE.to_owned(), "never-issued".to_owned());
    let invalid = forged.get("/api/v1/session").await;
    assert_eq!(invalid.status, StatusCode::OK);
    assert_eq!(invalid.json(), json!({ "authenticated": false }));

    world.clock.advance(31 * DAY);
    let expired = browser.get("/api/v1/session").await;
    assert_eq!(expired.status, StatusCode::OK);
    assert_eq!(expired.json(), json!({ "authenticated": false }));
}

#[sqlx::test]
async fn logout_ends_the_session_and_leads_to_the_identity_service(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    assert_eq!(
        browser.call("team.list", json!({})).await.status,
        StatusCode::OK
    );
    let old_cookie = browser.cookies[SESSION_COOKIE].clone();

    let reply = browser.post("/auth/logout", Some(PUBLIC_URL), "").await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER);
    let target = url::Url::parse(reply.location()).unwrap();
    assert!(
        target.as_str().starts_with(&format!(
            "{}/protocol/openid-connect/logout",
            world.mock.issuer()
        )),
        "{target}"
    );
    let query: BTreeMap<_, _> = target.query_pairs().into_owned().collect();
    assert_eq!(query["post_logout_redirect_uri"], format!("{PUBLIC_URL}/"));
    assert_eq!(reply.headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(reply.headers[header::REFERRER_POLICY], "no-referrer");
    let cleared = reply.set_cookie(SESSION_COOKIE).expect("cookie is cleared");
    assert!(
        cleared.starts_with(&format!("{SESSION_COOKIE}=;")),
        "{cleared}"
    );
    assert!(cleared.contains("Max-Age=0"));
    assert_host_cookie_attributes(&cleared);
    assert_eq!(world.sessions().await, 0);

    assert_eq!(
        browser.call("team.list", json!({})).await.status,
        StatusCode::UNAUTHORIZED
    );
    let mut replay = world.browser();
    replay.cookies.insert(SESSION_COOKIE.to_owned(), old_cookie);
    assert_eq!(
        replay.call("team.list", json!({})).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        replay.get("/api/v1/session").await.json(),
        json!({ "authenticated": false })
    );
}

#[sqlx::test]
async fn logout_hands_the_stored_id_token_to_the_identity_service_which_ends_its_session(
    pool: PgPool,
) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;

    let reply = browser.post("/auth/logout", Some(PUBLIC_URL), "").await;

    let target = reply.location().to_owned();
    let query: BTreeMap<_, _> = url::Url::parse(&target)
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect();
    assert_eq!(query["id_token_hint"].split('.').count(), 3);
    let (status, location, _) = world.mock.follow_logout(&target).await;
    assert_eq!(status, StatusCode::FOUND);
    assert_eq!(location.as_deref(), Some(format!("{PUBLIC_URL}/").as_str()));
    assert_eq!(world.mock.ended_sessions(), ["sid-1"]);
}

#[sqlx::test]
async fn logout_of_a_session_without_a_stored_id_token_works_as_before(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    sqlx::query("UPDATE session SET id_token_ciphertext = NULL, id_token_nonce = NULL")
        .execute(&world.pool)
        .await
        .unwrap();

    let reply = browser.post("/auth/logout", Some(PUBLIC_URL), "").await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER);
    assert!(!reply.location().contains("id_token_hint"));
    assert!(reply.set_cookie(SESSION_COOKIE).is_some());
    assert_eq!(world.sessions().await, 0);
    let (status, location, body) = world.mock.follow_logout(reply.location()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(location, None);
    assert!(body.contains("Do you want to log out?"));
    assert!(world.mock.ended_sessions().is_empty());
}

#[sqlx::test]
async fn logout_never_writes_the_id_token_to_the_log(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    let buffer = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(buffer.clone())
        .finish();

    let reply = browser
        .post("/auth/logout", Some(PUBLIC_URL), "")
        .with_subscriber(subscriber)
        .await;

    let hint = url::Url::parse(reply.location())
        .unwrap()
        .query_pairs()
        .find(|(name, _)| name == "id_token_hint")
        .expect("the redirect carries the hint")
        .1
        .into_owned();
    let log = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
    assert!(!log.contains(&hint), "{log}");
    assert!(!log.contains(hint.split('.').nth(1).unwrap()), "{log}");
}

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for LogBuffer {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogBuffer {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[sqlx::test]
async fn logout_without_a_session_still_clears_the_cookie_and_redirects(pool: PgPool) {
    let world = World::new(pool).await;

    let reply = world
        .browser()
        .post("/auth/logout", Some(PUBLIC_URL), "")
        .await;

    assert_eq!(reply.status, StatusCode::SEE_OTHER);
    assert!(reply.location().starts_with(world.mock.issuer()));
    assert!(reply.set_cookie(SESSION_COOKIE).is_some());
}

#[sqlx::test]
async fn post_without_or_with_a_wrong_origin_is_403_and_changes_nothing(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    let body = json!({ "name": "Jugendchor" }).to_string();

    for origin in [
        None,
        Some("https://evil.example"),
        Some("http://chronos.test"),
        Some("https://chronos.test:8443"),
        Some("null"),
    ] {
        let reply = browser
            .post("/api/v1/operations/team.create", origin, &body)
            .await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{origin:?}");
        assert_eq!(reply.json()["code"], "invalid_origin", "{origin:?}");
        assert!(reply.json()["correlation_id"].is_string());

        let reply = browser.post("/auth/logout", origin, "").await;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{origin:?}");
        assert_eq!(reply.json()["code"], "invalid_origin", "{origin:?}");
    }

    let teams: i64 = sqlx::query_scalar("SELECT count(*) FROM team")
        .fetch_one(&world.pool)
        .await
        .unwrap();
    assert_eq!(teams, 0);
    assert_eq!(
        world.sessions().await,
        1,
        "the failed logout kept the session"
    );
    assert!(browser.cookies.contains_key(SESSION_COOKIE));
    let created = browser
        .post("/api/v1/operations/team.create", Some(PUBLIC_URL), &body)
        .await;
    assert_eq!(created.status, StatusCode::OK);
}

#[sqlx::test]
async fn origin_is_checked_before_the_session_and_the_operation_name(pool: PgPool) {
    let world = World::new(pool).await;

    let reply = world
        .browser()
        .post("/api/v1/operations/nope", None, "not json")
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
    assert_eq!(reply.json()["code"], "invalid_origin");
}

#[sqlx::test]
async fn reading_requests_need_no_origin(pool: PgPool) {
    let world = World::new(pool).await;

    let reply = world.browser().get("/api/v1/session").await;

    assert_eq!(reply.status, StatusCode::OK);
}

#[sqlx::test]
async fn the_instance_label_needs_no_session_in_production(pool: PgPool) {
    let world = World::new(pool).await;

    let reply = world.browser().get("/api/v1/instance").await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.json(),
        json!({ "label": "staging", "vapidPublicKey": VAPID_PUBLIC_KEY })
    );
    assert!(reply.set_cookies().is_empty());
    assert_eq!(world.sessions().await, 0);
}

const VAPID_PUBLIC_KEY: &str = "BPublicKeyForTests";

const BACKCHANNEL_LOGOUT: &str = "/auth/backchannel-logout";

impl Browser {
    /// Ruft den Back-Channel-Logout so auf, wie es der Identitätsdienst tut: ohne Cookie und
    /// ohne `Origin`.
    async fn backchannel_logout(&mut self, body: &str) -> Reply {
        let request = Request::builder()
            .method(Method::POST)
            .uri(BACKCHANNEL_LOGOUT)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        self.send(request, Body::from(body.to_owned())).await
    }
}

fn logout_form(token: &str) -> String {
    format!(
        "logout_token={}",
        url::form_urlencoded::byte_serialize(token.as_bytes()).collect::<String>()
    )
}

/// Ein Logout-Token für die Person `subject`, ohne `sid`.
fn subject_logout_token(mock: &MockIdentityService, subject: &str) -> String {
    let mut claims = mock.logout_token_claims("unused");
    let object = claims.as_object_mut().unwrap();
    object.remove("sid");
    object.insert("sub".into(), json!(subject));
    mock.sign(&claims)
}

#[sqlx::test]
async fn logout_token_with_sid_ends_that_session_only(pool: PgPool) {
    let world = World::new(pool).await;
    let mut phone = world.browser();
    world.sign_in(&mut phone, None).await;
    world.mock.set_user("user-1", "sid-laptop");
    let mut laptop = world.browser();
    world.sign_in(&mut laptop, None).await;
    assert_eq!(world.sessions().await, 2);
    let token = world.mock.sign(&world.mock.logout_token_claims("sid-1"));

    let reply = world
        .browser()
        .backchannel_logout(&logout_form(&token))
        .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(world.sessions().await, 1);
    assert_eq!(
        phone.call("team.list", json!({})).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        phone.get("/api/v1/session").await.json(),
        json!({ "authenticated": false })
    );
    assert_eq!(
        laptop.call("team.list", json!({})).await.status,
        StatusCode::OK,
        "the other session of the same person stays"
    );
}

#[sqlx::test]
async fn logout_token_with_only_sub_ends_all_sessions_of_the_person(pool: PgPool) {
    let world = World::new(pool).await;
    let mut phone = world.browser();
    world.sign_in(&mut phone, None).await;
    world.mock.set_user("user-1", "sid-laptop");
    let mut laptop = world.browser();
    world.sign_in(&mut laptop, None).await;
    world.mock.set_user("user-2", "sid-2");
    let mut other = world.browser();
    world.sign_in(&mut other, None).await;
    let token = subject_logout_token(&world.mock, "user-1");

    let reply = world
        .browser()
        .backchannel_logout(&logout_form(&token))
        .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(world.sessions().await, 1);
    for browser in [&mut phone, &mut laptop] {
        assert_eq!(
            browser.call("team.list", json!({})).await.status,
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(
        other.call("team.list", json!({})).await.status,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn the_same_logout_token_twice_answers_200_twice(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    let body = logout_form(&world.mock.sign(&world.mock.logout_token_claims("sid-1")));

    let first = world.browser().backchannel_logout(&body).await;
    let second = world.browser().backchannel_logout(&body).await;

    assert_eq!(first.status, StatusCode::OK);
    assert_eq!(second.status, StatusCode::OK);
    assert!(first.body.is_empty() && second.body.is_empty());
    assert_eq!(world.sessions().await, 0);
}

#[sqlx::test]
async fn logout_token_for_an_unknown_session_or_person_is_200(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;

    for token in [
        world
            .mock
            .sign(&world.mock.logout_token_claims("sid-unknown")),
        subject_logout_token(&world.mock, "user-unknown"),
    ] {
        let reply = world
            .browser()
            .backchannel_logout(&logout_form(&token))
            .await;
        assert_eq!(reply.status, StatusCode::OK);
    }
    assert_eq!(world.sessions().await, 1);
}

#[sqlx::test]
async fn invalid_logout_tokens_are_400_and_end_no_session(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    let valid = || world.mock.logout_token_claims("sid-1");
    let mut wrong_audience = valid();
    wrong_audience["aud"] = json!("another-client");
    let mut with_nonce = valid();
    with_nonce["nonce"] = json!("n");
    let mut without_events = valid();
    without_events.as_object_mut().unwrap().remove("events");
    let mut without_target = valid();
    without_target.as_object_mut().unwrap().remove("sid");
    let wrong_signature = world.mock.sign_with(
        MockKey::RsaB,
        KidMode::Fixed(MockKey::RsaA.kid().to_owned()),
        &valid(),
    );
    let tokens = [
        ("wrong signature", wrong_signature),
        ("wrong audience", world.mock.sign(&wrong_audience)),
        ("nonce present", world.mock.sign(&with_nonce)),
        ("events missing", world.mock.sign(&without_events)),
        ("sid and sub missing", world.mock.sign(&without_target)),
        ("not a token", "garbage".to_owned()),
        ("empty", String::new()),
    ];

    for (label, token) in &tokens {
        let reply = world
            .browser()
            .backchannel_logout(&logout_form(token))
            .await;

        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{label}");
        assert!(reply.body.is_empty(), "{label}");
        assert_eq!(reply.headers[header::CACHE_CONTROL], "no-store", "{label}");
        assert_eq!(world.sessions().await, 1, "{label}");
    }
    assert_eq!(
        browser.call("team.list", json!({})).await.status,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn malformed_logout_requests_are_400_and_end_no_session(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    let token = world.mock.sign(&world.mock.logout_token_claims("sid-1"));
    let field = logout_form(&token);

    let missing = world.browser().backchannel_logout("").await;
    let other_field = world
        .browser()
        .backchannel_logout(&format!("token={token}"))
        .await;
    let repeated = world
        .browser()
        .backchannel_logout(&format!("{field}&{field}"))
        .await;
    let too_large = world
        .browser()
        .backchannel_logout(&format!("logout_token={}", "a".repeat(64 * 1024)))
        .await;
    let json_body = world
        .browser()
        .post(
            BACKCHANNEL_LOGOUT,
            None,
            &json!({ "logout_token": token }).to_string(),
        )
        .await;
    let no_content_type = world
        .browser()
        .send(
            Request::builder()
                .method(Method::POST)
                .uri(BACKCHANNEL_LOGOUT),
            Body::from(field.clone()),
        )
        .await;

    for (label, reply) in [
        ("missing", missing),
        ("other field", other_field),
        ("repeated", repeated),
        ("too large", too_large),
        ("json body", json_body),
        ("no content type", no_content_type),
    ] {
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{label}");
        assert!(reply.body.is_empty(), "{label}");
        assert_eq!(reply.headers[header::CACHE_CONTROL], "no-store", "{label}");
    }
    assert_eq!(world.sessions().await, 1);
}

#[sqlx::test]
async fn logout_answer_is_no_store_and_carries_no_token_content(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    let token = world.mock.sign(&world.mock.logout_token_claims("sid-1"));

    let reply = world
        .browser()
        .backchannel_logout(&logout_form(&token))
        .await;

    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.headers[header::CACHE_CONTROL], "no-store");
    assert!(reply.body.is_empty());
    assert!(reply.set_cookies().is_empty());
    let headers = format!("{:?}", reply.headers);
    assert!(
        !headers.contains(&token) && !headers.contains("sid-1"),
        "{headers}"
    );
}

#[sqlx::test]
async fn logout_endpoint_ignores_a_foreign_origin_and_needs_no_cookie(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    let token = world.mock.sign(&world.mock.logout_token_claims("sid-1"));
    let request = || {
        Request::builder()
            .method(Method::POST)
            .uri(BACKCHANNEL_LOGOUT)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header(header::ORIGIN, "https://evil.example")
    };

    let foreign_origin = world
        .browser()
        .send(request(), Body::from(logout_form(&token)))
        .await;

    assert_eq!(foreign_origin.status, StatusCode::OK);
    assert_eq!(world.sessions().await, 0);
}

#[sqlx::test]
async fn logout_only_accepts_post(pool: PgPool) {
    let world = World::new(pool).await;

    let reply = world.browser().get(BACKCHANNEL_LOGOUT).await;

    assert_eq!(reply.status, StatusCode::METHOD_NOT_ALLOWED);
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
struct ProbeParams {}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
struct Probed {
    reached: bool,
}

/// Nur für den Betreiber ausführbar; belegt, dass die Sitzung das Merkmal bis in den Rahmen trägt.
struct OperatorProbe;

impl Operation for OperatorProbe {
    type Params = ProbeParams;
    type Output = Probed;
    const NAME: &'static str = "auth_probe.operator_only";
    const DESCRIPTION: &'static str = "Test operation reserved for the operator.";
    const MODE: Mode = Mode::Read;

    fn scope(_params: &ProbeParams) -> Scope {
        Scope::Operator
    }

    async fn run(_ctx: &mut Context<'_>, _params: ProbeParams) -> Result<Probed, Error> {
        Ok(Probed { reached: true })
    }
}
register_operation!(OperatorProbe);

const OPERATOR_ROLE: &str = "chronos-operator";

async fn probe_as(world: &World, roles: &[&str]) -> Reply {
    world.mock.set_roles("user-1", roles);
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;
    browser.call("auth_probe.operator_only", json!({})).await
}

#[sqlx::test]
async fn the_operator_role_makes_the_session_an_operator(pool: PgPool) {
    let world = World::new(pool).await;

    let reply = probe_as(&world, &[OPERATOR_ROLE]).await;

    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.json());
    assert_eq!(reply.json(), json!({ "reached": true }));
}

#[sqlx::test]
async fn without_the_role_an_operator_operation_is_not_found(pool: PgPool) {
    for roles in [&[][..], &["chronos-editor"][..]] {
        let world = World::new(pool.clone()).await;
        let reply = probe_as(&world, roles).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{roles:?}");
        assert_eq!(reply.json()["code"], "not_found");
    }
}

#[sqlx::test]
async fn a_login_without_a_roles_claim_is_no_operator(pool: PgPool) {
    let world = World::new(pool).await;
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;

    let reply = browser.call("auth_probe.operator_only", json!({})).await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn the_configured_role_name_decides(pool: PgPool) {
    let world = World::build(pool, Environment::Production, Some("betrieb")).await;

    let default_name = probe_as(&world, &[OPERATOR_ROLE]).await;
    let configured = probe_as(&world, &["betrieb"]).await;

    assert_eq!(default_name.status, StatusCode::NOT_FOUND);
    assert_eq!(configured.status, StatusCode::OK);
}

#[sqlx::test]
async fn the_session_endpoint_does_not_reveal_the_operator_role(pool: PgPool) {
    let world = World::new(pool).await;
    world.mock.set_roles("user-1", &[OPERATOR_ROLE]);
    let mut browser = world.browser();
    world.sign_in(&mut browser, None).await;

    let reply = browser.get("/api/v1/session").await;

    assert_eq!(reply.json(), json!({ "authenticated": true }));
}
