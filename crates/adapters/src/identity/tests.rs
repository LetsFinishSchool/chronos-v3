//! Tests of the identity adapter against the mock identity service.

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use tracing_subscriber::fmt::MakeWriter;

use super::mock::{CLIENT_ID, Fault, KidMode, MockIdentityService, MockKey};
use super::*;

const REDIRECT: &str = "https://chronos.example/auth/callback";

/// Without a global subscriber, tracing may cache "nobody listens" for a call site while a
/// parallel test has none, and the scoped subscriber of the log test then sees nothing.
fn install_global_subscriber() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_writer(io::sink)
            .finish();
        tracing::subscriber::set_global_default(subscriber).expect("no other global subscriber");
    });
}

async fn setup() -> (MockIdentityService, OidcClient) {
    install_global_subscriber();
    let mock = MockIdentityService::start().await;
    let client = OidcClient::new(mock.config()).expect("client builds");
    (mock, client)
}

/// Runs `begin_login` and the browser step, returns the request and the authorization code.
async fn start_login(mock: &MockIdentityService, client: &OidcClient) -> (LoginRequest, String) {
    let request = client.begin_login(REDIRECT).await.expect("login begins");
    let callback = mock.follow_login(&request).await;
    let code = code_from_callback(&callback, &request.state).expect("callback is valid");
    (request, code)
}

async fn login(mock: &MockIdentityService, client: &OidcClient) -> Login {
    let (request, code) = start_login(mock, client).await;
    client
        .complete_login(&code, &request.pkce_verifier, &request.nonce, REDIRECT)
        .await
        .expect("login completes")
}

async fn login_error(mock: &MockIdentityService, client: &OidcClient) -> IdentityError {
    let (request, code) = start_login(mock, client).await;
    client
        .complete_login(&code, &request.pkce_verifier, &request.nonce, REDIRECT)
        .await
        .expect_err("login is refused")
}

fn invalid(error: TokenError) -> IdentityError {
    IdentityError::InvalidToken(error)
}

#[tokio::test]
async fn login_url_asks_for_the_profile_scope() {
    let (_mock, client) = setup().await;

    let request = client.begin_login(REDIRECT).await.unwrap();

    let url = url::Url::parse(&request.url).unwrap();
    let scope = url
        .query_pairs()
        .find(|(name, _)| name == "scope")
        .map(|(_, value)| value.into_owned())
        .unwrap();
    assert_eq!(scope.split(' ').collect::<Vec<_>>(), ["openid", "profile"]);
}

#[tokio::test]
async fn login_delivers_the_name_claim_as_display_name() {
    let (mock, client) = setup().await;
    mock.tweak_id_token(|claims| {
        claims["name"] = json!("Ada Lovelace");
        claims["preferred_username"] = json!("ada");
    });

    assert_eq!(
        login(&mock, &client).await.display_name.as_deref(),
        Some("Ada Lovelace")
    );
}

#[tokio::test]
async fn login_falls_back_to_preferred_username_and_then_to_none() {
    let (mock, client) = setup().await;
    mock.tweak_id_token(|claims| claims["preferred_username"] = json!("ada"));
    assert_eq!(
        login(&mock, &client).await.display_name.as_deref(),
        Some("ada")
    );

    mock.tweak_id_token(|_| {});
    assert_eq!(login(&mock, &client).await.display_name, None);
}

#[tokio::test]
async fn code_flow_with_pkce_returns_subject_session_and_refresh_token() {
    let (mock, client) = setup().await;
    mock.set_user("person-7", "sid-7");

    let login = login(&mock, &client).await;

    assert_eq!(login.subject, "person-7");
    assert_eq!(login.session_id, "sid-7");
    assert!(!login.refresh_token.expose().is_empty());
}

#[tokio::test]
async fn login_returns_the_roles_of_the_claim() {
    let (mock, client) = setup().await;
    mock.set_roles("user-1", &["chronos-operator", "x"]);

    assert_eq!(login(&mock, &client).await.roles, ["chronos-operator", "x"]);
}

#[tokio::test]
async fn login_without_roles_claim_has_no_roles() {
    let (mock, client) = setup().await;

    assert!(login(&mock, &client).await.roles.is_empty());
}

#[tokio::test]
async fn login_with_a_malformed_roles_claim_has_no_roles_and_warns() {
    let capture = LogCapture::default();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .with_ansi(false)
        .with_writer(capture.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let (mock, client) = setup().await;

    for malformed in [
        json!("chronos-operator"),
        json!(["a", 1]),
        json!({"a": "b"}),
    ] {
        capture.0.lock().unwrap().clear();
        mock.tweak_id_token(move |claims| claims["roles"] = malformed.clone());

        assert!(login(&mock, &client).await.roles.is_empty());

        let logs = String::from_utf8(capture.0.lock().unwrap().clone()).unwrap();
        assert!(logs.contains("WARN"), "no warning logged");
        assert!(!logs.contains("chronos-operator"), "claim content in log");
    }
}

#[tokio::test]
async fn login_url_carries_pkce_state_and_nonce() {
    let (_mock, client) = setup().await;

    let request = client.begin_login(REDIRECT).await.unwrap();

    let url = url::Url::parse(&request.url).unwrap();
    let query: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
    assert_eq!(query["code_challenge_method"], "S256");
    assert_eq!(query["state"], request.state);
    assert_eq!(query["nonce"], request.nonce);
    assert_eq!(query["redirect_uri"], REDIRECT);
    assert_ne!(request.state, request.nonce);
}

#[test]
fn callback_with_foreign_state_missing_code_or_error_is_refused() {
    assert_eq!(
        code_from_callback("code=abc&state=s1", "s1").as_deref(),
        Ok("abc")
    );
    for query in [
        "code=abc&state=other",
        "code=abc",
        "state=s1",
        "error=access_denied&state=s1",
        "code=&state=s1",
    ] {
        assert_eq!(
            code_from_callback(query, "s1"),
            Err(IdentityError::InvalidCallback),
            "{query}"
        );
    }
}

#[tokio::test]
async fn wrong_nonce_is_refused() {
    let (mock, client) = setup().await;
    let (request, code) = start_login(&mock, &client).await;

    let error = client
        .complete_login(&code, &request.pkce_verifier, "another-nonce", REDIRECT)
        .await
        .unwrap_err();

    assert_eq!(error, invalid(TokenError::Nonce));
}

#[tokio::test]
async fn id_token_without_nonce_is_refused() {
    let (mock, client) = setup().await;
    mock.tweak_id_token(|claims| {
        claims.as_object_mut().unwrap().remove("nonce");
    });

    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::Nonce)
    );
}

#[tokio::test]
async fn wrong_issuer_is_refused() {
    let (mock, client) = setup().await;
    mock.tweak_id_token(|claims| claims["iss"] = json!("https://evil.example/realms/chronos"));

    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::Issuer)
    );
}

#[tokio::test]
async fn wrong_audience_is_refused() {
    let (mock, client) = setup().await;
    mock.tweak_id_token(|claims| claims["aud"] = json!("other-client"));

    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::Audience)
    );
}

#[tokio::test]
async fn audience_list_needs_matching_authorized_party() {
    let (mock, client) = setup().await;
    mock.tweak_id_token(|claims| claims["aud"] = json!([CLIENT_ID, "account"]));
    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::Audience)
    );

    mock.tweak_id_token(|claims| {
        claims["aud"] = json!([CLIENT_ID, "account"]);
        claims["azp"] = json!(CLIENT_ID);
    });
    login(&mock, &client).await;
}

#[tokio::test]
async fn expired_id_token_is_refused() {
    let (mock, client) = setup().await;
    mock.tweak_id_token(|claims| {
        let exp = claims["exp"].as_u64().unwrap();
        claims["exp"] = json!(exp - 3600);
        claims["iat"] = json!(exp - 3900);
    });

    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::Expired)
    );
}

#[tokio::test]
async fn recently_expired_id_token_is_within_the_leeway() {
    let (mock, client) = setup().await;
    mock.tweak_id_token(|claims| {
        let exp = claims["exp"].as_u64().unwrap();
        claims["exp"] = json!(exp - 330);
    });

    login(&mock, &client).await;
}

#[tokio::test]
async fn id_token_issued_in_the_future_is_refused() {
    let (mock, client) = setup().await;
    mock.tweak_id_token(|claims| {
        let iat = claims["iat"].as_u64().unwrap();
        claims["iat"] = json!(iat + 3600);
    });

    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::IssuedInFuture)
    );
}

#[tokio::test]
async fn wrong_signature_is_refused() {
    let (mock, client) = setup().await;
    // Signed with key B but claiming the `kid` of the published key A.
    mock.set_id_token_signer(MockKey::RsaB, KidMode::Fixed(MockKey::RsaA.kid().into()));

    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::BadSignature)
    );
}

#[tokio::test]
async fn missing_kid_is_refused() {
    let (mock, client) = setup().await;
    mock.set_id_token_signer(MockKey::RsaA, KidMode::Missing);

    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::MissingKeyId)
    );
}

#[tokio::test]
async fn algorithm_must_match_the_key_type() {
    let (mock, client) = setup().await;
    mock.publish_keys(&[MockKey::RsaA, MockKey::Ec]);
    // RS256 signature under the `kid` of an EC key.
    mock.set_id_token_signer(MockKey::RsaA, KidMode::Fixed(MockKey::Ec.kid().into()));

    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::UnsupportedAlgorithm)
    );
}

#[tokio::test]
async fn es256_tokens_are_accepted() {
    let (mock, client) = setup().await;
    mock.rotate_to(MockKey::Ec);

    login(&mock, &client).await;
}

#[tokio::test]
async fn wrong_pkce_verifier_is_refused() {
    let (mock, client) = setup().await;
    let (request, code) = start_login(&mock, &client).await;

    let error = client
        .complete_login(
            &code,
            &Secret::new("not-the-verifier"),
            &request.nonce,
            REDIRECT,
        )
        .await
        .unwrap_err();

    assert_eq!(error, IdentityError::Rejected("invalid_grant".into()));
}

#[tokio::test]
async fn authorization_code_works_once() {
    let (mock, client) = setup().await;
    let (request, code) = start_login(&mock, &client).await;
    client
        .complete_login(&code, &request.pkce_verifier, &request.nonce, REDIRECT)
        .await
        .unwrap();

    let error = client
        .complete_login(&code, &request.pkce_verifier, &request.nonce, REDIRECT)
        .await
        .unwrap_err();

    assert_eq!(error, IdentityError::Rejected("invalid_grant".into()));
}

#[tokio::test]
async fn jwks_rotation_is_picked_up_with_one_reload() {
    let (mock, client) = setup().await;
    login(&mock, &client).await;
    assert_eq!(mock.jwks_requests(), 1);

    mock.rotate_to(MockKey::RsaB);
    login(&mock, &client).await;
    assert_eq!(mock.jwks_requests(), 2);

    login(&mock, &client).await;
    assert_eq!(mock.jwks_requests(), 2, "known key comes from the cache");
}

#[tokio::test]
async fn unknown_kid_reloads_only_once_per_cooldown() {
    let mock = MockIdentityService::start().await;
    let mut config = mock.config();
    config.jwks_refresh_cooldown = Duration::from_secs(3600);
    let client = OidcClient::new(config).unwrap();
    login(&mock, &client).await;

    mock.rotate_to(MockKey::RsaB);

    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::UnknownKey)
    );
    assert_eq!(mock.jwks_requests(), 1);
}

#[tokio::test]
async fn refresh_returns_the_rotated_token() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;

    let refreshed = client.refresh(&login.refresh_token).await.unwrap();

    assert_ne!(refreshed.refresh_token, login.refresh_token);
    client.refresh(&refreshed.refresh_token).await.unwrap();
}

#[tokio::test]
async fn refresh_with_an_id_token_returns_the_roles() {
    let (mock, client) = setup().await;
    mock.set_roles("user-1", &["chronos-operator"]);
    let login = login(&mock, &client).await;
    assert_eq!(login.roles, ["chronos-operator"]);

    mock.set_roles("user-1", &["other"]);
    let refreshed = client.refresh(&login.refresh_token).await.unwrap();
    assert_eq!(refreshed.roles, Some(vec!["other".to_owned()]));

    mock.set_roles("user-1", &[]);
    let refreshed = client.refresh(&refreshed.refresh_token).await.unwrap();
    assert_eq!(refreshed.roles, Some(Vec::new()));
}

#[tokio::test]
async fn refresh_with_an_id_token_without_roles_claim_returns_an_empty_list() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;

    let refreshed = client.refresh(&login.refresh_token).await.unwrap();

    assert_eq!(refreshed.roles, Some(Vec::new()));
}

#[tokio::test]
async fn refresh_without_an_id_token_leaves_the_roles_open() {
    let (mock, client) = setup().await;
    mock.set_roles("user-1", &["chronos-operator"]);
    let login = login(&mock, &client).await;
    mock.set_refresh_without_id_token(true);

    let refreshed = client.refresh(&login.refresh_token).await.unwrap();

    assert_eq!(refreshed.roles, None);
    assert_ne!(refreshed.refresh_token, login.refresh_token);
}

#[tokio::test]
async fn login_and_refresh_return_the_raw_id_token() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;
    assert_eq!(login.id_token.expose().split('.').count(), 3);

    let refreshed = client.refresh(&login.refresh_token).await.unwrap();
    let id_token = refreshed
        .id_token
        .clone()
        .expect("the answer carried an ID token");
    assert_eq!(id_token.expose().split('.').count(), 3);
    assert!(!format!("{refreshed:?}").contains(id_token.expose()));
}

#[tokio::test]
async fn refresh_without_an_id_token_returns_none_for_it() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;
    mock.set_refresh_without_id_token(true);

    let refreshed = client.refresh(&login.refresh_token).await.unwrap();

    assert!(refreshed.id_token.is_none());
}

#[tokio::test]
async fn refresh_with_a_forged_id_token_is_an_error_and_no_roles_are_taken() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;
    // Signed with a key the service does not publish.
    mock.set_id_token_signer(MockKey::RsaB, KidMode::Fixed(MockKey::RsaA.kid().into()));
    mock.set_roles("user-1", &["chronos-operator"]);

    let error = client.refresh(&login.refresh_token).await.unwrap_err();

    assert_eq!(error, RefreshError::Unavailable);
}

#[tokio::test]
async fn refresh_checks_issuer_and_audience_of_the_id_token() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;
    mock.tweak_id_token(|claims| claims["aud"] = json!("another-client"));

    let error = client.refresh(&login.refresh_token).await.unwrap_err();

    assert_eq!(error, RefreshError::Unavailable);
}

#[tokio::test]
async fn refresh_with_a_malformed_roles_claim_returns_an_empty_list() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;
    mock.tweak_id_token(|claims| claims["roles"] = json!("chronos-operator"));

    let refreshed = client.refresh(&login.refresh_token).await.unwrap();

    assert_eq!(refreshed.roles, Some(Vec::new()));
}

#[tokio::test]
async fn refresh_with_invalid_grant_is_rejected() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;
    mock.set_fault(Some(Fault::InvalidGrant));

    assert_eq!(
        client.refresh(&login.refresh_token).await.unwrap_err(),
        RefreshError::Rejected
    );
}

#[tokio::test]
async fn refresh_with_unknown_token_is_rejected() {
    let (_mock, client) = setup().await;

    let error = client
        .refresh(&Secret::new("never-issued"))
        .await
        .unwrap_err();

    assert_eq!(error, RefreshError::Rejected);
}

#[tokio::test]
async fn refresh_with_a_spent_token_reports_reuse() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;
    client.refresh(&login.refresh_token).await.unwrap();

    let error = client.refresh(&login.refresh_token).await.unwrap_err();

    assert_eq!(error, RefreshError::Reused);
}

#[tokio::test]
async fn refresh_during_an_outage_is_unavailable() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;

    mock.set_fault(Some(Fault::ServerError));
    assert_eq!(
        client.refresh(&login.refresh_token).await.unwrap_err(),
        RefreshError::Unavailable
    );

    mock.set_fault(Some(Fault::Timeout));
    assert_eq!(
        client.refresh(&login.refresh_token).await.unwrap_err(),
        RefreshError::Unavailable
    );

    mock.set_fault(None);
    client
        .refresh(&login.refresh_token)
        .await
        .expect("the token survived the outage");
}

#[tokio::test]
async fn bad_client_credentials_do_not_end_a_session() {
    let mock = MockIdentityService::start().await;
    let mut config = mock.config();
    config.client_secret = Some(Secret::new("wrong"));
    let client = OidcClient::new(config).unwrap();

    let error = client.refresh(&Secret::new("any")).await.unwrap_err();

    assert_eq!(error, RefreshError::Unavailable);
}

async fn logout_error(
    mock: &MockIdentityService,
    client: &OidcClient,
    claims: Value,
) -> IdentityError {
    client
        .verify_logout_token(&mock.sign(&claims))
        .await
        .unwrap_err()
}

#[tokio::test]
async fn logout_token_with_session_id_is_valid() {
    let (mock, client) = setup().await;

    let target = client
        .verify_logout_token(&mock.sign(&mock.logout_token_claims("sid-9")))
        .await
        .unwrap();

    assert_eq!(
        target,
        LogoutTarget {
            session_id: Some("sid-9".into()),
            subject: None
        }
    );
}

#[tokio::test]
async fn logout_token_with_subject_is_valid() {
    let (mock, client) = setup().await;
    let mut claims = mock.logout_token_claims("unused");
    let object = claims.as_object_mut().unwrap();
    object.remove("sid");
    object.insert("sub".into(), json!("person-3"));

    let target = client
        .verify_logout_token(&mock.sign(&claims))
        .await
        .unwrap();

    assert_eq!(
        target,
        LogoutTarget {
            session_id: None,
            subject: Some("person-3".into())
        }
    );
}

#[tokio::test]
async fn logout_token_with_nonce_is_refused() {
    let (mock, client) = setup().await;
    let mut claims = mock.logout_token_claims("sid-9");
    claims["nonce"] = json!("n");

    assert_eq!(
        logout_error(&mock, &client, claims).await,
        invalid(TokenError::LogoutTokenHasNonce)
    );
}

#[tokio::test]
async fn logout_token_without_the_logout_event_is_refused() {
    let (mock, client) = setup().await;
    let mut missing = mock.logout_token_claims("sid-9");
    missing.as_object_mut().unwrap().remove("events");
    let mut other = mock.logout_token_claims("sid-9");
    other["events"] = json!({ "http://schemas.openid.net/event/other": {} });

    assert_eq!(
        logout_error(&mock, &client, missing).await,
        invalid(TokenError::LogoutEventMissing)
    );
    assert_eq!(
        logout_error(&mock, &client, other).await,
        invalid(TokenError::LogoutEventMissing)
    );
}

#[tokio::test]
async fn logout_token_with_wrong_audience_or_issuer_is_refused() {
    let (mock, client) = setup().await;
    let mut audience = mock.logout_token_claims("sid-9");
    audience["aud"] = json!("other-client");
    let mut issuer = mock.logout_token_claims("sid-9");
    issuer["iss"] = json!("https://evil.example/realms/chronos");

    assert_eq!(
        logout_error(&mock, &client, audience).await,
        invalid(TokenError::Audience)
    );
    assert_eq!(
        logout_error(&mock, &client, issuer).await,
        invalid(TokenError::Issuer)
    );
}

#[tokio::test]
async fn logout_token_with_wrong_signature_is_refused() {
    let (mock, client) = setup().await;
    let claims = mock.logout_token_claims("sid-9");
    let token = mock.sign_with(
        MockKey::RsaB,
        KidMode::Fixed(MockKey::RsaA.kid().into()),
        &claims,
    );

    assert_eq!(
        client.verify_logout_token(&token).await.unwrap_err(),
        invalid(TokenError::BadSignature)
    );
}

#[tokio::test]
async fn logout_token_needs_iat_and_a_target() {
    let (mock, client) = setup().await;
    let mut no_iat = mock.logout_token_claims("sid-9");
    no_iat.as_object_mut().unwrap().remove("iat");
    let mut no_target = mock.logout_token_claims("sid-9");
    no_target.as_object_mut().unwrap().remove("sid");

    assert_eq!(
        logout_error(&mock, &client, no_iat).await,
        invalid(TokenError::MissingIssuedAt)
    );
    assert_eq!(
        logout_error(&mock, &client, no_target).await,
        invalid(TokenError::LogoutWithoutSubjectAndSession)
    );
}

#[tokio::test]
async fn garbage_and_unsigned_tokens_are_refused() {
    let (mock, client) = setup().await;
    let unsigned = {
        use base64::Engine as _;
        let encode = |value: &Value| {
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(value.to_string())
        };
        format!(
            "{}.{}.",
            encode(&json!({ "alg": "none", "kid": MockKey::RsaA.kid() })),
            encode(&mock.logout_token_claims("sid-9"))
        )
    };

    for token in ["", "a.b", "a.b.c", "a.b.c.d", unsigned.as_str()] {
        assert!(client.verify_logout_token(token).await.is_err(), "{token}");
    }
}

#[tokio::test]
async fn unreachable_identity_service_does_not_break_startup_and_is_retried() {
    let mock = MockIdentityService::start().await;
    mock.set_discovery_down(true);
    let client = OidcClient::new(mock.config()).expect("no network access at construction");

    assert_eq!(
        client.begin_login(REDIRECT).await.unwrap_err(),
        IdentityError::Unavailable
    );

    mock.set_discovery_down(false);
    client
        .begin_login(REDIRECT)
        .await
        .expect("discovery is retried");
    client.begin_login(REDIRECT).await.unwrap();
    assert_eq!(
        mock.discovery_requests(),
        2,
        "a successful discovery is cached"
    );
}

#[tokio::test]
async fn closed_port_means_unavailable() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let client = OidcClient::new(OidcConfig::new(
        format!("http://127.0.0.1:{port}/realms/chronos"),
        "chronos",
    ))
    .unwrap();

    assert_eq!(
        client.begin_login(REDIRECT).await.unwrap_err(),
        IdentityError::Unavailable
    );
    assert_eq!(
        client.refresh(&Secret::new("t")).await.unwrap_err(),
        RefreshError::Unavailable
    );
}

#[tokio::test]
async fn discovery_for_another_issuer_is_refused() {
    let mock = MockIdentityService::start().await;
    let mut config = mock.config();
    config.issuer = format!("{}/", mock.issuer());
    let client = OidcClient::new(config).unwrap();

    assert!(matches!(
        client.begin_login(REDIRECT).await.unwrap_err(),
        IdentityError::InvalidResponse(_)
    ));
}

#[tokio::test]
async fn end_session_url_points_to_the_logout_endpoint() {
    let (mock, client) = setup().await;

    let url = client
        .end_session_url("https://chronos.example/", None)
        .await
        .unwrap();

    assert!(url.starts_with(&format!(
        "{}/protocol/openid-connect/logout?",
        mock.issuer()
    )));
    assert!(url.contains("post_logout_redirect_uri=https%3A%2F%2Fchronos.example%2F"));
    assert!(!url.contains("id_token_hint"));
}

#[tokio::test]
async fn end_session_url_with_an_id_token_carries_it_as_hint() {
    let (_mock, client) = setup().await;
    let url = client
        .end_session_url("https://chronos.example/", Some("a.b.c"))
        .await
        .unwrap();
    let query: HashMap<_, _> = url::Url::parse(&url)
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect();
    assert_eq!(query["id_token_hint"], "a.b.c");
    assert_eq!(query["client_id"], CLIENT_ID);
}

#[tokio::test]
async fn mock_logout_with_the_issued_id_token_redirects_without_asking() {
    let (mock, client) = setup().await;
    let login = login(&mock, &client).await;

    let url = client
        .end_session_url("https://chronos.example/", Some(login.id_token.expose()))
        .await
        .unwrap();
    let (status, location, _) = mock.follow_logout(&url).await;

    assert_eq!(status, axum::http::StatusCode::FOUND);
    assert_eq!(location.as_deref(), Some("https://chronos.example/"));
    assert_eq!(mock.ended_sessions(), vec![login.session_id.clone()]);
}

#[tokio::test]
async fn mock_logout_without_or_with_a_foreign_id_token_asks_for_confirmation() {
    let (mock, client) = setup().await;
    login(&mock, &client).await;

    for hint in [None, Some("forged.id.token")] {
        let url = client
            .end_session_url("https://chronos.example/", hint)
            .await
            .unwrap();
        let (status, location, body) = mock.follow_logout(&url).await;
        assert_eq!(status, axum::http::StatusCode::OK, "{hint:?}");
        assert_eq!(location, None);
        assert!(body.contains("Do you want to log out?"));
    }
    assert!(mock.ended_sessions().is_empty());
}

#[derive(Clone, Default)]
struct LogCapture(Arc<Mutex<Vec<u8>>>);

impl io::Write for LogCapture {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for LogCapture {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[tokio::test]
async fn no_token_or_secret_reaches_logs_or_error_texts() {
    let capture = LogCapture::default();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(capture.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let (mock, client) = setup().await;
    mock.set_roles("user-1", &["secret-role-name"]);

    let (request, code) = start_login(&mock, &client).await;
    let login = client
        .complete_login(&code, &request.pkce_verifier, &request.nonce, REDIRECT)
        .await
        .unwrap();
    let refreshed = client.refresh(&login.refresh_token).await.unwrap();
    let spent = client.refresh(&login.refresh_token).await;
    let logout_token = mock.sign(&mock.logout_token_claims("sid-9"));
    client.verify_logout_token(&logout_token).await.unwrap();
    mock.set_fault(Some(Fault::InvalidGrant));
    let rejected = client.refresh(&refreshed.refresh_token).await;

    let mut texts = vec![
        format!("{login:?}"),
        format!("{request:?}"),
        format!("{refreshed:?}"),
        format!("{spent:?} {rejected:?}"),
        format!("{:?}", mock.config()),
        format!(
            "{:?}",
            client
                .complete_login(&code, &request.pkce_verifier, &request.nonce, REDIRECT)
                .await
        ),
    ];
    texts.push(String::from_utf8(capture.0.lock().unwrap().clone()).unwrap());
    let secrets = [
        login.refresh_token.expose(),
        refreshed.refresh_token.expose(),
        login.id_token.expose(),
        refreshed.id_token.as_ref().unwrap().expose(),
        request.pkce_verifier.expose(),
        super::mock::CLIENT_SECRET,
        &code,
        &logout_token,
        "secret-role-name",
    ];
    let logs = texts.last().unwrap().clone();
    assert!(!logs.is_empty(), "the capture works");
    for secret in secrets {
        for text in &texts {
            assert!(!text.contains(secret), "a secret appears in: {text}");
        }
    }
}

#[tokio::test]
async fn logout_token_needs_a_valid_expiry() {
    let (mock, client) = setup().await;
    let mut no_exp = mock.logout_token_claims("sid-9");
    no_exp.as_object_mut().unwrap().remove("exp");
    let mut expired = mock.logout_token_claims("sid-9");
    expired["exp"] = json!(1_000);
    expired["iat"] = json!(900);

    assert_eq!(
        logout_error(&mock, &client, no_exp).await,
        invalid(TokenError::MissingExpiry)
    );
    assert_eq!(
        logout_error(&mock, &client, expired).await,
        invalid(TokenError::Expired)
    );
}

#[tokio::test]
async fn authorized_party_must_match_even_with_a_single_audience() {
    let (mock, client) = setup().await;
    mock.tweak_id_token(|claims| claims["azp"] = json!("other-client"));

    assert_eq!(
        login_error(&mock, &client).await,
        invalid(TokenError::Audience)
    );
}

#[tokio::test]
async fn failed_key_downloads_also_count_against_the_cooldown() {
    let mock = MockIdentityService::start().await;
    let mut config = mock.config();
    config.jwks_refresh_cooldown = Duration::from_secs(3600);
    let client = OidcClient::new(config).unwrap();
    mock.set_discovery_down(true);
    let claims = mock.logout_token_claims("sid-9");

    for kid in ["k1", "k2", "k3"] {
        let token = mock.sign_with(MockKey::RsaA, KidMode::Fixed(kid.into()), &claims);
        assert_eq!(
            client.verify_logout_token(&token).await.unwrap_err(),
            IdentityError::Unavailable
        );
    }

    assert_eq!(mock.discovery_requests(), 1);
}

#[tokio::test]
async fn key_download_is_retried_soon_after_an_outage_and_keeps_old_keys_on_empty_sets() {
    let mock = MockIdentityService::start().await;
    let mut config = mock.config();
    config.jwks_refresh_cooldown = Duration::ZERO;
    let client = OidcClient::new(config).unwrap();
    mock.set_discovery_down(true);
    let token = mock.sign(&mock.logout_token_claims("sid-9"));
    assert_eq!(
        client.verify_logout_token(&token).await.unwrap_err(),
        IdentityError::Unavailable
    );

    mock.set_discovery_down(false);
    client
        .verify_logout_token(&token)
        .await
        .expect("works once the service is back");

    mock.publish_keys(&[]);
    let unknown = mock.sign_with(
        MockKey::RsaA,
        KidMode::Fixed("new".into()),
        &mock.logout_token_claims("sid-9"),
    );
    assert!(client.verify_logout_token(&unknown).await.is_err());
    client
        .verify_logout_token(&token)
        .await
        .expect("known keys survive an empty key set");
}
