//! Minimal JWT verification for the two signature algorithms Keycloak realms use in practice.
//!
//! Only `RS256` and `ES256` are accepted, and the algorithm always comes from the key, never from
//! the token alone, so `alg: none` and key-confusion attacks cannot succeed.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::signature::{self, RsaPublicKeyComponents, UnparsedPublicKey};
use serde::Deserialize;
use serde_json::Value;

use super::error::TokenError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Algorithm {
    Rs256,
    Es256,
}

impl Algorithm {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "RS256" => Some(Self::Rs256),
            "ES256" => Some(Self::Es256),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct VerifyingKey {
    pub(crate) kid: String,
    algorithm: Algorithm,
    material: KeyMaterial,
}

#[derive(Debug, Clone)]
enum KeyMaterial {
    Rsa {
        n: Vec<u8>,
        e: Vec<u8>,
    },
    /// Uncompressed SEC1 point (`0x04 || x || y`).
    Ec {
        point: Vec<u8>,
    },
}

#[derive(Debug, Deserialize)]
struct Jwk {
    kty: String,
    kid: Option<String>,
    alg: Option<String>,
    #[serde(rename = "use")]
    usage: Option<String>,
    n: Option<String>,
    e: Option<String>,
    crv: Option<String>,
    x: Option<String>,
    y: Option<String>,
}

#[derive(Debug, Deserialize)]
struct JwkSet {
    keys: Vec<Value>,
}

fn decode(part: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(part).ok()
}

impl VerifyingKey {
    fn from_jwk(jwk: &Jwk) -> Option<Self> {
        let kid = jwk.kid.clone()?;
        if jwk.usage.as_deref().is_some_and(|usage| usage != "sig") {
            return None;
        }
        let declared = jwk.alg.as_deref().map(Algorithm::from_name);
        match jwk.kty.as_str() {
            "RSA" => {
                if declared.is_some_and(|alg| alg != Some(Algorithm::Rs256)) {
                    return None;
                }
                Some(Self {
                    kid,
                    algorithm: Algorithm::Rs256,
                    material: KeyMaterial::Rsa {
                        n: decode(jwk.n.as_deref()?)?,
                        e: decode(jwk.e.as_deref()?)?,
                    },
                })
            }
            "EC" => {
                if declared.is_some_and(|alg| alg != Some(Algorithm::Es256))
                    || jwk.crv.as_deref() != Some("P-256")
                {
                    return None;
                }
                let x = decode(jwk.x.as_deref()?)?;
                let y = decode(jwk.y.as_deref()?)?;
                if x.len() != 32 || y.len() != 32 {
                    return None;
                }
                let mut point = vec![0x04];
                point.extend_from_slice(&x);
                point.extend_from_slice(&y);
                Some(Self {
                    kid,
                    algorithm: Algorithm::Es256,
                    material: KeyMaterial::Ec { point },
                })
            }
            _ => None,
        }
    }

    /// Parses a JWKS document; keys of unsupported type or without `kid` are skipped.
    pub(crate) fn parse_set(document: &[u8]) -> Option<Vec<Self>> {
        let set: JwkSet = serde_json::from_slice(document).ok()?;
        Some(
            set.keys
                .into_iter()
                .filter_map(|value| serde_json::from_value::<Jwk>(value).ok())
                .filter_map(|jwk| Self::from_jwk(&jwk))
                .collect(),
        )
    }

    fn verify(&self, message: &[u8], signature_bytes: &[u8]) -> bool {
        match &self.material {
            KeyMaterial::Rsa { n, e } => RsaPublicKeyComponents { n, e }
                .verify(
                    &signature::RSA_PKCS1_2048_8192_SHA256,
                    message,
                    signature_bytes,
                )
                .is_ok(),
            KeyMaterial::Ec { point } => {
                UnparsedPublicKey::new(&signature::ECDSA_P256_SHA256_FIXED, point)
                    .verify(message, signature_bytes)
                    .is_ok()
            }
        }
    }
}

/// A token whose structure parsed, but whose signature is not yet checked.
#[derive(Debug)]
pub(crate) struct UnverifiedToken<'a> {
    signing_input: &'a str,
    algorithm: Algorithm,
    pub(crate) kid: String,
    signature: Vec<u8>,
    payload: Vec<u8>,
}

impl<'a> UnverifiedToken<'a> {
    pub(crate) fn parse(token: &'a str) -> Result<Self, TokenError> {
        let mut parts = token.split('.');
        let (Some(header), Some(payload), Some(signature), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(TokenError::Malformed);
        };
        let header: Value = serde_json::from_slice(&decode(header).ok_or(TokenError::Malformed)?)
            .map_err(|_| TokenError::Malformed)?;
        let algorithm = header
            .get("alg")
            .and_then(Value::as_str)
            .and_then(Algorithm::from_name)
            .ok_or(TokenError::UnsupportedAlgorithm)?;
        let kid = header
            .get("kid")
            .and_then(Value::as_str)
            .filter(|kid| !kid.is_empty())
            .ok_or(TokenError::MissingKeyId)?
            .to_owned();
        Ok(Self {
            signing_input: &token[..header_and_payload_len(token)],
            algorithm,
            kid,
            signature: decode(signature).ok_or(TokenError::Malformed)?,
            payload: decode(payload).ok_or(TokenError::Malformed)?,
        })
    }

    /// Checks the signature with `key` and returns the claims.
    pub(crate) fn verify(self, key: &VerifyingKey) -> Result<Value, TokenError> {
        if key.algorithm != self.algorithm {
            return Err(TokenError::UnsupportedAlgorithm);
        }
        if !key.verify(self.signing_input.as_bytes(), &self.signature) {
            return Err(TokenError::BadSignature);
        }
        serde_json::from_slice(&self.payload).map_err(|_| TokenError::Malformed)
    }
}

fn header_and_payload_len(token: &str) -> usize {
    token.rfind('.').unwrap_or(token.len())
}
