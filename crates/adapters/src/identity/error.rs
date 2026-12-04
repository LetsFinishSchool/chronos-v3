//! Error types of the identity adapter. None of them carries a token or a secret.

use std::fmt;

/// Why a token was refused. Variants name the failed check, never the token content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenError {
    Malformed,
    UnsupportedAlgorithm,
    MissingKeyId,
    UnknownKey,
    BadSignature,
    Issuer,
    Audience,
    Expired,
    MissingExpiry,
    IssuedInFuture,
    MissingIssuedAt,
    Nonce,
    MissingSubject,
    MissingSessionId,
    LogoutEventMissing,
    LogoutTokenHasNonce,
    LogoutWithoutSubjectAndSession,
}

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Malformed => "token is malformed",
            Self::UnsupportedAlgorithm => {
                "token algorithm is not supported or does not match the key"
            }
            Self::MissingKeyId => "token header has no `kid`",
            Self::UnknownKey => "no signing key with the token's `kid`",
            Self::BadSignature => "token signature is invalid",
            Self::Issuer => "`iss` does not match the configured issuer",
            Self::Audience => "`aud` does not contain this client",
            Self::Expired => "token is expired",
            Self::MissingExpiry => "`exp` is missing",
            Self::IssuedInFuture => "`iat` lies in the future",
            Self::MissingIssuedAt => "`iat` is missing",
            Self::Nonce => "`nonce` does not match the login request",
            Self::MissingSubject => "`sub` is missing",
            Self::MissingSessionId => "`sid` is missing",
            Self::LogoutEventMissing => "logout token lacks the back-channel logout event",
            Self::LogoutTokenHasNonce => "logout token must not contain `nonce`",
            Self::LogoutWithoutSubjectAndSession => "logout token has neither `sid` nor `sub`",
        };
        f.write_str(text)
    }
}

impl std::error::Error for TokenError {}

/// Failure of `begin_login`, `complete_login`, `verify_logout_token` and `end_session_url`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentityError {
    /// Timeout, network error or a 5xx answer: a soft outage (ADR-008), try again later.
    Unavailable,
    /// The identity service refused the request (for example `invalid_grant`).
    Rejected(String),
    /// A token failed validation.
    InvalidToken(TokenError),
    /// The callback carried an `error` parameter, no `code`, or a foreign `state`.
    InvalidCallback,
    /// The identity service answered with something this client cannot use.
    InvalidResponse(&'static str),
    /// The configuration is unusable (for example an unparsable URL).
    Configuration(&'static str),
}

impl fmt::Display for IdentityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => f.write_str("identity service is unavailable"),
            Self::Rejected(code) => write!(f, "identity service rejected the request: {code}"),
            Self::InvalidToken(error) => write!(f, "invalid token: {error}"),
            Self::InvalidCallback => f.write_str("login callback is invalid"),
            Self::InvalidResponse(what) => {
                write!(f, "unusable response from identity service: {what}")
            }
            Self::Configuration(what) => write!(f, "invalid identity configuration: {what}"),
        }
    }
}

impl std::error::Error for IdentityError {}

impl From<TokenError> for IdentityError {
    fn from(error: TokenError) -> Self {
        Self::InvalidToken(error)
    }
}

/// Failure of `refresh`; the heartbeat decides per variant whether the session ends (ADR-008).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefreshError {
    /// `invalid_grant`: the identity service ended the session.
    Rejected,
    /// The identity service reports a refresh token that was already used.
    Reused,
    /// Timeout, network error, 5xx or anything else that is not a clear refusal.
    Unavailable,
}

impl fmt::Display for RefreshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Rejected => "refresh token was rejected",
            Self::Reused => "refresh token was already used",
            Self::Unavailable => "identity service is unavailable",
        })
    }
}

impl std::error::Error for RefreshError {}
