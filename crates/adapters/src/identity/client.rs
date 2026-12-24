//! OIDC client with a thin, own implementation on `reqwest` and `ring`.
//!
//! Why not `openidconnect`: it depends on the `rsa` crate (RUSTSEC-2023-0071, see
//! `wiki/concepts/sqlx-und-rsa-advisory.md`) and on `oauth2`; this client needs three
//! endpoints and two signature algorithms.

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use ring::digest::{SHA256, digest};
use ring::rand::{SecureRandom, SystemRandom};
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::{Mutex, RwLock};
use url::Url;

use super::error::{IdentityError, RefreshError, TokenError};
use super::jwt::{UnverifiedToken, VerifyingKey};
use super::{IdentityProvider, Login, LoginRequest, LogoutTarget, Refreshed, Secret};

const BACKCHANNEL_LOGOUT_EVENT: &str = "http://schemas.openid.net/event/backchannel-logout";

#[derive(Debug, Clone)]
pub struct OidcConfig {
    /// Issuer URL; the discovery document lives below it and its `issuer` must equal it.
    pub issuer: String,
    pub client_id: String,
    pub client_secret: Option<Secret>,
    /// Applies to every request to the identity service.
    pub request_timeout: Duration,
    /// Tolerance for `exp` and `iat` against clock differences.
    pub leeway: Duration,
    /// Minimum time between two JWKS download attempts, so unknown `kid`s cannot force one per
    /// request. A key rotation right after a download is only picked up once it has passed.
    pub jwks_refresh_cooldown: Duration,
}

impl OidcConfig {
    pub fn new(issuer: impl Into<String>, client_id: impl Into<String>) -> Self {
        Self {
            issuer: issuer.into(),
            client_id: client_id.into(),
            client_secret: None,
            request_timeout: Duration::from_secs(5),
            leeway: Duration::from_secs(60),
            jwks_refresh_cooldown: Duration::from_secs(30),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Discovery {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
    jwks_uri: String,
    end_session_endpoint: Option<String>,
}

/// Last JWKS download attempt.
#[derive(Clone, Copy)]
struct Reload {
    at: Instant,
    succeeded: bool,
}

/// Retry delay after a failed download, so an outage is not hammered but recovers quickly.
const FAILED_RELOAD_RETRY: Duration = Duration::from_secs(5);

pub struct OidcClient {
    config: OidcConfig,
    http: reqwest::Client,
    random: SystemRandom,
    discovery: RwLock<Option<Arc<Discovery>>>,
    keys: RwLock<Vec<VerifyingKey>>,
    /// Serializes JWKS reloads and remembers the last attempt, successful or not.
    last_reload: Mutex<Option<Reload>>,
}

#[derive(Deserialize)]
struct TokenResponse {
    id_token: Option<String>,
    refresh_token: Option<String>,
}

#[derive(Deserialize)]
struct OAuthError {
    error: String,
    error_description: Option<String>,
}

/// Outcome of a request to the token endpoint, before callers map it to their error type.
enum TokenFailure {
    Unavailable,
    InvalidGrant { reused: bool },
    Other(String),
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

pub(super) fn http_client(timeout: Duration) -> Result<reqwest::Client, IdentityError> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| IdentityError::Configuration("TLS setup failed"))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    reqwest::Client::builder()
        .use_preconfigured_tls(tls)
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| IdentityError::Configuration("HTTP client setup failed"))
}

impl OidcClient {
    /// Creates the client without any network access: an unreachable identity service at
    /// startup must not stop the process, discovery runs on first use and is retried.
    pub fn new(config: OidcConfig) -> Result<Self, IdentityError> {
        Url::parse(&config.issuer)
            .map_err(|_| IdentityError::Configuration("issuer is not a URL"))?;
        Ok(Self {
            http: http_client(config.request_timeout)?,
            config,
            random: SystemRandom::new(),
            discovery: RwLock::new(None),
            keys: RwLock::new(Vec::new()),
            last_reload: Mutex::new(None),
        })
    }

    fn random_token(&self, bytes: usize) -> Result<String, IdentityError> {
        let mut buffer = vec![0_u8; bytes];
        self.random
            .fill(&mut buffer)
            .map_err(|_| IdentityError::Configuration("no randomness available"))?;
        Ok(URL_SAFE_NO_PAD.encode(buffer))
    }

    async fn get_json(&self, url: &str) -> Result<Vec<u8>, IdentityError> {
        let response = self.http.get(url).send().await.map_err(|error| {
            tracing::debug!(%url, timeout = error.is_timeout(), "identity request failed");
            IdentityError::Unavailable
        })?;
        let status = response.status();
        if !status.is_success() {
            tracing::debug!(%url, status = status.as_u16(), "identity request answered with an error");
            return Err(IdentityError::Unavailable);
        }
        response
            .bytes()
            .await
            .map(|bytes| bytes.to_vec())
            .map_err(|_| IdentityError::Unavailable)
    }

    async fn discovery(&self) -> Result<Arc<Discovery>, IdentityError> {
        if let Some(cached) = self.discovery.read().await.as_ref() {
            return Ok(Arc::clone(cached));
        }
        let url = format!(
            "{}/.well-known/openid-configuration",
            self.config.issuer.trim_end_matches('/')
        );
        let document: Discovery = serde_json::from_slice(&self.get_json(&url).await?)
            .map_err(|_| IdentityError::InvalidResponse("discovery document"))?;
        if document.issuer != self.config.issuer {
            return Err(IdentityError::InvalidResponse("discovery issuer differs"));
        }
        let document = Arc::new(document);
        *self.discovery.write().await = Some(Arc::clone(&document));
        tracing::debug!("identity discovery document cached");
        Ok(document)
    }

    /// Finds the key for `kid`; on a miss reloads the JWKS (rotation), at most once per cooldown.
    ///
    /// Failed attempts count, too (with a shorter delay), so tokens with random `kid`s cannot make
    /// an outage worse. A failed download is `Unavailable`, not a refused token (soft outage,
    /// ADR-008). Known keys never wait for a download, unknown ones wait for a running reload.
    async fn key_for(&self, kid: &str) -> Result<VerifyingKey, IdentityError> {
        let lookup = |keys: &[VerifyingKey]| keys.iter().find(|key| key.kid == kid).cloned();
        let unknown = || IdentityError::InvalidToken(TokenError::UnknownKey);
        if let Some(key) = lookup(&self.keys.read().await) {
            return Ok(key);
        }
        let mut last_reload = self.last_reload.lock().await;
        if let Some(key) = lookup(&self.keys.read().await) {
            return Ok(key);
        }
        if let Some(reload) = *last_reload {
            let wait = if reload.succeeded {
                self.config.jwks_refresh_cooldown
            } else {
                self.config.jwks_refresh_cooldown.min(FAILED_RELOAD_RETRY)
            };
            if reload.at.elapsed() < wait {
                return Err(if reload.succeeded {
                    unknown()
                } else {
                    IdentityError::Unavailable
                });
            }
        }
        let downloaded = self.download_keys().await;
        *last_reload = Some(Reload {
            at: Instant::now(),
            succeeded: downloaded.is_ok(),
        });
        let keys = downloaded?;
        let found = lookup(&keys).ok_or_else(unknown);
        *self.keys.write().await = keys;
        found
    }

    async fn download_keys(&self) -> Result<Vec<VerifyingKey>, IdentityError> {
        let discovery = self.discovery().await?;
        let document = self.get_json(&discovery.jwks_uri).await?;
        let keys = VerifyingKey::parse_set(&document)
            .filter(|keys| !keys.is_empty())
            .ok_or(IdentityError::InvalidResponse("signing keys"))?;
        tracing::debug!(keys = keys.len(), "identity signing keys reloaded");
        Ok(keys)
    }

    async fn verified_claims(&self, token: &str) -> Result<Value, IdentityError> {
        let unverified = UnverifiedToken::parse(token)?;
        let key = self.key_for(&unverified.kid).await?;
        let claims = unverified.verify(&key)?;
        self.check_common_claims(&claims)?;
        Ok(claims)
    }

    fn check_common_claims(&self, claims: &Value) -> Result<(), TokenError> {
        if claims.get("iss").and_then(Value::as_str) != Some(self.config.issuer.as_str()) {
            return Err(TokenError::Issuer);
        }
        let client_id = self.config.client_id.as_str();
        let audience_ok = match claims.get("aud") {
            Some(Value::String(aud)) => {
                aud == client_id
                    && claims
                        .get("azp")
                        .is_none_or(|azp| azp.as_str() == Some(client_id))
            }
            Some(Value::Array(auds)) => {
                auds.iter().any(|aud| aud.as_str() == Some(client_id))
                    && (auds.len() == 1
                        || claims.get("azp").and_then(Value::as_str) == Some(client_id))
            }
            _ => false,
        };
        if !audience_ok {
            return Err(TokenError::Audience);
        }
        let leeway = self.config.leeway.as_secs();
        let timestamp = |name: &str| claims.get(name).and_then(Value::as_u64);
        match timestamp("exp") {
            Some(exp) if exp.saturating_add(leeway) < now() => return Err(TokenError::Expired),
            Some(_) => {}
            None => return Err(TokenError::MissingExpiry),
        }
        match timestamp("iat") {
            Some(iat) if iat > now().saturating_add(leeway) => Err(TokenError::IssuedInFuture),
            Some(_) => Ok(()),
            None => Err(TokenError::MissingIssuedAt),
        }
    }

    async fn token_request(&self, form: &[(&str, &str)]) -> Result<TokenResponse, TokenFailure> {
        let discovery = self
            .discovery()
            .await
            .map_err(|_| TokenFailure::Unavailable)?;
        let body = {
            let mut serializer = url::form_urlencoded::Serializer::new(String::new());
            serializer.extend_pairs(form);
            serializer.append_pair("client_id", &self.config.client_id);
            serializer.finish()
        };
        let mut request = self
            .http
            .post(&discovery.token_endpoint)
            .header("content-type", "application/x-www-form-urlencoded")
            .header("accept", "application/json");
        if let Some(secret) = &self.config.client_secret {
            let credentials = STANDARD.encode(format!(
                "{}:{}",
                url::form_urlencoded::byte_serialize(self.config.client_id.as_bytes())
                    .collect::<String>(),
                url::form_urlencoded::byte_serialize(secret.expose().as_bytes())
                    .collect::<String>(),
            ));
            request = request.header("authorization", format!("Basic {credentials}"));
        }
        let response = request.body(body).send().await.map_err(|error| {
            tracing::debug!(timeout = error.is_timeout(), "token request failed");
            TokenFailure::Unavailable
        })?;
        let status = response.status();
        let bytes = response
            .bytes()
            .await
            .map_err(|_| TokenFailure::Unavailable)?;
        tracing::debug!(status = status.as_u16(), "token endpoint answered");
        if status.is_success() {
            return serde_json::from_slice(&bytes)
                .map_err(|_| TokenFailure::Other("token response".into()));
        }
        if status.is_server_error() || status.as_u16() == 429 {
            return Err(TokenFailure::Unavailable);
        }
        match serde_json::from_slice::<OAuthError>(&bytes) {
            Ok(error) if error.error == "invalid_grant" => {
                let description = error.error_description.unwrap_or_default().to_lowercase();
                // Keycloak's wording for a replayed refresh token is an assumption: no test ran
                // against a real instance yet.
                let reused = description.contains("reuse") || description.contains("already used");
                Err(TokenFailure::InvalidGrant { reused })
            }
            Ok(error) => Err(TokenFailure::Other(error.error)),
            Err(_) => Err(TokenFailure::Other("unparsable error".into())),
        }
    }
}

/// Reads the `roles` claim. A claim of the wrong type is not an error: a misconfigured mapper must
/// not lock anybody out, but it must not grant roles either. The warning names no claim content.
fn roles_from(claims: &Value) -> Vec<String> {
    let Some(claim) = claims.get("roles") else {
        return Vec::new();
    };
    let roles = claim.as_array().and_then(|entries| {
        entries
            .iter()
            .map(|entry| entry.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()
    });
    roles.unwrap_or_else(|| {
        tracing::warn!("`roles` claim of the ID token is not an array of strings, ignored");
        Vec::new()
    })
}

fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(digest(&SHA256, verifier.as_bytes()))
}

/// Longest display name Chronos takes over, counted in characters.
const DISPLAY_NAME_MAX_CHARS: usize = 64;

/// `name`, else `preferred_username`: trimmed, empty ones skipped, cut to the length limit.
/// A missing or wrongly typed claim is no error (Keycloak decides which claims exist).
fn display_name(claims: &Value) -> Option<String> {
    ["name", "preferred_username"]
        .into_iter()
        .find_map(|claim| {
            let value = claims.get(claim)?.as_str()?.trim();
            let cut: String = value.chars().take(DISPLAY_NAME_MAX_CHARS).collect();
            let cut = cut.trim_end();
            (!cut.is_empty()).then(|| cut.to_owned())
        })
}

impl IdentityProvider for OidcClient {
    async fn begin_login(&self, redirect_uri: &str) -> Result<LoginRequest, IdentityError> {
        let discovery = self.discovery().await?;
        let state = self.random_token(32)?;
        let nonce = self.random_token(32)?;
        let verifier = self.random_token(48)?;
        let mut url = Url::parse(&discovery.authorization_endpoint)
            .map_err(|_| IdentityError::InvalidResponse("authorization endpoint"))?;
        url.query_pairs_mut()
            .append_pair("response_type", "code")
            .append_pair("client_id", &self.config.client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("scope", "openid profile")
            .append_pair("state", &state)
            .append_pair("nonce", &nonce)
            .append_pair("code_challenge", &pkce_challenge(&verifier))
            .append_pair("code_challenge_method", "S256");
        Ok(LoginRequest {
            url: url.into(),
            state,
            nonce,
            pkce_verifier: Secret::new(verifier),
        })
    }

    async fn complete_login(
        &self,
        code: &str,
        pkce_verifier: &Secret,
        nonce: &str,
        redirect_uri: &str,
    ) -> Result<Login, IdentityError> {
        let response = self
            .token_request(&[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", redirect_uri),
                ("code_verifier", pkce_verifier.expose()),
            ])
            .await
            .map_err(|failure| match failure {
                TokenFailure::Unavailable => IdentityError::Unavailable,
                TokenFailure::InvalidGrant { .. } => {
                    IdentityError::Rejected("invalid_grant".into())
                }
                TokenFailure::Other(code) => IdentityError::Rejected(code),
            })?;
        let id_token = response
            .id_token
            .ok_or(IdentityError::InvalidResponse("no id_token"))?;
        let refresh_token = response
            .refresh_token
            .ok_or(IdentityError::InvalidResponse("no refresh_token"))?;
        let claims = self.verified_claims(&id_token).await?;
        if claims.get("nonce").and_then(Value::as_str) != Some(nonce) {
            return Err(TokenError::Nonce.into());
        }
        let text = |name: &str| claims.get(name).and_then(Value::as_str).map(str::to_owned);
        Ok(Login {
            subject: text("sub").ok_or(TokenError::MissingSubject)?,
            session_id: text("sid").ok_or(TokenError::MissingSessionId)?,
            display_name: display_name(&claims),
            refresh_token: Secret::new(refresh_token),
            id_token: Secret::new(id_token),
            roles: roles_from(&claims),
        })
    }

    async fn refresh(&self, refresh_token: &Secret) -> Result<Refreshed, RefreshError> {
        let response = self
            .token_request(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token.expose()),
            ])
            .await
            .map_err(|failure| match failure {
                TokenFailure::InvalidGrant { reused: true } => RefreshError::Reused,
                TokenFailure::InvalidGrant { reused: false } => RefreshError::Rejected,
                // Anything but a clear `invalid_grant` must not end a session (ADR-008).
                TokenFailure::Unavailable | TokenFailure::Other(_) => RefreshError::Unavailable,
            })?;
        let roles = match &response.id_token {
            Some(id_token) => {
                // Same checks as at login. A failure must not end the session (ADR-008), so it
                // counts like an outage: the roles stay as they are and the heartbeat retries.
                let claims = self.verified_claims(id_token).await.map_err(|error| {
                    tracing::warn!(%error, "ID token of a refresh was refused");
                    RefreshError::Unavailable
                })?;
                Some(roles_from(&claims))
            }
            None => None,
        };
        Ok(Refreshed {
            refresh_token: response
                .refresh_token
                .map_or_else(|| refresh_token.clone(), Secret::new),
            id_token: response.id_token.map(Secret::new),
            roles,
        })
    }

    async fn verify_logout_token(&self, token: &str) -> Result<LogoutTarget, IdentityError> {
        let claims = self.verified_claims(token).await?;
        if claims.get("nonce").is_some() {
            return Err(TokenError::LogoutTokenHasNonce.into());
        }
        let has_event = claims
            .get("events")
            .and_then(Value::as_object)
            .is_some_and(|events| events.contains_key(BACKCHANNEL_LOGOUT_EVENT));
        if !has_event {
            return Err(TokenError::LogoutEventMissing.into());
        }
        let text = |name: &str| claims.get(name).and_then(Value::as_str).map(str::to_owned);
        let target = LogoutTarget {
            session_id: text("sid"),
            subject: text("sub"),
        };
        if target.session_id.is_none() && target.subject.is_none() {
            return Err(TokenError::LogoutWithoutSubjectAndSession.into());
        }
        Ok(target)
    }

    async fn end_session_url(
        &self,
        post_logout_redirect_uri: &str,
        id_token_hint: Option<&str>,
    ) -> Result<String, IdentityError> {
        let discovery = self.discovery().await?;
        let endpoint = discovery
            .end_session_endpoint
            .as_deref()
            .ok_or(IdentityError::InvalidResponse("no end_session_endpoint"))?;
        let mut url = Url::parse(endpoint)
            .map_err(|_| IdentityError::InvalidResponse("end_session_endpoint"))?;
        url.query_pairs_mut()
            .append_pair("client_id", &self.config.client_id)
            .append_pair("post_logout_redirect_uri", post_logout_redirect_uri);
        if let Some(id_token_hint) = id_token_hint {
            url.query_pairs_mut()
                .append_pair("id_token_hint", id_token_hint);
        }
        Ok(url.into())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{DISPLAY_NAME_MAX_CHARS, display_name};

    #[test]
    fn name_wins_over_preferred_username() {
        let claims = json!({ "name": "Ada Lovelace", "preferred_username": "ada" });
        assert_eq!(display_name(&claims).as_deref(), Some("Ada Lovelace"));
    }

    #[test]
    fn preferred_username_is_the_fallback() {
        assert_eq!(
            display_name(&json!({ "preferred_username": "ada" })).as_deref(),
            Some("ada")
        );
        assert_eq!(
            display_name(&json!({ "name": "  ", "preferred_username": "ada" })).as_deref(),
            Some("ada")
        );
    }

    #[test]
    fn missing_empty_or_wrongly_typed_claims_give_none() {
        assert_eq!(display_name(&json!({})), None);
        assert_eq!(
            display_name(&json!({ "name": "", "preferred_username": " \t\n" })),
            None
        );
        assert_eq!(
            display_name(&json!({ "name": 7, "preferred_username": ["x"] })),
            None
        );
        assert_eq!(display_name(&json!({ "name": null })), None);
    }

    #[test]
    fn whitespace_is_trimmed() {
        assert_eq!(
            display_name(&json!({ "name": "  Ada  " })).as_deref(),
            Some("Ada")
        );
    }

    #[test]
    fn long_names_are_cut_by_characters_not_bytes() {
        let long = "ä".repeat(DISPLAY_NAME_MAX_CHARS + 10);
        let cut = display_name(&json!({ "name": long })).unwrap();
        assert_eq!(cut.chars().count(), DISPLAY_NAME_MAX_CHARS);
        assert!(cut.chars().all(|c| c == 'ä'));

        let spaced = format!("{} tail", "x".repeat(DISPLAY_NAME_MAX_CHARS - 1));
        assert_eq!(
            display_name(&json!({ "name": spaced })),
            Some("x".repeat(DISPLAY_NAME_MAX_CHARS - 1))
        );

        let exact = "x".repeat(DISPLAY_NAME_MAX_CHARS);
        assert_eq!(display_name(&json!({ "name": exact.clone() })), Some(exact));
    }
}
