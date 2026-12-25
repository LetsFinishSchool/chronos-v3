//! Einstiegspunkt: ein Binary mit Unterbefehlen für alle Prozesse (ADR-002, ADR-011).
//!
//! Zuschnitt und erlaubte Abhängigkeiten: `docs/arc42/05-bausteine/02-crate-zuschnitt.md`.

use std::future::Future;
use std::io::Write;
use std::net::SocketAddr;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use chronos_core::db::{self, SchemaError};
use chronos_core::session::SessionStore;
use chronos_core::{ConsumerRegistry, Environment, Frame, Outbox};
use chronos_i18n::Catalog;
use chronos_worker::{
    ChannelRegistry, HeartbeatConfig, LogConsumer, PlanConsumer, RemindersConfig, Renderer,
    SystemClock, SystemMessageConsumer, WorkerConfig, run_delivery, run_heartbeat, run_purge,
    run_reminders,
};
use clap::{Parser, Subcommand};
use sqlx::PgPool;
use sqlx::migrate::Migrator;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

mod cost_config;
mod delivery_config;
mod heartbeat_config;
mod purge_config;
mod push_config;
mod smtp_config;

// Bindet die Fachbereiche ein, damit ihre Operationen (Registrierung über
// `inventory` in `chronos-core`) gelinkt werden, obwohl `chronos-web` sie
// nicht kennt.
use chronos_domain::messages::SYSTEM_MESSAGE_EVENTS;
use chronos_domain::notifications::planned_events;

use chronos_channels::{EmailChannel, PushChannel};
use chronos_core::costs::{CostRecorder, CostSink, RecordingCostSink};
// Platzhalter, bis das Zusammenstecken die Abhängigkeiten nutzt (`unused_crate_dependencies`).
use chronos_core as _;

mod auth_config;
mod instance_config;

/// Alle Migrationen, eingebettet aus `crates/chronos/migrations/` (ADR-011).
static MIGRATOR: Migrator = sqlx::migrate!();

/// `EX_TEMPFAIL`: die Schemaversion passte nicht innerhalb der Wartezeit.
const EXIT_SCHEMA_NOT_READY: u8 = 75;
const EXIT_FAILURE: u8 = 1;

/// Migrationsbenutzer (DDL-Rechte), nur für `migrate`.
const ENV_MIGRATE_URL: &str = "DATABASE_URL";
/// Anwendungsbenutzer ohne DDL-Rechte, für `serve` und `worker`.
const ENV_APP_URL: &str = "DATABASE_URL_APP";
const ENV_SCHEMA_WAIT_SECS: &str = "CHRONOS_SCHEMA_WAIT_SECS";
const ENV_LISTEN: &str = "CHRONOS_LISTEN";
const DEFAULT_LISTEN: &str = "127.0.0.1:8080";
const ENV_FRONTEND_DIR: &str = "CHRONOS_FRONTEND_DIR";
/// Build output of `npm --prefix frontend run build`, relative to the working directory.
const DEFAULT_FRONTEND_DIR: &str = "frontend/app/build";
const ENV_WORKER_POLL_MS: &str = "CHRONOS_WORKER_POLL_MS";
const ENV_WORKER_BATCH_SIZE: &str = "CHRONOS_WORKER_BATCH_SIZE";
/// Comma-separated event types the `LogConsumer` is registered for.
const ENV_WORKER_LOG_EVENTS: &str = "CHRONOS_WORKER_LOG_EVENTS";
/// Links in mails are paths; without the public address they are unusable.
const ENV_PUBLIC_URL: &str = "CHRONOS_PUBLIC_URL";
/// Nur für lokale Entwicklung: `serve` und `worker` migrieren vor dem Start selbst.
const ENV_MIGRATE_ON_START: &str = "CHRONOS_MIGRATE_ON_START";

/// Chronos: Termine und Veranstaltungen für ehrenamtliche Leitungsteams.
#[derive(Debug, Parser)]
#[command(name = "chronos", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Startet den Web-Prozess (HTTP-Server und Oberfläche).
    Serve,
    /// Startet den Worker-Prozess (Outbox, Zeitauslöser, Benachrichtigung).
    Worker,
    /// Spielt die Datenbankmigrationen ein (Umgebung: DATABASE_URL).
    Migrate,
    /// Schreibt die Beschreibung aller Operationen als JSON nach stdout (kein Datenbankzugriff).
    Schema,
}

impl Command {
    fn name(&self) -> &'static str {
        match self {
            Command::Serve => "serve",
            Command::Worker => "worker",
            Command::Migrate => "migrate",
            Command::Schema => "schema",
        }
    }
}

#[derive(Debug)]
enum Failure {
    Config(String),
    Database(sqlx::Error),
    Migration(sqlx::migrate::MigrateError),
    Schema(SchemaError),
    Io(std::io::Error),
}

impl Failure {
    fn exit_code(&self) -> u8 {
        match self {
            Failure::Schema(SchemaError::Outdated { .. }) => EXIT_SCHEMA_NOT_READY,
            _ => EXIT_FAILURE,
        }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Config(message) => f.write_str(message),
            Failure::Database(error) => write!(f, "database error: {error}"),
            Failure::Migration(error) => write!(f, "migration failed: {error}"),
            Failure::Schema(error) => error.fmt(f),
            Failure::Io(error) => write!(f, "I/O error: {error}"),
        }
    }
}

fn required_env(name: &str) -> Result<String, Failure> {
    std::env::var(name)
        .map_err(|_| Failure::Config(format!("environment variable {name} is missing")))
}

fn schema_wait() -> Result<Duration, Failure> {
    match std::env::var(ENV_SCHEMA_WAIT_SECS) {
        Err(_) => Ok(db::DEFAULT_SCHEMA_WAIT),
        Ok(value) => value.parse().map(Duration::from_secs).map_err(|_| {
            Failure::Config(format!(
                "{ENV_SCHEMA_WAIT_SECS} must be a whole number of seconds"
            ))
        }),
    }
}

fn listen_address() -> Result<SocketAddr, Failure> {
    let value = std::env::var(ENV_LISTEN).unwrap_or_else(|_| DEFAULT_LISTEN.to_owned());
    value.parse().map_err(|_| {
        Failure::Config(format!(
            "{ENV_LISTEN} must be an address like {DEFAULT_LISTEN}, got `{value}`"
        ))
    })
}

/// The built frontend; without an entry file `serve` would answer every page with an error.
fn frontend_dir() -> Result<PathBuf, Failure> {
    let dir = match std::env::var(ENV_FRONTEND_DIR) {
        Ok(value) if value.is_empty() => {
            return Err(Failure::Config(format!(
                "{ENV_FRONTEND_DIR} must not be empty"
            )));
        }
        Ok(value) => PathBuf::from(value),
        Err(std::env::VarError::NotPresent) => PathBuf::from(DEFAULT_FRONTEND_DIR),
        Err(std::env::VarError::NotUnicode(_)) => {
            return Err(Failure::Config(format!(
                "{ENV_FRONTEND_DIR} must be valid UTF-8"
            )));
        }
    };
    if dir.join(chronos_web::INDEX_FILE).is_file() {
        Ok(dir)
    } else {
        Err(Failure::Config(format!(
            "{ENV_FRONTEND_DIR} (`{}`) has no {}; build the frontend with `npm --prefix frontend run build`",
            dir.display(),
            chronos_web::INDEX_FILE
        )))
    }
}

/// Completes on SIGTERM (container stop) or Ctrl+C.
fn shutdown_signal() -> Result<impl Future<Output = ()> + Send + 'static, Failure> {
    let mut sigterm = signal(SignalKind::terminate()).map_err(Failure::Io)?;
    let mut sigint = signal(SignalKind::interrupt()).map_err(Failure::Io)?;
    Ok(async move {
        tokio::select! {
            _ = sigterm.recv() => {}
            _ = sigint.recv() => {}
        }
    })
}

async fn serve() -> Result<(), Failure> {
    init_logging();
    let address = listen_address()?;
    let frontend = frontend_dir()?;
    let environment =
        Environment::from_env().map_err(|error| Failure::Config(error.to_string()))?;
    let instance = instance_config::load(|name| std::env::var(name)).map_err(Failure::Config)?;
    let auth_settings = auth_config::load(
        environment,
        &auth_config::Sources {
            variable: &|name| std::env::var(name).ok(),
            file: &|path| std::fs::read_to_string(path),
        },
    )
    .map_err(Failure::Config)?;
    let pool = ensure_schema().await?;
    let auth = auth_settings
        .map(|settings| auth_config::build(settings, pool.clone()))
        .transpose()
        .map_err(Failure::Config)?;
    let listener = TcpListener::bind(address).await.map_err(Failure::Io)?;
    let bound = listener.local_addr().map_err(Failure::Io)?;
    let shutdown = shutdown_signal()?;
    eprintln!("chronos serve: listening on {bound}");
    // Nach der Adresszeile: Tests und Betriebsskripte lesen die erste Zeile von stderr.
    info!(
        tzdb_version = chronos_core::time::tzdb_version(),
        "embedded time zone database"
    );
    chronos_web::serve(
        listener,
        &frontend,
        Frame::new(pool.clone(), environment),
        auth,
        chronos_core::guest::GuestStore::new(pool),
        instance,
        shutdown,
    )
    .await
    .map_err(Failure::Io)
}

async fn migrate() -> Result<(), Failure> {
    let pool = db::connect(&required_env(ENV_MIGRATE_URL)?)
        .await
        .map_err(Failure::Database)?;
    MIGRATOR.run(&pool).await.map_err(Failure::Migration)?;
    eprintln!(
        "chronos migrate: schema at version {}",
        db::required_version(&MIGRATOR)
    );
    Ok(())
}

/// Gemeinsamer Start von Web und Worker: Schemaversion prüfen, nie selbst migrieren
/// (außer lokal per Schalter).
async fn ensure_schema() -> Result<PgPool, Failure> {
    let wait = schema_wait()?;
    if std::env::var_os(ENV_MIGRATE_ON_START).is_some() {
        migrate().await?;
    }
    let pool = db::connect_lazy(&required_env(ENV_APP_URL)?).map_err(Failure::Database)?;
    db::wait_for_schema(&pool, &MIGRATOR, wait)
        .await
        .map_err(Failure::Schema)?;
    Ok(pool)
}

fn worker_config(poll_ms: Option<&str>, batch_size: Option<&str>) -> Result<WorkerConfig, Failure> {
    let mut config = WorkerConfig::default();
    if let Some(value) = poll_ms {
        config.poll_interval = value
            .parse()
            .ok()
            .filter(|millis| *millis > 0)
            .map(Duration::from_millis)
            .ok_or_else(|| {
                Failure::Config(format!(
                    "{ENV_WORKER_POLL_MS} must be a whole number of milliseconds greater than zero"
                ))
            })?;
    }
    if let Some(value) = batch_size {
        config.batch_size = value.parse::<NonZeroU32>().map_err(|_| {
            Failure::Config(format!(
                "{ENV_WORKER_BATCH_SIZE} must be a whole number greater than zero"
            ))
        })?;
    }
    Ok(config)
}

/// Structured log (JSON, one line per entry) on stderr; level via `RUST_LOG`.
fn init_logging() {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_writer(std::io::stderr)
        .init();
}

/// Cancels the returned token on SIGTERM or SIGINT.
fn shutdown_on_signal() -> Result<CancellationToken, Failure> {
    let signalled = shutdown_signal()?;
    let token = CancellationToken::new();
    let on_signal = token.clone();
    tokio::spawn(async move {
        signalled.await;
        info!("shutdown signal received");
        on_signal.cancel();
    });
    Ok(token)
}

/// Ohne `CHRONOS_SMTP_HOST` startet der Worker trotzdem; der Kanal fehlt dann (#323 ordnet
/// Benachrichtigungen ohne Kanal zu).
fn email_channel<S: CostSink>(
    get: impl Fn(&str) -> Option<String>,
    costs: S,
) -> Result<Option<EmailChannel<S>>, Failure> {
    let Some(config) = smtp_config::from_env(get).map_err(Failure::Config)? else {
        warn!("email channel is off: {} is not set", smtp_config::ENV_HOST);
        return Ok(None);
    };
    let channel = EmailChannel::new(&config, costs).map_err(|e| Failure::Config(e.to_string()))?;
    info!("email channel is configured");
    Ok(Some(channel))
}

/// Jeder gebaute Kanal wird angemeldet. Ohne angemeldeten Kanal bleiben dessen Zeilen `pending`,
/// und der Zustelllauf warnt beim Start.
fn delivery_channels<S: CostSink + 'static>(
    email: Option<EmailChannel<S>>,
    push: Option<PushChannel<S>>,
) -> ChannelRegistry {
    let mut channels = ChannelRegistry::new();
    if let Some(email) = email {
        channels.register(email);
    }
    if let Some(push) = push {
        channels.register(push);
    }
    channels
}

async fn worker() -> Result<(), Failure> {
    init_logging();
    let config = worker_config(
        std::env::var(ENV_WORKER_POLL_MS).ok().as_deref(),
        std::env::var(ENV_WORKER_BATCH_SIZE).ok().as_deref(),
    )?;
    let identity = auth_config::load_identity(&auth_config::Sources {
        variable: &|name| std::env::var(name).ok(),
        file: &|path| std::fs::read_to_string(path),
    })
    .map_err(Failure::Config)?;
    let heartbeat =
        heartbeat_config::from_env(|name| std::env::var(name).ok()).map_err(Failure::Config)?;
    let purge = purge_config::from_env(|name| std::env::var(name).ok()).map_err(Failure::Config)?;
    let delivery = delivery_config::from_env(|name| std::env::var(name).ok(), config.poll_interval)
        .map_err(Failure::Config)?;
    let tariffs =
        cost_config::from_env(|name| std::env::var(name).ok()).map_err(Failure::Config)?;
    let pool = ensure_schema().await?;
    let costs = RecordingCostSink::new(CostRecorder::new(pool.clone()), tariffs);
    let email = email_channel(|name| std::env::var(name).ok(), costs.clone())?;
    let push =
        push_config::load(|name| std::env::var(name).ok(), costs).map_err(Failure::Config)?;
    if push.is_none() {
        warn!("push channel is off: CHRONOS_VAPID_PRIVATE_KEY is not set");
    }
    let shutdown = shutdown_on_signal()?;
    // The worker never uses the test principal; the rule actor works in every environment.
    let frame = Frame::new(pool.clone(), Environment::Production);
    // Events without a planner and without an entry in the log list count as "no consumer".
    let mut registry = ConsumerRegistry::new();
    for event in planned_events() {
        registry.register(event, PlanConsumer::new(frame.clone()));
    }
    for event in SYSTEM_MESSAGE_EVENTS {
        registry.register(event, SystemMessageConsumer::new(frame.clone()));
    }
    let logged = std::env::var(ENV_WORKER_LOG_EVENTS).unwrap_or_default();
    for event in logged.split(',').map(str::trim).filter(|e| !e.is_empty()) {
        registry.register(event, LogConsumer);
    }
    let outbox = Outbox::new(pool.clone());
    let processing = chronos_worker::run(&outbox, &registry, &config, shutdown.clone());
    let purging = run_purge(&frame, &purge, shutdown.clone());
    let reminders = RemindersConfig::default();
    let reminding = run_reminders(&frame, &SystemClock, &reminders, shutdown.clone());
    let channels = delivery_channels(email, push);
    let public_url = std::env::var(ENV_PUBLIC_URL).unwrap_or_default();
    if public_url.trim().is_empty() {
        warn!("{ENV_PUBLIC_URL} is not set: links in mails will be relative and unusable");
    }
    let renderer = Renderer::new(Catalog::new()).with_public_url(&public_url);
    let delivering = run_delivery(&frame, &channels, &renderer, &delivery, shutdown.clone());
    let Some(identity) = identity else {
        info!("session heartbeat is off: no identity service is configured");
        tokio::join!(processing, purging, reminding, delivering);
        return Ok(());
    };
    let client = auth_config::oidc_client(&identity).map_err(Failure::Config)?;
    let heartbeat = HeartbeatConfig {
        operator_role: identity.operator_role,
        ..heartbeat
    };
    let store = SessionStore::new(pool, identity.session_keys);
    tokio::join!(
        processing,
        purging,
        reminding,
        delivering,
        run_heartbeat(&store, &client, &SystemClock, &heartbeat, shutdown)
    );
    Ok(())
}

fn schema() -> Result<(), Failure> {
    let mut document = serde_json::to_string_pretty(&Frame::schema_document())
        .map_err(|error| Failure::Config(format!("schema is not valid JSON: {error}")))?;
    document.push('\n');
    std::io::stdout()
        .write_all(document.as_bytes())
        .map_err(Failure::Io)
}

async fn run(command: &Command) -> Result<u8, Failure> {
    match command {
        Command::Migrate => migrate().await.map(|()| 0),
        Command::Serve => serve().await.map(|()| 0),
        Command::Worker => worker().await.map(|()| 0),
        Command::Schema => schema().map(|()| 0),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli.command).await {
        Ok(code) => ExitCode::from(code),
        Err(failure) => {
            eprintln!("chronos {}: {failure}", cli.command.name());
            ExitCode::from(failure.exit_code())
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::time::Duration;

    use clap::CommandFactory;

    use chronos_core::costs::NoopCostSink;

    use super::{Cli, delivery_channels, email_channel, worker_config};

    #[test]
    fn cli_definition_is_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn the_worker_starts_without_an_email_channel_when_no_smtp_host_is_set() {
        assert!(email_channel(|_| None, NoopCostSink).unwrap().is_none());
    }

    #[test]
    fn the_email_channel_is_built_from_a_complete_configuration() {
        let channel = email_channel(
            |name| match name {
                "CHRONOS_SMTP_HOST" => Some("smtp.example.org".to_owned()),
                "CHRONOS_SMTP_FROM" => Some("chronos@example.org".to_owned()),
                _ => None,
            },
            NoopCostSink,
        );

        assert!(channel.unwrap().is_some());
    }

    #[test]
    fn a_built_email_channel_is_registered_for_delivery() {
        let email = email_channel(
            |name| match name {
                "CHRONOS_SMTP_HOST" => Some("smtp.example.org".to_owned()),
                "CHRONOS_SMTP_FROM" => Some("chronos@example.org".to_owned()),
                _ => None,
            },
            NoopCostSink,
        )
        .unwrap();

        assert_eq!(delivery_channels(email, None).names(), ["email"]);
    }

    #[test]
    fn without_any_built_channel_none_is_registered() {
        assert!(
            delivery_channels::<NoopCostSink>(None, None)
                .names()
                .is_empty()
        );
    }

    #[test]
    fn a_ca_file_that_cannot_be_read_stops_the_email_channel() {
        let error = email_channel(
            |name| match name {
                "CHRONOS_SMTP_HOST" => Some("smtp.example.org".to_owned()),
                "CHRONOS_SMTP_FROM" => Some("chronos@example.org".to_owned()),
                "CHRONOS_SMTP_CA_FILE" => Some("/nonexistent/ca.crt".to_owned()),
                _ => None,
            },
            NoopCostSink,
        )
        .err()
        .expect("refused");

        assert!(error.to_string().contains("/nonexistent/ca.crt"), "{error}");
    }

    #[test]
    fn worker_config_defaults_to_two_seconds_and_fifty_events() {
        let config = worker_config(None, None).unwrap();
        assert_eq!(config.poll_interval, Duration::from_secs(2));
        assert_eq!(config.batch_size, NonZeroU32::new(50).unwrap());
    }

    #[test]
    fn worker_config_reads_both_values() {
        let config = worker_config(Some("250"), Some("7")).unwrap();
        assert_eq!(config.poll_interval, Duration::from_millis(250));
        assert_eq!(config.batch_size, NonZeroU32::new(7).unwrap());
    }

    #[test]
    fn worker_config_rejects_invalid_values() {
        assert!(worker_config(Some("soon"), None).is_err());
        assert!(worker_config(Some("0"), None).is_err());
        assert!(worker_config(None, Some("0")).is_err());
        assert!(worker_config(None, Some("-1")).is_err());
    }
}
