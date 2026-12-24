//! Web-Prozess: HTTP-Server, Sitzung, Auslieferung der Oberfläche.
//!
//! Zuschnitt und erlaubte Abhängigkeiten: `docs/arc42/05-bausteine/02-crate-zuschnitt.md`.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::{
    Router,
    extract::{Request, State},
    http::{
        HeaderValue, StatusCode,
        header::{CACHE_CONTROL, REFERRER_POLICY},
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{any, get},
};
use chronos_core::Frame;
use chronos_core::guest::GuestStore;
use tokio::net::TcpListener;
use tower_http::services::{ServeDir, ServeFile};

mod api;
mod auth;
mod guest;
mod instance;

pub use auth::{Auth, InvalidPublicUrl};
pub use instance::{Instance, InstanceLabel, UnknownInstanceLabel};

/// Prefix reserved for the API; it never falls back to the SPA shell.
const API_PREFIX: &str = "/api";

/// All routes of the web process; the built frontend in `frontend_dir` answers everything else.
/// Operations run through `frame` (see [`api`]). With `auth` the login endpoints exist
/// (see [`auth`]); without it (outside production only) nobody can sign in.
/// `guests` serves the invite-link sessions under `/guest` and the guest cookie of operation calls.
/// `instance` is what `GET /api/v1/instance` reports, `Instance::default()` for production.
///
/// Unknown page paths get `index.html` with status 200 so the SPA can render its own "not found"
/// page. Missing assets get a real 404: a stale `index.html` asking for an old hashed script must
/// not receive HTML.
pub fn router(
    frontend_dir: &Path,
    frame: Frame,
    auth: Option<Auth>,
    guests: GuestStore,
    instance: Instance,
) -> Router {
    let index = Arc::new(frontend_dir.join(INDEX_FILE));
    // Ohne den Schalter antwortet `ServeDir` auf andere Methoden als GET und HEAD selbst mit einem
    // leeren 405 und erreicht den Fallback nie; kodierte `/api`-Pfade bekämen dann kein Fehlerformat.
    let frontend = ServeDir::new(frontend_dir)
        .call_fallback_on_method_not_allowed(true)
        .fallback(axum::routing::any(shell_or_not_found).with_state(index));
    let auth = auth.map(Arc::new);
    let mut app = Router::new().route("/healthz", get(healthz));
    if let Some(auth) = &auth {
        app = app.merge(auth::routes(Arc::clone(auth)));
    }
    app.merge(guest::routes(guests.clone(), auth.clone()))
        .merge(api::routes(frame, auth, guests, instance))
        .route(API_PREFIX, any(api::route_not_found))
        .route("/api/", any(api::route_not_found))
        .route("/api/{*path}", any(api::route_not_found))
        .fallback_service(frontend)
        .layer(middleware::from_fn(cache_control))
}

const CACHE_IMMUTABLE: &str = "public, max-age=31536000, immutable";
/// The shell must be revalidated: after a deploy it points at new hashed files.
const CACHE_REVALIDATE: &str = "no-cache";
const IMMUTABLE_ASSET_PREFIX: &str = "/_app/immutable/";
const SERVICE_WORKER_PATH: &str = "/sw.js";
const SERVICE_WORKER_ALLOWED: &str = "Service-Worker-Allowed";
/// Seiten, deren Adresse ein Token trägt (Fragment, aber auch ein späterer Wechsel der Seite
/// darf den Ursprung nicht weiterreichen): Sie geben keinen Referrer heraus (ADR-007).
const NO_REFERRER_PAGES: &[&str] = &["/gast", "/beitreten", "/gast/zurueck"];

async fn cache_control(request: Request, next: Next) -> Response {
    let path = decode_path(request.uri().path());
    let immutable = path.starts_with(IMMUTABLE_ASSET_PREFIX);
    let service_worker = path == SERVICE_WORKER_PATH;
    let no_referrer = NO_REFERRER_PAGES.iter().any(|page| {
        path == *page
            || path
                .strip_prefix(page)
                .is_some_and(|rest| rest.starts_with('/'))
    });
    let mut response = next.run(request).await;
    let status = response.status();
    if service_worker && status.is_success() {
        response
            .headers_mut()
            .insert(SERVICE_WORKER_ALLOWED, HeaderValue::from_static("/"));
    }
    if no_referrer {
        response
            .headers_mut()
            .insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    }
    let revalidated = status.is_success() || status == StatusCode::NOT_MODIFIED;
    let value = if immutable && revalidated {
        CACHE_IMMUTABLE
    } else {
        CACHE_REVALIDATE
    };
    // Antworten mit Sitzungsbezug setzen ihren Wert selbst (`no-store`) und behalten ihn.
    response
        .headers_mut()
        .entry(CACHE_CONTROL)
        .or_insert(HeaderValue::from_static(value));
    response
}

/// Entry file of the SPA build, also used as the fallback document.
pub const INDEX_FILE: &str = "index.html";

/// Extensions of files a page can request; other dotted segments stay valid SPA routes.
const ASSET_EXTENSIONS: &[&str] = &[
    "js",
    "mjs",
    "css",
    "map",
    "json",
    "txt",
    "xml",
    "html",
    "pdf",
    "wasm",
    "ico",
    "png",
    "svg",
    "webp",
    "jpg",
    "jpeg",
    "gif",
    "avif",
    "woff",
    "woff2",
    "ttf",
    "otf",
    "eot",
    "webmanifest",
    "mp4",
    "webm",
    "mp3",
    "ogg",
    "wav",
    "zip",
];

/// `ServeDir` looks files up by the decoded path, so the checks below must see it too:
/// `/%5Fapp/…` addresses `/_app/…`.
fn decode_path(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = (bytes[i] == b'%')
            .then(|| path.get(i + 1..i + 3))
            .flatten()
            .filter(|hex| hex.bytes().all(|digit| digit.is_ascii_hexdigit()))
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                decoded.push(byte);
                i += 3;
            }
            None => {
                decoded.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

/// The routes cover the literal spelling; an encoded one (`/%61pi/x`) must not get the shell either.
fn is_api_path(path: &str) -> bool {
    path == API_PREFIX || path.starts_with("/api/")
}

/// Asset paths: the build's own directory and files with a known extension (`/favicon.ico`).
fn is_asset_path(path: &str) -> bool {
    path == "/_app"
        || path.starts_with("/_app/")
        || path
            .rsplit('/')
            .next()
            .and_then(|name| name.rsplit_once('.'))
            .is_some_and(|(_, extension)| {
                ASSET_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
            })
}

async fn shell_or_not_found(State(index): State<Arc<PathBuf>>, request: Request) -> Response {
    let path = decode_path(request.uri().path());
    if is_api_path(&path) {
        return api::route_not_found().await;
    }
    if is_asset_path(&path) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match ServeFile::new(index.as_path()).try_call(request).await {
        Ok(response) if response.status() != StatusCode::NOT_FOUND => response.into_response(),
        // A vanished entry file is a server fault, not a missing page.
        Ok(_) => {
            tracing::error!(path = %index.display(), "entry file is missing");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(error) => {
            tracing::error!(path = %index.display(), %error, "cannot read entry file");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Liveness only; the schema check happens at startup.
async fn healthz() -> &'static str {
    "ok"
}

/// Serves [`router`] on `listener` until `shutdown` completes, then drains open requests.
pub async fn serve(
    listener: TcpListener,
    frontend_dir: &Path,
    frame: Frame,
    auth: Option<Auth>,
    guests: GuestStore,
    instance: Instance,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    axum::serve(
        listener,
        router(frontend_dir, frame, auth, guests, instance),
    )
    .with_graceful_shutdown(shutdown)
    .await
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use axum::{
        body::{Body, to_bytes},
        http::{Method, Request, StatusCode},
    };
    use chronos_core::{Environment, Frame, db};
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::{TcpListener, TcpStream},
        sync::oneshot,
    };
    use tower::ServiceExt;

    use super::{INDEX_FILE, Instance, InstanceLabel, decode_path, router, serve};

    const INDEX_HTML: &str = "<h1>shell</h1>";
    const ASSET: &[u8] = b"console.log('asset');\n";

    struct Frontend(PathBuf);

    impl Frontend {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("chronos-web-{}-{name}", std::process::id()));
            std::fs::create_dir_all(dir.join("_app")).unwrap();
            std::fs::write(dir.join(INDEX_FILE), INDEX_HTML).unwrap();
            std::fs::write(dir.join("_app/app.js"), ASSET).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Frontend {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A frame whose pool never connects: these tests do not reach the database.
    fn frame() -> Frame {
        let pool = db::connect_lazy("postgres://unused@localhost/unused").unwrap();
        Frame::new(pool, Environment::Production)
    }

    fn guests() -> chronos_core::guest::GuestStore {
        chronos_core::guest::GuestStore::new(
            db::connect_lazy("postgres://unused@localhost/unused").unwrap(),
        )
    }

    fn unknown_route_code(body: &[u8]) -> String {
        let body: serde_json::Value = serde_json::from_slice(body).expect("JSON error body");
        assert!(body["correlation_id"].is_string());
        body["code"].as_str().unwrap().to_owned()
    }

    async fn request(frontend: &Frontend, method: Method, path: &str) -> (StatusCode, Vec<u8>) {
        let response = router(
            frontend.path(),
            frame(),
            None,
            guests(),
            Instance::default(),
        )
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, body.to_vec())
    }

    async fn instance_request(
        method: Method,
        label: Option<InstanceLabel>,
    ) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
        let frontend = Frontend::new("instance");
        let response = router(
            frontend.path(),
            frame(),
            None,
            guests(),
            Instance {
                label,
                ..Instance::default()
            },
        )
        .oneshot(
            Request::builder()
                .method(method)
                .uri("/api/v1/instance")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, headers, body.to_vec())
    }

    #[tokio::test]
    async fn instance_without_a_label_answers_null_and_nothing_else() {
        // `frame()` ist die Produktion und es gibt keine Sitzung: der Endpunkt braucht beides nicht.
        let (status, headers, body) = instance_request(Method::GET, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers["cache-control"], "no-store");
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body, serde_json::json!({ "label": null }));
    }

    #[tokio::test]
    async fn instance_with_the_staging_label_answers_it_and_nothing_else() {
        let (status, _, body) = instance_request(Method::GET, Some(InstanceLabel::Staging)).await;
        assert_eq!(status, StatusCode::OK);
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body, serde_json::json!({ "label": "staging" }));
    }

    #[tokio::test]
    async fn instance_reports_the_vapid_key_only_when_configured() {
        let frontend = Frontend::new("instance-vapid");
        for (key, expected) in [
            (None, r#"{"label":null}"#),
            (
                Some("BKey-1_2"),
                r#"{"label":null,"vapidPublicKey":"BKey-1_2"}"#,
            ),
        ] {
            let response = router(
                frontend.path(),
                frame(),
                None,
                guests(),
                Instance {
                    label: None,
                    vapid_public_key: key.map(str::to_owned),
                },
            )
            .oneshot(
                Request::builder()
                    .uri("/api/v1/instance")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            assert_eq!(String::from_utf8_lossy(&body), expected);
        }
    }

    #[tokio::test]
    async fn instance_accepts_only_get() {
        let (status, _, body) = instance_request(Method::POST, Some(InstanceLabel::Staging)).await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(unknown_route_code(&body), "method_not_allowed");
    }

    async fn get(frontend: &Frontend, path: &str) -> (StatusCode, Vec<u8>) {
        request(frontend, Method::GET, path).await
    }

    #[tokio::test]
    async fn service_worker_is_revalidated_and_may_control_the_whole_origin() {
        let frontend = Frontend::new("service-worker");
        std::fs::write(frontend.path().join("sw.js"), "self.x = 1;\n").unwrap();
        let response = router(
            frontend.path(),
            frame(),
            None,
            guests(),
            Instance::default(),
        )
        .oneshot(
            Request::builder()
                .uri("/sw.js")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["cache-control"], "no-cache");
        assert_eq!(response.headers()["service-worker-allowed"], "/");
        assert!(
            response.headers()["content-type"]
                .to_str()
                .unwrap()
                .contains("javascript")
        );
    }

    #[tokio::test]
    async fn other_files_do_not_carry_the_service_worker_header() {
        let frontend = Frontend::new("no-sw-header");
        let response = router(
            frontend.path(),
            frame(),
            None,
            guests(),
            Instance::default(),
        )
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
        assert!(response.headers().get("service-worker-allowed").is_none());
    }

    #[tokio::test]
    async fn guest_pages_give_no_referrer_and_other_pages_set_no_policy() {
        let frontend = Frontend::new("referrer");
        for path in ["/gast", "/gast/", "/beitreten", "/gast/zurueck", "/%67ast"] {
            let response = router(
                frontend.path(),
                frame(),
                None,
                guests(),
                Instance::default(),
            )
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
            assert_eq!(response.status(), StatusCode::OK, "{path}");
            assert_eq!(
                response.headers()["referrer-policy"],
                "no-referrer",
                "{path}"
            );
        }
        for path in ["/", "/teams", "/gastronomie", "/beitreten-nein"] {
            let response = router(
                frontend.path(),
                frame(),
                None,
                guests(),
                Instance::default(),
            )
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
            assert!(
                response.headers().get("referrer-policy").is_none(),
                "{path}"
            );
        }
    }

    #[tokio::test]
    async fn healthz_returns_ok() {
        let frontend = Frontend::new("healthz");
        let (status, body) = get(&frontend, "/healthz").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, b"ok");
    }

    #[tokio::test]
    async fn root_serves_the_entry_page() {
        let frontend = Frontend::new("root");
        let (status, body) = get(&frontend, "/").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, INDEX_HTML.as_bytes());
    }

    #[tokio::test]
    async fn unknown_path_falls_back_to_the_entry_page_with_200() {
        let frontend = Frontend::new("fallback");
        for method in [Method::GET, Method::HEAD] {
            let (status, body) = request(&frontend, method.clone(), "/irgendwas/tief").await;
            assert_eq!(status, StatusCode::OK, "{method}");
            if method == Method::GET {
                assert_eq!(body, INDEX_HTML.as_bytes());
            }
        }
    }

    #[tokio::test]
    async fn missing_assets_are_404_not_the_shell() {
        let frontend = Frontend::new("missing-asset");
        for path in [
            "/_app/immutable/entry/start.OLD.js",
            "/favicon.ico",
            "/a/b.css",
        ] {
            let (status, body) = get(&frontend, path).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
            assert!(!body.starts_with(b"<h1>"), "{path}");
        }
    }

    #[tokio::test]
    async fn encoded_api_paths_never_get_the_shell() {
        let frontend = Frontend::new("api-encoded");
        for path in ["/%61pi/events", "/api%2Fevents"] {
            for method in [Method::GET, Method::POST, Method::DELETE] {
                let (status, body) = request(&frontend, method.clone(), path).await;
                assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}");
                assert_eq!(
                    unknown_route_code(&body),
                    "unknown_route",
                    "{method} {path}"
                );
            }
        }
    }

    #[test]
    fn decode_path_decodes_only_valid_hex_escapes() {
        assert_eq!(decode_path("/%5Fapp/%5fx"), "/_app/_x");
        assert_eq!(decode_path("/a%2Fb"), "/a/b");
        assert_eq!(decode_path("/%+5/%zz/%4"), "/%+5/%zz/%4");
    }

    #[tokio::test]
    async fn non_get_methods_on_page_paths_are_405() {
        let frontend = Frontend::new("methods");
        let (status, _) = request(&frontend, Method::POST, "/irgendwas").await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    }

    #[tokio::test]
    async fn vanished_entry_file_is_a_server_error() {
        let frontend = Frontend::new("vanished");
        std::fs::remove_file(frontend.path().join(INDEX_FILE)).unwrap();
        let (status, _) = get(&frontend, "/irgendwo").await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn dotted_page_paths_still_get_the_shell() {
        let frontend = Frontend::new("dotted");
        let (status, body) = get(&frontend, "/einladung/ab.cd").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, INDEX_HTML.as_bytes());
    }

    #[tokio::test]
    async fn shell_is_revalidated_and_hashed_assets_are_immutable() {
        let frontend = Frontend::new("cache");
        std::fs::create_dir_all(frontend.path().join("_app/immutable")).unwrap();
        std::fs::write(frontend.path().join("_app/immutable/a.js"), ASSET).unwrap();
        let cache = |path: &'static str| {
            let app = router(
                frontend.path(),
                frame(),
                None,
                guests(),
                Instance::default(),
            );
            async move {
                let response = app
                    .oneshot(Request::get(path).body(Body::empty()).unwrap())
                    .await
                    .unwrap();
                response.headers()[axum::http::header::CACHE_CONTROL]
                    .to_str()
                    .unwrap()
                    .to_owned()
            }
        };
        assert_eq!(cache("/").await, "no-cache");
        assert_eq!(cache("/irgendwo").await, "no-cache");
        assert_eq!(
            cache("/_app/immutable/a.js").await,
            "public, max-age=31536000, immutable"
        );
        assert_eq!(cache("/_app/immutable/fehlt.js").await, "no-cache");
    }

    #[tokio::test]
    async fn existing_file_is_served_unchanged() {
        let frontend = Frontend::new("asset");
        let (status, body) = get(&frontend, "/_app/app.js").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, ASSET);
    }

    #[tokio::test]
    async fn api_prefix_is_never_answered_by_the_shell() {
        let frontend = Frontend::new("api");
        for path in ["/api", "/api/", "/api/irgendwas", "/api/a/b"] {
            for method in [Method::GET, Method::HEAD, Method::POST] {
                let (status, body) = request(&frontend, method.clone(), path).await;
                assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}");
                assert!(!body.starts_with(b"<h1>"), "{method} {path}");
                if method != Method::HEAD {
                    assert_eq!(
                        unknown_route_code(&body),
                        "unknown_route",
                        "{method} {path}"
                    );
                }
            }
        }
    }

    async fn post_operation(
        name: &str,
        body: &str,
        headers: &[(&str, &str)],
    ) -> (StatusCode, axum::http::HeaderMap, serde_json::Value) {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let frontend = Frontend::new(&format!("op-{}", CALLS.fetch_add(1, Ordering::Relaxed)));
        let mut builder = Request::builder()
            .method(Method::POST)
            .uri(format!("/api/v1/operations/{name}"));
        for (key, value) in headers {
            builder = builder.header(*key, *value);
        }
        let response = router(
            frontend.path(),
            frame(),
            None,
            guests(),
            Instance::default(),
        )
        .oneshot(builder.body(Body::from(body.to_owned())).unwrap())
        .await
        .unwrap();
        let (parts, body) = response.into_parts();
        let body = to_bytes(body, usize::MAX).await.unwrap();
        (
            parts.status,
            parts.headers,
            serde_json::from_slice(&body).unwrap(),
        )
    }

    #[tokio::test]
    async fn operations_endpoint_without_login_is_401_with_a_correlation_id() {
        let (status, headers, body) = post_operation("team.list", "{}", &[]).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["code"], "unauthenticated");
        assert_eq!(body["params"], serde_json::json!({}));
        let header = headers["x-correlation-id"].to_str().unwrap();
        assert!(uuid::Uuid::parse_str(header).is_ok(), "{header}");
        assert_eq!(body["correlation_id"], header);
    }

    #[tokio::test]
    async fn undecodable_operation_name_gets_the_error_format() {
        let (status, headers, body) = post_operation("%FF", "{}", &[]).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["code"], "unauthenticated");
        assert!(headers.contains_key("x-correlation-id"));
    }

    #[tokio::test]
    async fn operations_endpoint_ignores_a_correlation_id_sent_by_the_client() {
        let sent = "11111111-1111-4111-8111-111111111111";
        let (_, headers, body) =
            post_operation("team.list", "{}", &[("x-correlation-id", sent)]).await;
        assert_ne!(headers["x-correlation-id"], sent);
        assert_ne!(body["correlation_id"], sent);
    }

    #[tokio::test]
    async fn other_methods_on_the_operations_path_get_the_error_format() {
        let frontend = Frontend::new("op-get");
        let response = router(
            frontend.path(),
            frame(),
            None,
            guests(),
            Instance::default(),
        )
        .oneshot(
            Request::builder()
                .uri("/api/v1/operations/team.list")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
        let (parts, body) = response.into_parts();
        let body: serde_json::Value =
            serde_json::from_slice(&to_bytes(body, usize::MAX).await.unwrap()).unwrap();

        assert_eq!(parts.status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(parts.headers["allow"], "POST");
        assert_eq!(body["code"], "method_not_allowed");
        assert_eq!(
            body["correlation_id"],
            parts.headers["x-correlation-id"].to_str().unwrap()
        );
    }

    #[tokio::test]
    async fn body_of_exactly_the_limit_still_reaches_the_handler() {
        let body = "x".repeat(crate::api::MAX_BODY_BYTES);
        let (status, _, body) = post_operation("team.create", &body, &[]).await;

        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["code"], "unauthenticated");
    }

    #[tokio::test]
    async fn oversized_body_gets_the_error_format() {
        let body = "x".repeat(crate::api::MAX_BODY_BYTES + 1);
        let (status, headers, body) = post_operation("team.create", &body, &[]).await;

        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(body["code"], "payload_too_large");
        assert_eq!(body["params"], serde_json::json!({}));
        assert_eq!(
            body["correlation_id"],
            headers["x-correlation-id"].to_str().unwrap()
        );
    }

    #[tokio::test]
    async fn serve_answers_over_tcp_and_stops_on_shutdown() {
        let frontend = Frontend::new("tcp");
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let (stop, stopped) = oneshot::channel::<()>();
        let dir = frontend.path().to_owned();
        let server = tokio::spawn(async move {
            serve(
                listener,
                &dir,
                frame(),
                None,
                guests(),
                Instance::default(),
                async {
                    let _ = stopped.await;
                },
            )
            .await
        });

        let mut stream = TcpStream::connect(address).await.unwrap();
        stream
            .write_all(b"GET /healthz HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).await.unwrap();
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        assert!(response.ends_with("ok"), "{response}");

        stop.send(()).unwrap();
        server.await.unwrap().unwrap();
    }
}
