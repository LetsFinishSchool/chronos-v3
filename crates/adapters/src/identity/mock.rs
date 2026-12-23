//! Mock identity service for tests (`test-support`): a small OIDC provider on a free local port.
//!
//! It replaces Keycloak in all tests and is not part of the production binary.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use ring::digest::{SHA256, digest};
use ring::rand::SystemRandom;
use ring::signature::{self, EcdsaKeyPair, KeyPair, RsaKeyPair};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use uuid::Uuid;

use super::{LoginRequest, OidcConfig, Secret};

pub const CLIENT_ID: &str = "chronos";
pub const CLIENT_SECRET: &str = "mock-client-secret";
const BACKCHANNEL_LOGOUT_EVENT: &str = "http://schemas.openid.net/event/backchannel-logout";
const RSA_A: &[u8] = include_bytes!("../../testdata/rsa-a.pk8.der");
const RSA_B: &[u8] = include_bytes!("../../testdata/rsa-b.pk8.der");

/// Signing keys of the mock. `RsaA` is published at the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MockKey {
    RsaA,
    RsaB,
    Ec,
}

impl MockKey {
    pub fn kid(self) -> &'static str {
        match self {
            Self::RsaA => "mock-rsa-a",
            Self::RsaB => "mock-rsa-b",
            Self::Ec => "mock-ec",
        }
    }
}

/// How the `kid` header of a token is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KidMode {
    /// The key's own `kid`.
    Own,
    Missing,
    Fixed(String),
}

/// Failure the token endpoint answers with, for both grants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    InvalidGrant,
    ServerError,
    /// Answers after a delay far beyond any client timeout.
    Timeout,
}

type ClaimsTweak = Arc<dyn Fn(&mut Value) + Send + Sync>;

struct Code {
    sub: String,
    sid: String,
    nonce: String,
    challenge: String,
    redirect_uri: String,
}

struct RefreshEntry {
    sub: String,
    sid: String,
    /// Replaced by rotation; presenting it again is a reuse.
    spent: bool,
}

struct Inner {
    issuer: String,
    user: (String, String),
    /// Roles per subject, put into the `roles` claim of every ID token issued for it.
    roles: HashMap<String, Vec<String>>,
    codes: HashMap<String, Code>,
    refresh_tokens: HashMap<String, RefreshEntry>,
    published: Vec<MockKey>,
    active: MockKey,
    id_token_signer: (MockKey, KidMode),
    id_token_tweak: Option<ClaimsTweak>,
    /// The refresh grant answers without `id_token`.
    refresh_without_id_token: bool,
    /// Raw ID tokens issued so far, mapped to their `sid`: what `id_token_hint` is checked against.
    issued_id_tokens: HashMap<String, String>,
    /// `sid`s the logout endpoint ended without asking (valid `id_token_hint`).
    ended_sessions: Vec<String>,
    fault: Option<Fault>,
    discovery_down: bool,
    discovery_requests: usize,
    jwks_requests: usize,
    token_requests: usize,
}

struct Keys {
    rsa_a: RsaKeyPair,
    rsa_b: RsaKeyPair,
    ec: EcdsaKeyPair,
}

#[derive(Clone)]
struct App {
    inner: Arc<Mutex<Inner>>,
    keys: Arc<Keys>,
}

pub struct MockIdentityService {
    app: App,
    issuer: String,
    server: JoinHandle<()>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn b64(bytes: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Reads modulus and exponent from a DER `RSAPublicKey` (`SEQUENCE { INTEGER n, INTEGER e }`).
fn rsa_components(der: &[u8]) -> (&[u8], &[u8]) {
    fn element(input: &[u8]) -> (&[u8], &[u8]) {
        let length_bytes = if input[1] & 0x80 == 0 {
            0
        } else {
            usize::from(input[1] & 0x7f)
        };
        let (length, start) = if length_bytes == 0 {
            (usize::from(input[1]), 2)
        } else {
            let length = input[2..2 + length_bytes]
                .iter()
                .fold(0_usize, |acc, byte| (acc << 8) | usize::from(*byte));
            (length, 2 + length_bytes)
        };
        (&input[start..start + length], &input[start + length..])
    }
    let (sequence, _) = element(der);
    let (n, rest) = element(sequence);
    let (e, _) = element(rest);
    let strip =
        |integer: &'_ [u8]| -> usize { integer.iter().take_while(|byte| **byte == 0).count() };
    (&n[strip(n)..], &e[strip(e)..])
}

impl Keys {
    fn generate() -> Self {
        let rng = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&signature::ECDSA_P256_SHA256_FIXED_SIGNING, &rng)
            .expect("EC key generation works");
        Self {
            rsa_a: RsaKeyPair::from_pkcs8(RSA_A).expect("test key A parses"),
            rsa_b: RsaKeyPair::from_pkcs8(RSA_B).expect("test key B parses"),
            ec: EcdsaKeyPair::from_pkcs8(
                &signature::ECDSA_P256_SHA256_FIXED_SIGNING,
                pkcs8.as_ref(),
                &rng,
            )
            .expect("generated EC key parses"),
        }
    }

    fn rsa(&self, key: MockKey) -> Option<&RsaKeyPair> {
        match key {
            MockKey::RsaA => Some(&self.rsa_a),
            MockKey::RsaB => Some(&self.rsa_b),
            MockKey::Ec => None,
        }
    }

    fn jwk(&self, key: MockKey) -> Value {
        if let Some(pair) = self.rsa(key) {
            let (n, e) = rsa_components(pair.public().as_ref());
            json!({
                "kty": "RSA", "use": "sig", "alg": "RS256", "kid": key.kid(),
                "n": b64(n), "e": b64(e),
            })
        } else {
            let point = self.ec.public_key().as_ref();
            json!({
                "kty": "EC", "use": "sig", "alg": "ES256", "crv": "P-256", "kid": key.kid(),
                "x": b64(&point[1..33]),
                "y": b64(&point[33..65]),
            })
        }
    }

    fn sign(&self, key: MockKey, kid: &KidMode, claims: &Value) -> String {
        let alg = if key == MockKey::Ec { "ES256" } else { "RS256" };
        let mut header = json!({ "alg": alg, "typ": "JWT" });
        match kid {
            KidMode::Own => header["kid"] = json!(key.kid()),
            KidMode::Fixed(kid) => header["kid"] = json!(kid),
            KidMode::Missing => {}
        }
        let input = format!("{}.{}", b64(header.to_string()), b64(claims.to_string()));
        let signature = if let Some(pair) = self.rsa(key) {
            let mut out = vec![0_u8; pair.public().modulus_len()];
            pair.sign(
                &signature::RSA_PKCS1_SHA256,
                &SystemRandom::new(),
                input.as_bytes(),
                &mut out,
            )
            .expect("RSA signing works");
            out
        } else {
            self.ec
                .sign(&SystemRandom::new(), input.as_bytes())
                .expect("EC signing works")
                .as_ref()
                .to_vec()
        };
        format!("{input}.{}", b64(signature))
    }
}

impl MockIdentityService {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a free port exists");
        let issuer = format!(
            "http://{}/realms/chronos",
            listener.local_addr().expect("listener has an address")
        );
        let app = App {
            inner: Arc::new(Mutex::new(Inner {
                issuer: issuer.clone(),
                user: ("user-1".into(), "sid-1".into()),
                roles: HashMap::new(),
                codes: HashMap::new(),
                refresh_tokens: HashMap::new(),
                published: vec![MockKey::RsaA],
                active: MockKey::RsaA,
                id_token_signer: (MockKey::RsaA, KidMode::Own),
                id_token_tweak: None,
                refresh_without_id_token: false,
                issued_id_tokens: HashMap::new(),
                ended_sessions: Vec::new(),
                fault: None,
                discovery_down: false,
                discovery_requests: 0,
                jwks_requests: 0,
                token_requests: 0,
            })),
            keys: Arc::new(Keys::generate()),
        };
        let router = Router::new()
            .route(
                "/realms/chronos/.well-known/openid-configuration",
                get(discovery),
            )
            .route(
                "/realms/chronos/protocol/openid-connect/auth",
                get(authorize),
            )
            .route("/realms/chronos/protocol/openid-connect/token", post(token))
            .route("/realms/chronos/protocol/openid-connect/certs", get(jwks))
            .route(
                "/realms/chronos/protocol/openid-connect/logout",
                get(logout),
            )
            .with_state(app.clone());
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });
        Self {
            app,
            issuer,
            server,
        }
    }

    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// Client configuration for the mock: short timeout, no JWKS cooldown.
    pub fn config(&self) -> OidcConfig {
        let mut config = OidcConfig::new(&self.issuer, CLIENT_ID);
        config.client_secret = Some(Secret::new(CLIENT_SECRET));
        config.request_timeout = Duration::from_millis(500);
        config.jwks_refresh_cooldown = Duration::ZERO;
        config
    }

    fn with<T>(&self, change: impl FnOnce(&mut Inner) -> T) -> T {
        change(&mut self.app.inner.lock().expect("mock state is not poisoned"))
    }

    /// `sid`s ended by a logout request with a valid `id_token_hint`.
    pub fn ended_sessions(&self) -> Vec<String> {
        self.with(|inner| inner.ended_sessions.clone())
    }

    /// The user the next `authorize` logs in.
    pub fn set_user(&self, subject: &str, session_id: &str) {
        self.with(|inner| inner.user = (subject.into(), session_id.into()));
    }

    /// Roles of `subject`; the ID tokens of its logins and refreshes carry them as `roles`.
    /// Without a call the claim is missing.
    pub fn set_roles(&self, subject: &str, roles: &[&str]) {
        self.with(|inner| {
            inner.roles.insert(
                subject.into(),
                roles.iter().map(|role| (*role).to_owned()).collect(),
            );
        });
    }

    /// Makes `key` the one new tokens are signed with and the only one published (key rotation).
    pub fn rotate_to(&self, key: MockKey) {
        self.with(|inner| {
            inner.active = key;
            inner.published = vec![key];
            inner.id_token_signer = (key, KidMode::Own);
        });
    }

    /// Replaces the set of keys the JWKS endpoint publishes.
    pub fn publish_keys(&self, keys: &[MockKey]) {
        self.with(|inner| inner.published = keys.to_vec());
    }

    /// Chooses key and `kid` handling for ID tokens issued by the token endpoint.
    pub fn set_id_token_signer(&self, key: MockKey, kid: KidMode) {
        self.with(|inner| inner.id_token_signer = (key, kid));
    }

    /// Changes the claims of every ID token the token endpoint issues from now on.
    pub fn tweak_id_token(&self, tweak: impl Fn(&mut Value) + Send + Sync + 'static) {
        self.with(|inner| inner.id_token_tweak = Some(Arc::new(tweak)));
    }

    /// Makes refreshes answer without an ID token (the refresh token is rotated nevertheless).
    pub fn set_refresh_without_id_token(&self, without: bool) {
        self.with(|inner| inner.refresh_without_id_token = without);
    }

    pub fn set_fault(&self, fault: Option<Fault>) {
        self.with(|inner| inner.fault = fault);
    }

    /// Makes discovery answer 503, like an identity service that is down at startup.
    pub fn set_discovery_down(&self, down: bool) {
        self.with(|inner| inner.discovery_down = down);
    }

    pub fn discovery_requests(&self) -> usize {
        self.with(|inner| inner.discovery_requests)
    }

    pub fn jwks_requests(&self) -> usize {
        self.with(|inner| inner.jwks_requests)
    }

    /// Claims of a valid ID token for `nonce`; tests change single claims and sign the result.
    pub fn id_token_claims(&self, subject: &str, session_id: &str, nonce: &str) -> Value {
        let issued = now();
        json!({
            "iss": self.issuer, "aud": CLIENT_ID, "sub": subject, "sid": session_id,
            "nonce": nonce, "iat": issued, "exp": issued + 300,
        })
    }

    /// Claims of a valid back-channel logout token for `session_id` (no `sub`).
    pub fn logout_token_claims(&self, session_id: &str) -> Value {
        let issued = now();
        json!({
            "iss": self.issuer, "aud": CLIENT_ID, "iat": issued, "exp": issued + 120,
            "jti": Uuid::new_v4().to_string(), "sid": session_id,
            "events": { BACKCHANNEL_LOGOUT_EVENT: {} },
        })
    }

    /// Does what the browser does at the end-session URL: returns the status, the `Location` (if
    /// any) and the body of the answer, without following the redirect.
    pub async fn follow_logout(&self, url: &str) -> (StatusCode, Option<String>, String) {
        let response = super::client::http_client(Duration::from_secs(5))
            .expect("client builds")
            .get(url)
            .send()
            .await
            .expect("mock answers");
        let status = response.status();
        let location = response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        (status, location, response.text().await.unwrap_or_default())
    }

    /// Signs `claims` with the currently active key.
    pub fn sign(&self, claims: &Value) -> String {
        self.sign_with(self.with(|inner| inner.active), KidMode::Own, claims)
    }

    pub fn sign_with(&self, key: MockKey, kid: KidMode, claims: &Value) -> String {
        self.app.keys.sign(key, &kid, claims)
    }

    /// Does what the browser does: calls `authorize` with the login URL and returns the query
    /// of the callback URL (`code=…&state=…`).
    pub async fn follow_login(&self, request: &LoginRequest) -> String {
        let response = super::client::http_client(Duration::from_secs(5))
            .expect("client builds")
            .get(&request.url)
            .send()
            .await
            .expect("mock answers");
        assert!(
            response.status().is_redirection(),
            "authorize answered {}",
            response.status()
        );
        let location = response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .expect("redirect has a location");
        url::Url::parse(location)
            .expect("location is a URL")
            .query()
            .expect("location has a query")
            .to_owned()
    }
}

impl Drop for MockIdentityService {
    fn drop(&mut self) {
        self.server.abort();
    }
}

fn json_error(status: StatusCode, error: &str, description: &str) -> Response {
    (
        status,
        Json(json!({ "error": error, "error_description": description })),
    )
        .into_response()
}

async fn discovery(State(app): State<App>) -> Response {
    let mut inner = app.inner.lock().expect("mock state is not poisoned");
    inner.discovery_requests += 1;
    if inner.discovery_down {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let base = format!("{}/protocol/openid-connect", inner.issuer);
    Json(json!({
        "issuer": inner.issuer,
        "authorization_endpoint": format!("{base}/auth"),
        "token_endpoint": format!("{base}/token"),
        "jwks_uri": format!("{base}/certs"),
        "end_session_endpoint": format!("{base}/logout"),
    }))
    .into_response()
}

/// Like Keycloak's RP-initiated logout: a known `id_token_hint` ends the session and redirects
/// without asking, anything else shows the confirmation page.
async fn logout(State(app): State<App>, Query(query): Query<HashMap<String, String>>) -> Response {
    let mut inner = app.inner.lock().expect("mock state is not poisoned");
    let sid = query
        .get("id_token_hint")
        .and_then(|hint| inner.issued_id_tokens.get(hint))
        .cloned();
    let target = query
        .get("post_logout_redirect_uri")
        .filter(|_| query.get("client_id").map(String::as_str) == Some(CLIENT_ID));
    match (sid, target) {
        (Some(sid), Some(target)) => {
            inner.ended_sessions.push(sid);
            (StatusCode::FOUND, [(header::LOCATION, target.as_str())]).into_response()
        }
        _ => (
            StatusCode::OK,
            "<html><body><h1>Logging out</h1><p>Do you want to log out?</p></body></html>",
        )
            .into_response(),
    }
}

async fn jwks(State(app): State<App>) -> Response {
    let mut inner = app.inner.lock().expect("mock state is not poisoned");
    inner.jwks_requests += 1;
    let keys: Vec<Value> = inner
        .published
        .iter()
        .map(|key| app.keys.jwk(*key))
        .collect();
    Json(json!({ "keys": keys })).into_response()
}

async fn authorize(
    State(app): State<App>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let get = |name: &str| query.get(name).map(String::as_str).unwrap_or_default();
    if get("response_type") != "code"
        || get("client_id") != CLIENT_ID
        || get("code_challenge_method") != "S256"
        || get("code_challenge").is_empty()
        || get("state").is_empty()
        || get("nonce").is_empty()
        || get("redirect_uri").is_empty()
    {
        return json_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "authorization request is incomplete",
        );
    }
    let code = Uuid::new_v4().to_string();
    let mut inner = app.inner.lock().expect("mock state is not poisoned");
    let (sub, sid) = inner.user.clone();
    inner.codes.insert(
        code.clone(),
        Code {
            sub,
            sid,
            nonce: get("nonce").into(),
            challenge: get("code_challenge").into(),
            redirect_uri: get("redirect_uri").into(),
        },
    );
    let mut location = url::Url::parse(get("redirect_uri")).expect("redirect_uri is a URL");
    location
        .query_pairs_mut()
        .append_pair("code", &code)
        .append_pair("state", get("state"));
    (
        StatusCode::FOUND,
        [(header::LOCATION, location.to_string())],
    )
        .into_response()
}

fn client_authenticated(headers: &HeaderMap) -> bool {
    let expected = format!(
        "Basic {}",
        STANDARD.encode(format!("{CLIENT_ID}:{CLIENT_SECRET}"))
    );
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        == Some(expected.as_str())
}

async fn token(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let fault = {
        let mut inner = app.inner.lock().expect("mock state is not poisoned");
        inner.token_requests += 1;
        inner.fault
    };
    match fault {
        Some(Fault::ServerError) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        Some(Fault::InvalidGrant) => {
            return json_error(
                StatusCode::BAD_REQUEST,
                "invalid_grant",
                "Token is not active",
            );
        }
        Some(Fault::Timeout) => tokio::time::sleep(Duration::from_secs(30)).await,
        None => {}
    }
    if !client_authenticated(&headers) {
        return json_error(
            StatusCode::UNAUTHORIZED,
            "invalid_client",
            "Invalid client credentials",
        );
    }
    let get = |name: &str| form.get(name).map(String::as_str).unwrap_or_default();
    let is_refresh = get("grant_type") == "refresh_token";
    let mut inner = app.inner.lock().expect("mock state is not poisoned");
    let (sub, sid, nonce) = match get("grant_type") {
        "authorization_code" => {
            let Some(code) = inner.codes.remove(get("code")) else {
                return json_error(StatusCode::BAD_REQUEST, "invalid_grant", "Code not valid");
            };
            let verifier_ok =
                b64(digest(&SHA256, get("code_verifier").as_bytes())) == code.challenge;
            if !verifier_ok || code.redirect_uri != get("redirect_uri") {
                return json_error(
                    StatusCode::BAD_REQUEST,
                    "invalid_grant",
                    "PKCE verification failed",
                );
            }
            (code.sub, code.sid, Some(code.nonce))
        }
        "refresh_token" => {
            let Some(entry) = inner.refresh_tokens.get_mut(get("refresh_token")) else {
                return json_error(
                    StatusCode::BAD_REQUEST,
                    "invalid_grant",
                    "Invalid refresh token",
                );
            };
            if entry.spent {
                let sid = entry.sid.clone();
                inner.refresh_tokens.retain(|_, entry| entry.sid != sid);
                return json_error(
                    StatusCode::BAD_REQUEST,
                    "invalid_grant",
                    "Refresh token already used",
                );
            }
            entry.spent = true;
            (entry.sub.clone(), entry.sid.clone(), None)
        }
        _ => {
            return json_error(
                StatusCode::BAD_REQUEST,
                "unsupported_grant_type",
                "grant type",
            );
        }
    };
    let refresh_token = Uuid::new_v4().to_string();
    inner.refresh_tokens.insert(
        refresh_token.clone(),
        RefreshEntry {
            sub: sub.clone(),
            sid: sid.clone(),
            spent: false,
        },
    );
    let issued = now();
    let mut claims = json!({
        "iss": inner.issuer, "aud": CLIENT_ID, "sub": sub, "sid": sid,
        "iat": issued, "exp": issued + 300,
    });
    if let Some(nonce) = nonce {
        claims["nonce"] = json!(nonce);
    }
    if let Some(roles) = inner.roles.get(&sub) {
        claims["roles"] = json!(roles);
    }
    if let Some(tweak) = &inner.id_token_tweak {
        tweak(&mut claims);
    }
    let (key, kid) = inner.id_token_signer.clone();
    let id_token = app.keys.sign(key, &kid, &claims);
    inner.issued_id_tokens.insert(id_token.clone(), sid.clone());
    let mut answer = json!({
        "access_token": Uuid::new_v4().to_string(),
        "token_type": "Bearer",
        "id_token": id_token,
        "refresh_token": refresh_token,
    });
    if is_refresh && inner.refresh_without_id_token {
        answer
            .as_object_mut()
            .expect("answer is an object")
            .remove("id_token");
    }
    Json(answer).into_response()
}
