//! Checks the binary's behaviour from the outside: help, version, `serve` and the worker.
//! The tests with a database need `DATABASE_URL` and `DATABASE_URL_APP`
//! (`docker compose up --wait`).

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use chronos_adapters::identity::mock::{CLIENT_ID, CLIENT_SECRET, MockIdentityService};
use chronos_adapters::identity::{IdentityProvider, OidcClient, code_from_callback};
use chronos_core::accounts::find_or_create_by_subject;
use chronos_core::session::{KEY_LEN, SessionKeys, SessionStore};
use sqlx::{PgPool, postgres::PgPoolOptions};

const EXIT_USAGE_ERROR: i32 = 2;
const FRONTEND_FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/frontend");
/// 32 Byte Base64 (`k1:` + 0x01 × 32); nur für diese Tests.
const SESSION_KEYS: &str = "k1:AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";

/// Die Anmeldung für Prozesse in Produktion. Der Identitätsdienst wird erst bei der ersten
/// Anmeldung abgefragt, die Adresse muss beim Start also nicht erreichbar sein.
fn oidc_env(issuer: &str) -> [(&'static str, String); 5] {
    [
        ("CHRONOS_PUBLIC_URL", "https://chronos.test".to_owned()),
        ("CHRONOS_OIDC_ISSUER", issuer.to_owned()),
        ("CHRONOS_OIDC_CLIENT_ID", "chronos".to_owned()),
        ("CHRONOS_OIDC_CLIENT_SECRET", "client-secret".to_owned()),
        ("CHRONOS_SESSION_KEYS", SESSION_KEYS.to_owned()),
    ]
}

const UNREACHABLE_ISSUER: &str = "http://127.0.0.1:9/realms/chronos";

fn chronos(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_chronos"))
        .args(args)
        .output()
        .expect("the chronos binary starts")
}

/// Runs the binary with extra environment variables, e.g. `DATABASE_URL` for `migrate`.
fn chronos_with_env(args: &[&str], env: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_chronos"))
        .args(args)
        .envs(env.iter().copied())
        .output()
        .expect("the chronos binary starts")
}

#[test]
fn help_lists_all_subcommands() {
    let output = chronos(&["--help"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for subcommand in ["serve", "worker", "migrate", "schema"] {
        assert!(
            stdout.contains(subcommand),
            "--help does not list `{subcommand}`:\n{stdout}"
        );
    }
}

#[test]
fn version_prints_package_version() {
    let output = chronos(&["--version"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout.trim(),
        format!("chronos {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn serve_with_invalid_listen_address_fails_with_config_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("serve")
        .env("CHRONOS_FRONTEND_DIR", FRONTEND_FIXTURE)
        .env("CHRONOS_LISTEN", "not-an-address")
        .env_remove("DATABASE_URL_APP")
        .output()
        .expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("CHRONOS_LISTEN"), "stderr: {stderr}");
}

#[test]
fn serve_answers_healthz_and_exits_cleanly_on_sigterm() {
    let url = std::env::var("DATABASE_URL_APP").expect("DATABASE_URL_APP is set for the test");
    let migrate_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set for the test");
    let migrated = chronos_with_env(&["migrate"], &[("DATABASE_URL", &migrate_url)]);
    assert!(migrated.status.success());

    let mut child = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("serve")
        .env("DATABASE_URL_APP", &url)
        .env("CHRONOS_FRONTEND_DIR", FRONTEND_FIXTURE)
        .env("CHRONOS_LISTEN", "127.0.0.1:0")
        // Ein strengeres RUST_LOG der Umgebung ließe die Logzeile unten aus und den Test hängen.
        .env("RUST_LOG", "info")
        .envs(oidc_env(UNREACHABLE_ISSUER))
        .stderr(Stdio::piped())
        .spawn()
        .expect("the chronos binary starts");
    let mut stderr = BufReader::new(child.stderr.take().expect("stderr is piped"));
    let mut line = String::new();
    stderr
        .read_line(&mut line)
        .expect("serve reports its address");
    let address = line
        .trim()
        .rsplit(' ')
        .next()
        .expect("the line ends with the address")
        .to_owned();

    let mut log = String::new();
    stderr
        .read_line(&mut log)
        .expect("serve logs the tzdb version");
    let entry: serde_json::Value = serde_json::from_str(&log).expect("the log line is JSON");
    assert_eq!(
        entry["fields"]["tzdb_version"],
        chronos_core::time::tzdb_version()
    );

    let mut stream = TcpStream::connect(&address).expect("serve accepts connections");
    stream
        .write_all(b"GET /healthz HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");

    let killed = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(killed.success());
    assert_eq!(child.wait().unwrap().code(), Some(0));
}

/// A running `chronos serve` against the shared, migrated database.
struct Server {
    child: Child,
    address: String,
    /// Stays open: with the read end gone, a later write to stderr would fail with EPIPE.
    _stderr: BufReader<std::process::ChildStderr>,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    /// `environment` is the value of `CHRONOS_ENV`; `None` leaves the variable unset.
    fn start(environment: Option<&str>) -> Self {
        Self::start_with(environment, &[])
    }

    /// Like [`Self::start`] with more environment variables.
    fn start_with(environment: Option<&str>, extra: &[(&str, String)]) -> Self {
        let url = std::env::var("DATABASE_URL_APP").expect("DATABASE_URL_APP is set for the test");
        let migrate_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set for the test");
        let migrated = chronos_with_env(&["migrate"], &[("DATABASE_URL", &migrate_url)]);
        assert!(migrated.status.success());

        let mut command = Command::new(env!("CARGO_BIN_EXE_chronos"));
        command
            .arg("serve")
            .env("DATABASE_URL_APP", &url)
            .env("CHRONOS_FRONTEND_DIR", FRONTEND_FIXTURE)
            .env("CHRONOS_LISTEN", "127.0.0.1:0")
            .env_remove("CHRONOS_ENV")
            .stderr(Stdio::piped());
        if let Some(value) = environment {
            command.env("CHRONOS_ENV", value);
        }
        // Ohne Testmodus verlangt `serve` die Anmeldung.
        if environment.is_none() {
            command.envs(oidc_env(UNREACHABLE_ISSUER));
        }
        command.envs(extra.iter().map(|(name, value)| (*name, value)));
        let mut child = command.spawn().expect("the chronos binary starts");
        let mut stderr = BufReader::new(child.stderr.take().expect("stderr is piped"));
        let mut line = String::new();
        stderr
            .read_line(&mut line)
            .expect("serve reports its address");
        let address = line
            .trim()
            .rsplit(' ')
            .next()
            .expect("the line ends with the address")
            .to_owned();
        Self {
            child,
            address,
            _stderr: stderr,
        }
    }

    /// Raw HTTP response to a `GET`.
    fn get(&self, path: &str) -> String {
        let mut stream = TcpStream::connect(&self.address).expect("serve accepts connections");
        let request = format!("GET {path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    }

    /// Raw HTTP response (status line, headers, body) to `POST /api/v1/operations/{name}`.
    fn post_operation(&self, name: &str, body: &str) -> String {
        let mut stream = TcpStream::connect(&self.address).expect("serve accepts connections");
        let request = format!(
            "POST /api/v1/operations/{name} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\
             Origin: https://chronos.test\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    }
}

#[test]
fn serve_without_chronos_env_does_not_enable_the_test_principal() {
    let server = Server::start(None);

    let response = server.post_operation("team.list", "{}");

    assert!(response.starts_with("HTTP/1.1 401"), "{response}");
    assert!(
        response.contains("\"code\":\"unauthenticated\""),
        "{response}"
    );
}

#[test]
fn serve_with_chronos_env_test_answers_operations_as_the_test_principal() {
    let server = Server::start(Some("test"));

    let response = server.post_operation("team.list", "{}");

    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.contains("\"teams\""), "{response}");
}

#[test]
fn serve_in_test_mode_starts_without_the_login_configuration_and_has_no_login() {
    let server = Server::start(Some("test"));

    let login = server.get("/auth/login");
    let session = server.get("/api/v1/session");

    // Ohne Anmeldung gibt es keine /auth-Routen: die Seite der Oberfläche antwortet.
    assert!(!login.starts_with("HTTP/1.1 303"), "{login}");
    assert!(session.starts_with("HTTP/1.1 200"), "{session}");
    assert!(session.contains("{\"authenticated\":false}"), "{session}");
}

#[tokio::test(flavor = "multi_thread")]
async fn serve_with_the_login_configuration_redirects_to_the_identity_service() {
    use chronos_adapters::identity::mock::MockIdentityService;

    let mock = MockIdentityService::start().await;
    let config = mock.config();
    let issuer = mock.issuer().to_owned();
    let secret = config.client_secret.unwrap().expose().to_owned();
    let (login, session) = tokio::task::spawn_blocking(move || {
        let server = Server::start_with(
            None,
            &[
                ("CHRONOS_OIDC_ISSUER", issuer),
                ("CHRONOS_OIDC_CLIENT_ID", config.client_id),
                ("CHRONOS_OIDC_CLIENT_SECRET", secret),
            ],
        );
        (server.get("/auth/login"), server.get("/api/v1/session"))
    })
    .await
    .unwrap();

    assert!(login.starts_with("HTTP/1.1 303"), "{login}");
    assert!(
        login
            .to_lowercase()
            .contains(&format!("location: {}", mock.issuer().to_lowercase())),
        "{login}"
    );
    assert!(
        login.contains("set-cookie: __Host-chronos_login="),
        "{login}"
    );
    assert!(session.contains("{\"authenticated\":false}"), "{session}");
}

#[test]
fn serve_in_production_without_the_login_configuration_fails_without_printing_secrets() {
    let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("serve")
        .env("CHRONOS_FRONTEND_DIR", FRONTEND_FIXTURE)
        .env_remove("CHRONOS_ENV")
        .env_remove("CHRONOS_PUBLIC_URL")
        .env_remove("CHRONOS_OIDC_ISSUER")
        .env_remove("CHRONOS_OIDC_CLIENT_ID")
        .env("CHRONOS_OIDC_CLIENT_SECRET", "top-secret-client-secret")
        .env("CHRONOS_SESSION_KEYS", "k1:top-secret-key-material")
        .env_remove("DATABASE_URL_APP")
        .output()
        .expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("CHRONOS_PUBLIC_URL"), "stderr: {stderr}");
    for secret in ["top-secret-client-secret", "top-secret-key-material"] {
        assert!(!stderr.contains(secret), "stderr: {stderr}");
    }
}

#[test]
fn serve_with_unusable_session_keys_fails_without_printing_them() {
    let mut command = Command::new(env!("CARGO_BIN_EXE_chronos"));
    command
        .arg("serve")
        .env("CHRONOS_FRONTEND_DIR", FRONTEND_FIXTURE)
        .env_remove("CHRONOS_ENV")
        .env_remove("DATABASE_URL_APP")
        .envs(oidc_env(UNREACHABLE_ISSUER))
        .env("CHRONOS_SESSION_KEYS", "k1:top-secret-key-material");
    let output = command.output().expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("CHRONOS_SESSION_KEYS"), "stderr: {stderr}");
    assert!(
        !stderr.contains("top-secret-key-material"),
        "stderr: {stderr}"
    );
}

#[test]
fn serve_with_unknown_chronos_env_fails_with_config_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("serve")
        .env("CHRONOS_FRONTEND_DIR", FRONTEND_FIXTURE)
        .env("CHRONOS_ENV", "staging")
        .env_remove("DATABASE_URL_APP")
        .output()
        .expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown_environment"), "stderr: {stderr}");
}

#[test]
fn serve_with_unknown_instance_label_fails_with_config_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("serve")
        .env("CHRONOS_FRONTEND_DIR", FRONTEND_FIXTURE)
        .env("CHRONOS_ENV", "test")
        .env("CHRONOS_INSTANCE_LABEL", "production")
        .env_remove("DATABASE_URL_APP")
        .output()
        .expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("CHRONOS_INSTANCE_LABEL"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("unknown_instance_label"),
        "stderr: {stderr}"
    );
}

#[test]
fn serve_without_instance_label_reports_null() {
    let server = Server::start(Some("test"));

    let response = server.get("/api/v1/instance");

    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(response.ends_with("{\"label\":null}"), "{response}");
}

#[test]
fn serve_with_instance_label_staging_reports_it_and_keeps_production_rules() {
    // Staging läuft als Produktion: das Band darf den Test-Principal nicht freischalten.
    let server = Server::start_with(None, &[("CHRONOS_INSTANCE_LABEL", "staging".to_owned())]);

    let instance = server.get("/api/v1/instance");
    let operation = server.post_operation("team.list", "{}");

    assert!(instance.starts_with("HTTP/1.1 200"), "{instance}");
    assert!(instance.ends_with("{\"label\":\"staging\"}"), "{instance}");
    assert!(operation.starts_with("HTTP/1.1 401"), "{operation}");
}

#[test]
fn serve_reports_the_vapid_public_key_only_when_configured() {
    let without = Server::start(Some("test"));
    let with = Server::start_with(
        Some("test"),
        &[("CHRONOS_VAPID_PUBLIC_KEY", "BPublic-Key_1".to_owned())],
    );

    let plain = without.get("/api/v1/instance");
    let keyed = with.get("/api/v1/instance");

    assert!(plain.ends_with("{\"label\":null}"), "{plain}");
    assert!(
        keyed.ends_with("{\"label\":null,\"vapidPublicKey\":\"BPublic-Key_1\"}"),
        "{keyed}"
    );
}

const WAIT_LIMIT: Duration = Duration::from_secs(20);

/// A running `chronos worker` against the shared, migrated database.
struct Worker {
    child: Child,
    stderr: Arc<Mutex<Vec<String>>>,
    reader: Option<thread::JoinHandle<()>>,
}

/// A failed test must not leave a worker behind that keeps processing the shared
/// database.
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Worker {
    fn start() -> Self {
        let url = std::env::var("DATABASE_URL_APP").expect("DATABASE_URL_APP is set for the test");
        let migrate_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set for the test");
        let migrated = chronos_with_env(&["migrate"], &[("DATABASE_URL", &migrate_url)]);
        assert!(migrated.status.success());
        Self::spawn(&url, &[("CHRONOS_WORKER_LOG_EVENTS", "cli.test")])
    }

    /// Starts the worker against `url` with the given extra environment and waits until the
    /// outbox processing runs.
    fn spawn(url: &str, env: &[(&str, &str)]) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_chronos"))
            .arg("worker")
            .env("DATABASE_URL_APP", url)
            .env("CHRONOS_WORKER_POLL_MS", "50")
            .envs(env.iter().copied())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the chronos binary starts");
        let stderr = Arc::new(Mutex::new(Vec::new()));
        let reader = BufReader::new(child.stderr.take().unwrap());
        let sink = Arc::clone(&stderr);
        let reader = thread::spawn(move || {
            for line in reader.lines().map_while(Result::ok) {
                sink.lock().unwrap().push(line);
            }
        });
        let worker = Self {
            child,
            stderr,
            reader: Some(reader),
        };
        worker.wait_for_log("worker started");
        worker
    }

    fn log(&self) -> String {
        self.stderr.lock().unwrap().join("\n")
    }

    fn wait_for_log(&self, needle: &str) {
        let started = Instant::now();
        while !self.log().contains(needle) {
            assert!(
                started.elapsed() < WAIT_LIMIT,
                "`{needle}` did not show up in the worker log:\n{}",
                self.log()
            );
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// Sends SIGTERM like Kubernetes and waits for the process to end.
    fn terminate(mut self) -> (std::process::ExitStatus, String) {
        let sent = Command::new("kill")
            .args(["-TERM", &self.child.id().to_string()])
            .status()
            .expect("kill runs");
        assert!(sent.success());
        let started = Instant::now();
        let status = loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                break status;
            }
            if started.elapsed() > WAIT_LIMIT {
                self.child.kill().unwrap();
                panic!("the worker ignored SIGTERM:\n{}", self.log());
            }
            thread::sleep(Duration::from_millis(20));
        };
        self.reader.take().unwrap().join().unwrap();
        let log = self.log();
        (status, log)
    }
}

async fn shared_pool() -> PgPool {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set for the test");
    PgPoolOptions::new().connect(&url).await.unwrap()
}

/// A single test, because all workers process the same database: a second worker could
/// otherwise handle the event before the first.
#[tokio::test]
async fn worker_process_handles_an_event_with_the_app_role_and_exits_cleanly_on_sigterm() {
    let pool = shared_pool().await;
    let worker = Worker::start();
    let actor: uuid::Uuid =
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(&pool)
            .await
            .unwrap();
    let correlation_id = uuid::Uuid::new_v4();
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ('cli.test', '{}', $1, $2) RETURNING id",
    )
    .bind(actor)
    .bind(correlation_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let started = Instant::now();
    loop {
        let processed: bool =
            sqlx::query_scalar("SELECT processed_at IS NOT NULL FROM outbox WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        if processed {
            break;
        }
        assert!(
            started.elapsed() < WAIT_LIMIT,
            "the worker did not process the event:\n{}",
            worker.log()
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let (status, log) = tokio::task::spawn_blocking(move || worker.terminate())
        .await
        .unwrap();
    assert_eq!(status.code(), Some(0), "log:\n{log}");
    assert!(log.contains("shutdown signal received"), "log:\n{log}");
    assert!(log.contains("worker stopped"), "log:\n{log}");
    assert!(
        log.lines()
            .any(|line| line.contains("outbox event received")
                && line.contains(&correlation_id.to_string())),
        "log:\n{log}"
    );
}

#[test]
fn serve_without_database_url_fails_with_config_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("serve")
        .env("CHRONOS_FRONTEND_DIR", FRONTEND_FIXTURE)
        .envs(oidc_env(UNREACHABLE_ISSUER))
        .env_remove("DATABASE_URL_APP")
        .output()
        .expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("DATABASE_URL_APP"), "stderr: {stderr}");
}

#[test]
fn serve_with_empty_frontend_dir_fails_with_config_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("serve")
        .env("CHRONOS_FRONTEND_DIR", "")
        .env_remove("DATABASE_URL_APP")
        .output()
        .expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("must not be empty"), "stderr: {stderr}");
}

#[test]
fn serve_with_missing_frontend_dir_fails_with_config_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("serve")
        .env("CHRONOS_FRONTEND_DIR", "/nonexistent/chronos-frontend")
        .env_remove("DATABASE_URL_APP")
        .output()
        .expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("CHRONOS_FRONTEND_DIR"), "stderr: {stderr}");
    assert!(
        stderr.contains("npm --prefix frontend run build"),
        "stderr: {stderr}"
    );
}

#[test]
fn usage_errors_are_distinguishable_from_not_implemented() {
    for args in [&["unbekannt"][..], &[][..], &["serve", "--unbekannt"][..]] {
        let output = chronos(args);
        assert_eq!(
            output.status.code(),
            Some(EXIT_USAGE_ERROR),
            "`chronos {}` is a usage error and should exit with code {EXIT_USAGE_ERROR}",
            args.join(" ")
        );
    }
}

#[test]
fn schema_lists_the_registered_operations() {
    let output = chronos(&["schema"]);
    assert!(output.status.success());
    let document: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout is one JSON document");
    let names: Vec<_> = document["operations"]
        .as_array()
        .expect("operations is a list")
        .iter()
        .map(|operation| operation["name"].as_str().expect("name is a string"))
        .collect();
    assert_eq!(
        names,
        [
            "appointment.cancel",
            "appointment.create",
            "appointment.delete",
            "appointment.get",
            "appointment.list",
            "appointment.reinstate",
            "appointment.restore",
            "appointment.update",
            "cost.list",
            "cost.summary",
            "cost.trace",
            "guest.claim",
            "guest.clear_email",
            "guest.push_subscription_add",
            "guest.push_subscription_remove",
            "guest.set_email",
            "history.list",
            "invite_link.create",
            "invite_link.list",
            "invite_link.revoke",
            "message.delete",
            "message.list",
            "message.post",
            "message.record_system",
            "message.report",
            "notification.claim",
            "notification.plan",
            "notification.recover",
            "notification.settle",
            "notification_preference.list",
            "notification_preference.set",
            "person.clear_email",
            "person.confirm_email",
            "person.get_profile",
            "person.notification_targets",
            "person.request_email_confirmation",
            "person.set_email",
            "person.update_profile",
            "push_subscription.add",
            "push_subscription.find",
            "push_subscription.list",
            "push_subscription.remove",
            "push_subscription.remove_expired",
            "response.set",
            "response.summary",
            "team.add_candidates",
            "team.add_member",
            "team.create",
            "team.delete",
            "team.delete_preview",
            "team.leave",
            "team.list",
            "team.members",
            "team.purge_expired",
            "team.remove_member",
            "team.rename",
            "team.restore",
            "team_link.preview",
            "team_link.redeem"
        ]
    );
}

/// The database `#[sqlx::test]` created for `pool`, as a URL for the child process.
fn url_of(pool: &PgPool) -> String {
    let mut url = url::Url::parse(&std::env::var("DATABASE_URL").expect("DATABASE_URL is set"))
        .expect("DATABASE_URL is a URL");
    url.set_path(pool.connect_options().get_database().expect("a database"));
    url.into()
}

/// Base64 of `[7; 32]`, the key of the session store in the test below.
const SESSION_KEY: &str = "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc=";

/// Has its own database (and the migration user, which the test database knows), so it does
/// not interfere with the test above, which shares one.
#[sqlx::test]
async fn worker_process_renews_a_due_session_and_stops_on_sigterm(pool: PgPool) {
    const REDIRECT: &str = "https://chronos.test/auth/callback";
    let mock = MockIdentityService::start().await;
    let client = OidcClient::new(mock.config()).unwrap();
    mock.set_user("kc-1", "sid-1");
    let request = client.begin_login(REDIRECT).await.unwrap();
    let callback = mock.follow_login(&request).await;
    let code = code_from_callback(&callback, &request.state).unwrap();
    let login = client
        .complete_login(&code, &request.pkce_verifier, &request.nonce, REDIRECT)
        .await
        .unwrap();
    let person = find_or_create_by_subject(&mut pool.acquire().await.unwrap(), "kc-1", None)
        .await
        .unwrap();
    let keys = SessionKeys::new("k1", [("k1".to_owned(), [7; KEY_LEN])]).unwrap();
    // Created seven hours ago, so the first renewal was due an hour ago.
    SessionStore::new(pool.clone(), keys)
        .create(
            person,
            Some("sid-1"),
            login.refresh_token.expose(),
            None,
            SystemTime::now() - Duration::from_secs(7 * 3600),
        )
        .await
        .unwrap();

    let worker = Worker::spawn(
        &url_of(&pool),
        &[
            ("CHRONOS_OIDC_ISSUER", mock.issuer()),
            ("CHRONOS_OIDC_CLIENT_ID", CLIENT_ID),
            ("CHRONOS_OIDC_CLIENT_SECRET", CLIENT_SECRET),
            ("CHRONOS_SESSION_KEYS", &format!("k1:{SESSION_KEY}")),
        ],
    );

    let started = Instant::now();
    while !sqlx::query_scalar::<_, bool>("SELECT next_refresh_at > now() FROM session")
        .fetch_one(&pool)
        .await
        .unwrap()
    {
        assert!(
            started.elapsed() < WAIT_LIMIT,
            "the worker did not renew the session:\n{}",
            worker.log()
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let (status, log) = tokio::task::spawn_blocking(move || worker.terminate())
        .await
        .unwrap();
    assert_eq!(status.code(), Some(0), "log:\n{log}");
    assert!(log.contains("heartbeat started"), "log:\n{log}");
    assert!(log.contains("heartbeat stopped"), "log:\n{log}");
    assert!(!log.contains(login.refresh_token.expose()), "log:\n{log}");
}

#[test]
fn serve_with_an_empty_operator_role_fails_before_the_database() {
    let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("serve")
        .env("CHRONOS_FRONTEND_DIR", FRONTEND_FIXTURE)
        .env_remove("CHRONOS_ENV")
        .env("DATABASE_URL_APP", "postgres://unused@127.0.0.1:9/unused")
        .envs(oidc_env(UNREACHABLE_ISSUER))
        .env("CHRONOS_OPERATOR_ROLE", "")
        .output()
        .expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("CHRONOS_OPERATOR_ROLE must not be empty"),
        "{stderr}"
    );
}

#[test]
fn worker_with_an_invalid_operator_role_fails_with_a_config_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("worker")
        .env("DATABASE_URL_APP", "postgres://unused@127.0.0.1:9/unused")
        .env("CHRONOS_OPERATOR_ROLE", "two words")
        .output()
        .expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("CHRONOS_OPERATOR_ROLE"), "{stderr}");
}

#[test]
fn worker_with_a_half_configured_identity_service_fails_with_a_config_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
        .arg("worker")
        .env("DATABASE_URL_APP", "postgres://unused@localhost/unused")
        .env("CHRONOS_OIDC_ISSUER", "https://id.example/realms/chronos")
        .output()
        .expect("the chronos binary starts");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("CHRONOS_OIDC_CLIENT_ID is missing"),
        "{stderr}"
    );
}

/// Has its own database, like the heartbeat test above.
#[sqlx::test]
async fn worker_process_purges_expired_teams_and_stops_on_sigterm(pool: PgPool) {
    let worker = Worker::spawn(&url_of(&pool), &[("CHRONOS_PURGE_INTERVAL_SECS", "1")]);
    sqlx::query(
        "INSERT INTO team (name, deleted_at, deletion_group_id) \
         VALUES ('Alt', now() - interval '31 days', gen_random_uuid())",
    )
    .execute(&pool)
    .await
    .unwrap();

    let started = Instant::now();
    while sqlx::query_scalar::<_, i64>("SELECT count(*) FROM team")
        .fetch_one(&pool)
        .await
        .unwrap()
        > 0
    {
        assert!(
            started.elapsed() < WAIT_LIMIT,
            "the worker did not purge the team:\n{}",
            worker.log()
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let (status, log) = tokio::task::spawn_blocking(move || worker.terminate())
        .await
        .unwrap();
    assert_eq!(status.code(), Some(0), "log:\n{log}");
    assert!(log.contains("purge started"), "log:\n{log}");
    assert!(log.contains("purge stopped"), "log:\n{log}");
}

#[test]
fn worker_with_an_invalid_purge_interval_fails_with_a_config_error() {
    for value in ["0", "soon"] {
        let output = Command::new(env!("CARGO_BIN_EXE_chronos"))
            .arg("worker")
            .env("DATABASE_URL_APP", "postgres://unused@localhost/unused")
            .env("CHRONOS_PURGE_INTERVAL_SECS", value)
            .output()
            .expect("the chronos binary starts");
        assert_eq!(output.status.code(), Some(1), "value {value}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("CHRONOS_PURGE_INTERVAL_SECS"), "{stderr}");
    }
}
