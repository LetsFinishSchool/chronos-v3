//! Web Push (RFC 8030, Nutzlast RFC 8291, VAPID RFC 8292) über `web-push-native`.
//!
//! Die Bibliothek bleibt hinter `Channel` austauschbar (ADR-004, Punkt 5).

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use reqwest::StatusCode;
use reqwest::header::{HeaderName, HeaderValue, RETRY_AFTER};
use web_push_native::jwt_simple::algorithms::ES256KeyPair;
use web_push_native::p256::PublicKey;
use web_push_native::{Auth, WebPushBuilder};

use chronos_core::costs::{Billing, CostSink, Metered, MicroEur};

use crate::{Channel, ChannelError, Charge, Message, Outcome, PushTarget, Target};

/// Anbietername für `Cost::provider`.
pub const PROVIDER: &str = "web-push";

/// Was `Billing::quantity` zählt.
const UNIT: &str = "push";

/// Länge eines privaten P-256-Schlüssels. `ES256KeyPair::from_bytes` gerät bei jeder anderen
/// Länge in Panik (Befund aus E-002b), deshalb wird vorher geprüft.
const PRIVATE_KEY_LEN: usize = 32;
/// Obergrenze für VAPID-Ablauf; RFC 8292 erlaubt 24 Stunden.
const VAPID_VALIDITY: Duration = Duration::from_secs(12 * 60 * 60);
const TTL: Duration = Duration::from_secs(24 * 60 * 60);
/// Ein Push-Dienst soll `next_attempt_at` nicht beliebig weit hinausschieben können.
const MAX_RETRY_AFTER: Duration = TTL;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// Der private VAPID-Schlüssel. `Debug` zeigt nichts davon.
pub struct VapidKey(ES256KeyPair);

impl VapidKey {
    /// Erwartet den rohen privaten Schlüssel (32 Byte) als base64url.
    pub fn from_base64url(text: &str) -> Result<Self, PushConfigError> {
        let bytes = URL_SAFE_NO_PAD
            .decode(text.trim().trim_end_matches('='))
            .map_err(|_| PushConfigError::VapidKey("not base64url"))?;
        if bytes.len() != PRIVATE_KEY_LEN {
            return Err(PushConfigError::VapidKey("must be 32 bytes"));
        }
        ES256KeyPair::from_bytes(&bytes)
            .map(Self)
            .map_err(|_| PushConfigError::VapidKey("not a P-256 private key"))
    }
}

impl fmt::Debug for VapidKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VapidKey(..)")
    }
}

/// Ungültige Konfiguration des Push-Kanals. Die Meldung nennt nie den Schlüssel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushConfigError {
    VapidKey(&'static str),
    Subject(&'static str),
    HttpClient,
}

impl fmt::Display for PushConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VapidKey(why) => write!(f, "VAPID private key invalid: {why}"),
            Self::Subject(why) => write!(f, "VAPID subject invalid: {why}"),
            Self::HttpClient => f.write_str("HTTP client for push could not be built"),
        }
    }
}

impl std::error::Error for PushConfigError {}

/// Kanal `push`. Ein gemeinsamer HTTP-Client für alle Sendungen. Jeder Aufruf, der den
/// Push-Dienst erreicht, wird über `CostSink::metered` gemeldet (K-005, Regel 4).
#[derive(Clone, Debug)]
pub struct PushChannel<S> {
    http: reqwest::Client,
    key: Arc<VapidKey>,
    subject: Arc<str>,
    costs: S,
    /// Nur Tests sprechen mit einem lokalen Dienst ohne TLS.
    allow_plain_http: bool,
}

impl<S: CostSink> PushChannel<S> {
    /// `subject` ist ein `mailto:`- oder `https:`-Kontakt (RFC 8292, Abschnitt 2.1).
    pub fn new(key: VapidKey, subject: &str, costs: S) -> Result<Self, PushConfigError> {
        let subject = subject.trim();
        let rest = subject
            .strip_prefix("mailto:")
            .or_else(|| subject.strip_prefix("https://"))
            .ok_or(PushConfigError::Subject(
                "must start with mailto: or https://",
            ))?;
        if rest.is_empty() {
            return Err(PushConfigError::Subject("is empty after the scheme"));
        }
        Ok(Self {
            http: http_client()?,
            key: Arc::new(key),
            subject: subject.into(),
            costs,
            allow_plain_http: false,
        })
    }

    #[cfg(test)]
    fn allowing_plain_http(self) -> Self {
        Self {
            allow_plain_http: true,
            ..self
        }
    }

    fn request(
        &self,
        message: &Message,
        target: &PushTarget,
    ) -> Result<reqwest::Request, ChannelError> {
        // Die Operation `push_subscription.add` verlangt https schon beim Speichern; hier gilt es
        // als zweite Sperre, weil der Endpunkt vom Nutzer kommt und der Worker ihn aufruft.
        let endpoint = Some(target.endpoint.as_str())
            .filter(|endpoint| self.allow_plain_http || endpoint.starts_with("https://"))
            .and_then(|endpoint| endpoint.parse().ok())
            .ok_or_else(|| ChannelError::permanent("invalid subscription endpoint"))?;
        let public = decode(&target.p256dh)
            .and_then(|bytes| PublicKey::from_sec1_bytes(&bytes).ok())
            .ok_or_else(|| ChannelError::permanent("invalid subscription key"))?;
        let auth = decode(&target.auth)
            .and_then(|bytes| Auth::try_from(bytes).ok())
            .ok_or_else(|| ChannelError::permanent("invalid subscription secret"))?;

        let payload = serde_json::json!({
            "title": message.subject,
            "body": message.text,
            "url": message.url,
        })
        .to_string();
        let mut request = WebPushBuilder::new(endpoint, public, auth)
            .with_valid_duration(VAPID_VALIDITY)
            .with_vapid(&self.key.0, &self.subject)
            .build(payload)
            .map_err(|_| ChannelError::permanent("push request could not be built"))?;
        let headers = request.headers_mut();
        headers.insert("TTL", HeaderValue::from(TTL.as_secs()));
        headers.insert(
            HeaderName::from_static("urgency"),
            HeaderValue::from_static("normal"),
        );
        reqwest::Request::try_from(request)
            .map_err(|_| ChannelError::permanent("push request could not be built"))
    }
}

fn decode(text: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD
        .decode(text.trim().trim_end_matches('='))
        .ok()
}

fn http_client() -> Result<reqwest::Client, PushConfigError> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| PushConfigError::HttpClient)?
        .with_root_certificates(roots)
        .with_no_client_auth();
    reqwest::Client::builder()
        .use_preconfigured_tls(tls)
        .timeout(REQUEST_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| PushConfigError::HttpClient)
}

/// Nur ganze Sekunden: Die Datumsform von `Retry-After` kommt bei Push-Diensten praktisch nicht
/// vor; dann gilt die Wiederholungsregel des Zustelllaufs.
fn retry_after(response: &reqwest::Response) -> Option<Duration> {
    response
        .headers()
        .get(RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim()
        .parse()
        .ok()
        .map(|seconds| Duration::from_secs(seconds).min(MAX_RETRY_AFTER))
}

/// Ergebnis der Antwort des Push-Dienstes.
fn interpret(response: &reqwest::Response) -> Result<Outcome, ChannelError> {
    let status = response.status();
    match status {
        _ if status.is_success() => Ok(Outcome::Delivered),
        StatusCode::NOT_FOUND | StatusCode::GONE => Ok(Outcome::TargetGone),
        StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => {
            let reason = format!("push service answered {}", status.as_u16());
            Err(match retry_after(response) {
                Some(wait) => ChannelError::retryable_after(reason, wait),
                None => ChannelError::retryable(reason),
            })
        }
        _ if status.is_server_error() => Err(ChannelError::retryable(format!(
            "push service answered {}",
            status.as_u16()
        ))),
        _ => Err(ChannelError::permanent(format!(
            "push service answered {}",
            status.as_u16()
        ))),
    }
}

impl<S: CostSink> Channel for PushChannel<S> {
    fn name(&self) -> &'static str {
        "push"
    }

    async fn send(
        &self,
        message: &Message,
        target: &Target,
        charge: &Charge,
    ) -> Result<Outcome, ChannelError> {
        let Target::Push(target) = target else {
            return Err(ChannelError::permanent("target is not a push subscription"));
        };
        let request = self.request(message, target)?;
        let call = async {
            // Berechenbar ist, was den Push-Dienst erreicht hat, gleich mit welcher Antwort.
            // Der Dienst berechnet nichts; die Menge bleibt für die Auswertung.
            let billing = Billing {
                quantity: 1,
                amount: MicroEur::ZERO,
            };
            match self.http.execute(request).await {
                Ok(response) => match interpret(&response) {
                    Ok(value) => Metered::Succeeded { value, billing },
                    Err(error) => Metered::Failed {
                        error,
                        billing: Some(billing),
                    },
                },
                // Fehlertext von `reqwest` enthält die Adresse (den Endpunkt), daher nur die Art.
                Err(error) => Metered::Failed {
                    error: ChannelError::retryable(if error.is_timeout() {
                        "push service timed out"
                    } else if error.is_connect() {
                        "push service not reachable"
                    } else {
                        "push request failed"
                    }),
                    billing: None,
                },
            }
        };
        let settled = self.costs.metered(charge.meta(PROVIDER, UNIT), call).await;
        // Ein Fehler der Kostenerfassung darf eine zugestellte Nachricht nicht als
        // fehlgeschlagen zählen lassen; sie käme sonst doppelt an.
        if let Err(error) = settled.booking {
            tracing::error!(%error, correlation_id = %charge.correlation_id, "cost of push could not be recorded");
        }
        settled.result
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use axum::Router;
    use axum::extract::State;
    use axum::http::{HeaderMap, StatusCode};
    use axum::routing::post;
    use chronos_core::PersonId;
    use chronos_core::costs::{Attribution, CallMeta, Settled};
    use tokio::net::TcpListener;
    use uuid::Uuid;
    use web_push_native::p256::SecretKey;

    use super::*;

    /// Beispielschlüssel aus der Dokumentation von `web-push-native`; kein Geheimnis.
    const VAPID_PRIVATE: &str = "RS0WdYWWo1HajXg3NZR1olzCf31i-ZBGDkFyCs7j1jw";
    const UA_SECRET: [u8; 32] = [7; 32];
    const UA_AUTH: [u8; 16] = [9; 16];

    type Booked = (CallMeta, Option<Billing>);

    /// Hält fest, was der Kanal der Hülle meldet.
    #[derive(Clone, Debug, Default)]
    struct Recording(Arc<Mutex<Vec<Booked>>>);

    impl CostSink for Recording {
        async fn metered<T: Send, E: Send>(
            &self,
            meta: CallMeta,
            call: impl Future<Output = Metered<T, E>> + Send,
        ) -> Settled<T, E> {
            let (result, billing) = match call.await {
                Metered::Succeeded { value, billing } => (Ok(value), Some(billing)),
                Metered::Failed { error, billing } => (Err(error), billing),
            };
            self.0.lock().unwrap().push((meta, billing));
            Settled {
                result,
                booking: Ok(None),
            }
        }
    }

    fn charge() -> Charge {
        Charge {
            person: PersonId::new(Uuid::from_u128(7)),
            team: Some(Uuid::from_u128(9)),
            trigger_name: "appointment.created".to_owned(),
            correlation_id: Uuid::from_u128(42),
        }
    }

    type Seen = Arc<Mutex<Vec<(HeaderMap, Vec<u8>)>>>;

    #[derive(Clone, Default)]
    struct Service {
        status: u16,
        retry_after: Option<&'static str>,
        seen: Seen,
    }

    async fn serve(service: Service) -> (String, Service) {
        async fn handle(
            State(service): State<Service>,
            headers: HeaderMap,
            body: axum::body::Bytes,
        ) -> (StatusCode, HeaderMap) {
            service.seen.lock().unwrap().push((headers, body.to_vec()));
            let mut answer = HeaderMap::new();
            if let Some(wait) = service.retry_after {
                answer.insert("retry-after", wait.parse().unwrap());
            }
            (StatusCode::from_u16(service.status).unwrap(), answer)
        }
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new()
            .route("/push", post(handle))
            .with_state(service.clone());
        tokio::spawn(async move { axum::serve(listener, app).await });
        (format!("http://{address}/push"), service)
    }

    fn channel() -> PushChannel<Recording> {
        channel_with(Recording::default())
    }

    fn channel_with(costs: Recording) -> PushChannel<Recording> {
        let key = VapidKey::from_base64url(VAPID_PRIVATE).unwrap();
        PushChannel::new(key, "mailto:ops@example.org", costs)
            .unwrap()
            .allowing_plain_http()
    }

    fn target(endpoint: &str) -> Target {
        let secret = SecretKey::from_slice(&UA_SECRET).unwrap();
        let public = secret.public_key().to_sec1_bytes();
        Target::Push(PushTarget {
            endpoint: endpoint.to_owned(),
            p256dh: URL_SAFE_NO_PAD.encode(public),
            auth: URL_SAFE_NO_PAD.encode(UA_AUTH),
        })
    }

    fn message() -> Message {
        Message {
            subject: "Neuer Termin".to_owned(),
            text: "Sommerlager am Samstag".to_owned(),
            url: "https://chronos.example/t/1".to_owned(),
        }
    }

    async fn send_to(
        status: u16,
        retry_after: Option<&'static str>,
    ) -> (Result<Outcome, ChannelError>, Service) {
        let (endpoint, service) = serve(Service {
            status,
            retry_after,
            ..Service::default()
        })
        .await;
        let result = channel()
            .send(&message(), &target(&endpoint), &charge())
            .await;
        (result, service)
    }

    #[tokio::test]
    async fn a_valid_subscription_receives_the_encrypted_message_with_vapid_and_ttl() {
        let (result, service) = send_to(201, None).await;

        assert_eq!(result, Ok(Outcome::Delivered));
        let seen = service.seen.lock().unwrap();
        let [(headers, body)] = seen.as_slice() else {
            panic!("expected exactly one request");
        };
        let authorization = headers["authorization"].to_str().unwrap();
        assert!(authorization.starts_with("vapid t="), "{authorization}");
        assert!(authorization.contains(", k="));
        assert_eq!(headers["content-encoding"], "aes128gcm");
        assert_eq!(headers["ttl"], "86400");
        assert_eq!(headers["urgency"], "normal");

        let secret = SecretKey::from_slice(&UA_SECRET).unwrap();
        let plain = web_push_native::decrypt(body.clone(), &secret, &UA_AUTH).unwrap();
        let json: serde_json::Value = serde_json::from_slice(&plain).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "title": "Neuer Termin",
                "body": "Sommerlager am Samstag",
                "url": "https://chronos.example/t/1",
            })
        );
    }

    #[tokio::test]
    async fn the_vapid_token_expires_within_twelve_hours() {
        let (_, service) = send_to(201, None).await;

        let seen = service.seen.lock().unwrap();
        let authorization = seen[0].0["authorization"].to_str().unwrap();
        let token = authorization
            .strip_prefix("vapid t=")
            .and_then(|rest| rest.split(',').next())
            .unwrap();
        let claims = token.split('.').nth(1).unwrap();
        let claims: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(claims).unwrap()).unwrap();
        let lifetime = claims["exp"].as_u64().unwrap() - claims["iat"].as_u64().unwrap();
        assert!(lifetime <= 12 * 60 * 60, "{lifetime}");
        assert_eq!(claims["sub"], "mailto:ops@example.org");
    }

    #[tokio::test]
    async fn a_missing_or_expired_subscription_is_gone_and_not_retried() {
        for status in [404, 410] {
            let (result, service) = send_to(status, None).await;

            assert_eq!(result, Ok(Outcome::TargetGone), "{status}");
            assert_eq!(service.seen.lock().unwrap().len(), 1);
        }
    }

    #[tokio::test]
    async fn overload_is_retryable_after_the_requested_wait() {
        for status in [429, 503] {
            let (result, _) = send_to(status, Some("120")).await;

            let error = result.unwrap_err();
            assert!(error.retryable, "{status}");
            assert_eq!(
                error.retry_after,
                Some(Duration::from_secs(120)),
                "{status}"
            );
        }
    }

    #[tokio::test]
    async fn an_excessive_retry_after_is_capped_at_the_message_lifetime() {
        let (result, _) = send_to(429, Some("99999999999")).await;

        assert_eq!(result.unwrap_err().retry_after, Some(TTL));
    }

    #[tokio::test]
    async fn a_plain_http_endpoint_is_refused_by_default() {
        let (endpoint, service) = serve(Service {
            status: 201,
            ..Service::default()
        })
        .await;
        let key = VapidKey::from_base64url(VAPID_PRIVATE).unwrap();
        let strict = PushChannel::new(key, "mailto:ops@example.org", Recording::default()).unwrap();

        let error = strict
            .send(&message(), &target(&endpoint), &charge())
            .await
            .unwrap_err();

        assert!(!error.retryable);
        assert!(service.seen.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn overload_without_a_wait_is_retryable_without_one() {
        let (result, _) = send_to(429, None).await;

        let error = result.unwrap_err();
        assert!(error.retryable);
        assert_eq!(error.retry_after, None);
    }

    #[tokio::test]
    async fn server_errors_are_retryable_and_client_errors_are_not() {
        let (server, _) = send_to(500, None).await;
        let (client, _) = send_to(400, None).await;
        let (too_large, _) = send_to(413, None).await;

        assert!(server.unwrap_err().retryable);
        assert!(!client.unwrap_err().retryable);
        assert!(!too_large.unwrap_err().retryable);
    }

    #[tokio::test]
    async fn an_unreachable_service_is_retryable_and_the_error_hides_the_endpoint() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);

        let result = channel()
            .send(
                &message(),
                &target(&format!("http://{address}/geheim")),
                &charge(),
            )
            .await;

        let error = result.unwrap_err();
        assert!(error.retryable);
        assert!(!error.reason.contains("geheim"), "{}", error.reason);
        assert!(!error.reason.contains(&address.port().to_string()));
    }

    #[tokio::test]
    async fn a_malformed_subscription_is_a_permanent_error_not_a_panic() {
        let valid = target("http://127.0.0.1:1/push");
        let Target::Push(valid) = valid else {
            unreachable!()
        };
        let cases = [
            PushTarget {
                endpoint: "kein uri".to_owned(),
                ..valid.clone()
            },
            PushTarget {
                p256dh: "***".to_owned(),
                ..valid.clone()
            },
            PushTarget {
                p256dh: URL_SAFE_NO_PAD.encode([1u8; 65]),
                ..valid.clone()
            },
            PushTarget {
                auth: URL_SAFE_NO_PAD.encode([1u8; 15]),
                ..valid.clone()
            },
            PushTarget {
                auth: URL_SAFE_NO_PAD.encode([1u8; 17]),
                ..valid.clone()
            },
            PushTarget {
                auth: String::new(),
                ..valid
            },
        ];

        for case in cases {
            let error = channel()
                .send(&message(), &Target::Push(case), &charge())
                .await
                .unwrap_err();
            assert!(!error.retryable);
        }
    }

    #[tokio::test]
    async fn a_call_that_reaches_the_service_is_reported_once_as_a_cost() {
        for status in [201, 410, 429, 500, 400] {
            let costs = Recording::default();
            let (endpoint, _) = serve(Service {
                status,
                ..Service::default()
            })
            .await;

            let _ = channel_with(costs.clone())
                .send(&message(), &target(&endpoint), &charge())
                .await;

            let booked = costs.0.lock().unwrap();
            let [(meta, billing)] = booked.as_slice() else {
                panic!("expected exactly one booking for {status}");
            };
            assert_eq!(meta.provider, "web-push");
            assert_eq!(meta.unit, "push");
            assert_eq!(meta.trigger_name, "appointment.created");
            assert_eq!(meta.correlation_id, Uuid::from_u128(42));
            assert_eq!(meta.attribution, Attribution::Team(Uuid::from_u128(9)));
            assert_eq!(billing.map(|b| b.quantity), Some(1), "{status}");
        }
    }

    #[tokio::test]
    async fn an_unreachable_service_is_metered_without_a_bill() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        drop(listener);
        let costs = Recording::default();

        let _ = channel_with(costs.clone())
            .send(
                &message(),
                &target(&format!("http://{address}/p")),
                &charge(),
            )
            .await;

        let booked = costs.0.lock().unwrap();
        assert_eq!(booked.len(), 1);
        assert!(booked[0].1.is_none());
    }

    #[tokio::test]
    async fn an_address_target_is_refused() {
        let error = channel()
            .send(
                &message(),
                &Target::Address("a@example.org".to_owned()),
                &charge(),
            )
            .await
            .unwrap_err();

        assert!(!error.retryable);
    }

    #[test]
    fn a_vapid_key_of_the_wrong_length_is_an_error_not_a_panic() {
        for length in [0usize, 1, 31, 33, 64, 65] {
            let text = URL_SAFE_NO_PAD.encode(vec![1u8; length]);

            assert_eq!(
                VapidKey::from_base64url(&text).unwrap_err(),
                PushConfigError::VapidKey("must be 32 bytes"),
                "{length}"
            );
        }
    }

    #[test]
    fn a_vapid_key_that_is_not_a_valid_scalar_or_not_base64url_is_an_error() {
        assert!(VapidKey::from_base64url(&URL_SAFE_NO_PAD.encode([0u8; 32])).is_err());
        assert!(VapidKey::from_base64url(&URL_SAFE_NO_PAD.encode([255u8; 32])).is_err());
        assert!(VapidKey::from_base64url("***").is_err());
        assert!(VapidKey::from_base64url("").is_err());
    }

    #[test]
    fn a_valid_key_is_accepted_with_surrounding_whitespace_and_padding() {
        assert!(VapidKey::from_base64url(&format!(" {VAPID_PRIVATE}=\n")).is_ok());
    }

    #[test]
    fn the_subject_must_be_mailto_or_https() {
        let key = || VapidKey::from_base64url(VAPID_PRIVATE).unwrap();

        assert!(PushChannel::new(key(), "mailto:ops@example.org", Recording::default()).is_ok());
        assert!(
            PushChannel::new(
                key(),
                "https://chronos.example/kontakt",
                Recording::default()
            )
            .is_ok()
        );
        for bad in [
            "",
            "ops@example.org",
            "http://x.example",
            "mailto:",
            "https://",
        ] {
            assert!(
                matches!(
                    PushChannel::new(key(), bad, Recording::default()),
                    Err(PushConfigError::Subject(_))
                ),
                "{bad}"
            );
        }
    }

    #[test]
    fn debug_output_hides_the_key() {
        let key = VapidKey::from_base64url(VAPID_PRIVATE).unwrap();
        let channel =
            PushChannel::new(key, "mailto:ops@example.org", Recording::default()).unwrap();

        assert!(!format!("{channel:?}").contains(VAPID_PRIVATE));
    }
}
