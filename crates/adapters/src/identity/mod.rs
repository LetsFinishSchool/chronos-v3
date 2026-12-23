//! Identity adapter: OIDC login (authorization code with PKCE), token refresh and verification
//! of ID and logout tokens against an OIDC service (Keycloak, RB-002, ADR-008).
//!
//! Tests of this and other crates run against the mock service behind the `test-support`
//! feature instead of a real Keycloak.

mod client;
mod error;
mod jwt;
#[cfg(any(test, feature = "test-support"))]
pub mod mock;
#[cfg(test)]
mod tests;

use std::fmt;
use std::future::Future;

pub use client::{OidcClient, OidcConfig};
pub use error::{IdentityError, RefreshError, TokenError};

/// Secret text whose `Debug` output is redacted, so tokens cannot leak through `{:?}` or logs.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(<redacted>)")
    }
}

/// What the web process stores until the browser returns from the identity service.
#[derive(Debug, Clone)]
pub struct LoginRequest {
    /// Authorization endpoint URL to redirect the browser to.
    pub url: String,
    pub state: String,
    pub nonce: String,
    pub pkce_verifier: Secret,
}

/// Result of a completed login.
#[derive(Clone)]
pub struct Login {
    pub subject: String,
    /// `sid` of the ID token: the identity service's session, target of back-channel logout.
    pub session_id: String,
    /// Prefill for the account's display name from the claims `name` or `preferred_username`.
    pub display_name: Option<String>,
    pub refresh_token: Secret,
    /// The raw ID token that was verified; kept for `id_token_hint` at logout.
    pub id_token: Secret,
    /// Entries of the ID token's `roles` claim; empty if the claim is missing or malformed.
    pub roles: Vec<String>,
}

/// Result of a successful refresh.
#[derive(Clone)]
pub struct Refreshed {
    /// The rotated token, or the old one if the service did not rotate.
    pub refresh_token: Secret,
    /// The raw, verified ID token if the answer carried one; otherwise the caller keeps the old.
    pub id_token: Option<Secret>,
    /// `Some` if the answer carried an ID token with a verified signature (the roles may then be
    /// empty), `None` if it did not: the caller keeps the roles it has.
    pub roles: Option<Vec<String>>,
}

// `Debug` shows how many roles there are, never which: roles must not reach logs (#319).
impl fmt::Debug for Login {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Login")
            .field("subject", &self.subject)
            .field("session_id", &self.session_id)
            .field("refresh_token", &self.refresh_token)
            .field("id_token", &self.id_token)
            .field("roles", &format_args!("<{} entries>", self.roles.len()))
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Refreshed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Refreshed")
            .field("refresh_token", &self.refresh_token)
            .field("id_token", &self.id_token)
            .field("roles", &self.roles.as_ref().map(|roles| roles.len()))
            .finish()
    }
}

/// Sessions a verified logout token refers to; at least one field is set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogoutTarget {
    pub session_id: Option<String>,
    pub subject: Option<String>,
}

/// Interface of the identity adapter; web, worker and tests use it instead of the concrete client.
pub trait IdentityProvider: Send + Sync {
    fn begin_login(
        &self,
        redirect_uri: &str,
    ) -> impl Future<Output = Result<LoginRequest, IdentityError>> + Send;

    /// `redirect_uri` must equal the one given to `begin_login`; the identity service checks it.
    fn complete_login(
        &self,
        code: &str,
        pkce_verifier: &Secret,
        nonce: &str,
        redirect_uri: &str,
    ) -> impl Future<Output = Result<Login, IdentityError>> + Send;

    fn refresh(
        &self,
        refresh_token: &Secret,
    ) -> impl Future<Output = Result<Refreshed, RefreshError>> + Send;

    fn verify_logout_token(
        &self,
        token: &str,
    ) -> impl Future<Output = Result<LogoutTarget, IdentityError>> + Send;

    /// Address for RP-initiated logout. With `id_token_hint` the identity service ends the
    /// session without asking; without it (sessions from before the token was stored) the person
    /// has to confirm.
    fn end_session_url(
        &self,
        post_logout_redirect_uri: &str,
        id_token_hint: Option<&str>,
    ) -> impl Future<Output = Result<String, IdentityError>> + Send;
}

/// Extracts the authorization code from the callback query and checks `state`.
///
/// An `error` parameter (the user declined, the service refused) is an invalid callback, too.
pub fn code_from_callback(query: &str, expected_state: &str) -> Result<String, IdentityError> {
    let mut code = None;
    let mut state = None;
    let mut failed = false;
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        match key.as_ref() {
            "code" => code = Some(value.into_owned()),
            "state" => state = Some(value.into_owned()),
            "error" => failed = true,
            _ => {}
        }
    }
    match (failed, state, code) {
        (false, Some(state), Some(code)) if state == expected_state && !code.is_empty() => Ok(code),
        _ => Err(IdentityError::InvalidCallback),
    }
}
