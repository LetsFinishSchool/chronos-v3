//! Worker process: outbox, notifications, time triggers.
//!
//! Layout and allowed dependencies: `docs/arc42/05-bausteine/02-crate-zuschnitt.md`.

mod heartbeat;
mod log_consumer;
mod plan_consumer;
mod purge;
mod runner;

pub use heartbeat::{
    ALARM_FIELD_VALUE, Clock, HeartbeatConfig, Step, SystemClock, refresh_next, run_heartbeat,
};
pub use log_consumer::LogConsumer;
pub use plan_consumer::PlanConsumer;
pub use purge::{PurgeConfig, run_purge};
pub use runner::{WorkerConfig, run};

// Placeholder until code uses the dependencies (`unused_crate_dependencies`).
use chronos_channels as _;
