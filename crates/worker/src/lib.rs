//! Worker process: outbox, notifications, time triggers.
//!
//! Layout and allowed dependencies: `docs/arc42/05-bausteine/02-crate-zuschnitt.md`.

mod delivery;
mod heartbeat;
mod log_consumer;
mod plan_consumer;
mod purge;
mod reminders;
mod runner;
mod system_message_consumer;

pub use delivery::{
    ChannelRegistry, DEFAULT_TIME_ZONE, DeliveryConfig, RenderError, Renderer, deliver_due,
    run_delivery,
};
pub use heartbeat::{
    ALARM_FIELD_VALUE, Clock, HeartbeatConfig, Step, SystemClock, refresh_next, run_heartbeat,
};
pub use log_consumer::LogConsumer;
pub use plan_consumer::PlanConsumer;
pub use purge::{PurgeConfig, run_purge};
pub use reminders::{REMINDER_TIME, REMINDER_TIME_ZONE, RemindersConfig, run_reminders};
pub use runner::{WorkerConfig, run};
pub use system_message_consumer::SystemMessageConsumer;
