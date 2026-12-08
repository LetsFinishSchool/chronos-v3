//! Anmeldung, Abmeldung und Sitzung über HTTP (#158) gegen echtes PostgreSQL und den Mock des
//! Identitätsdienstes. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode, header};
use chronos_adapters::identity::mock::{Fault, MockIdentityService};
use chronos_adapters::identity::{LoginRequest, OidcClient, Secret};
use chronos_core::session::{KEY_LEN, SessionKeys, SessionStore};
use chronos_core::{Environment, Frame};
// Bindet `chronos-domain` ein, damit die Team-Operationen im Verzeichnis der Operationen stehen.
use chronos_domain as _;
use sqlx::PgPool;
use tower::ServiceExt;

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
        let app = chronos_web::router(
            Path::new(NO_FRONTEND),
            Frame::new(pool.clone(), environment),
            Some(auth),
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
        sqlx::query_scalar("SELECT count(*) FROM person")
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
}

impl Reply {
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
        let reply = Reply {
            status: response.status(),
            headers: response.headers().clone(),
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
    assert!(browser.cookies.contains_key(SESSION_COOKIE));
    assert!(!browser.cookies.contains_key(LOGIN_COOKIE));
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
