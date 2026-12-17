//! Purge loop: removes teams and appointments that were deleted more than 30 days ago (K-008, #193).
//!
//! The worker changes data only through operations (chapter 5), so this loop just calls
//! `team.purge_expired` as the rule actor. The database decides what is expired.

use std::time::Duration;

use chronos_core::{Frame, Run};
use tokio::time::sleep;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};
use uuid::Uuid;

const OPERATION: &str = "team.purge_expired";

#[derive(Clone, Debug)]
pub struct PurgeConfig {
    pub interval: Duration,
}

impl Default for PurgeConfig {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(3600),
        }
    }
}

/// Runs the purge once per `config.interval` until `shutdown` is triggered. A failed run is
/// logged and repeated at the next tick. Several workers may run this at the same time: the
/// operation locks the expired teams.
pub async fn run_purge(frame: &Frame, config: &PurgeConfig, shutdown: CancellationToken) {
    info!(interval_secs = config.interval.as_secs(), "purge started");
    while !shutdown.is_cancelled() {
        purge_once(frame).await;
        tokio::select! {
            () = shutdown.cancelled() => {}
            () = sleep(config.interval) => {}
        }
    }
    info!("purge stopped");
}

async fn purge_once(frame: &Frame) {
    let correlation_id = Uuid::new_v4();
    let outcome = frame
        .execute(
            &frame.rule_principal(),
            OPERATION,
            serde_json::json!({}),
            correlation_id,
            Run::Apply,
        )
        .await;
    match outcome {
        Ok(outcome) => {
            let purged = |field: &str| outcome.result[field].as_u64().unwrap_or(0);
            let (purged_teams, purged_appointments) =
                (purged("purged_teams"), purged("purged_appointments"));
            if purged_teams > 0 || purged_appointments > 0 {
                info!(
                    purged_teams,
                    purged_appointments,
                    %correlation_id,
                    "expired objects removed"
                );
            }
        }
        Err(failure) => {
            error!(
                error_code = failure.code.as_str(),
                %correlation_id,
                "purge failed, repeating at the next interval"
            );
        }
    }
}
