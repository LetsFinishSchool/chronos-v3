//! Reminder loop: once a day at 08:00 Europe/Berlin the worker calls `response.remind_due` as
//! the rule actor (F-005, #507). All reminders of one day arise in one run, which is what
//! bundles them into one message per person (QA-010).
//!
//! The worker changes data only through operations (chapter 5). Whether a reminder was already
//! sent is decided by the table behind the operation, so a repeated or concurrent run (a second
//! worker, a restart) enters nothing twice.

use std::time::{Duration, SystemTime};

use chronos_core::time::{self, Timestamp, civil};
use chronos_core::{Frame, Run};
use tokio::time::sleep;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};
use uuid::Uuid;

use crate::heartbeat::Clock;

const OPERATION: &str = "response.remind_due";

/// Time zone of the daily run. Per-person zones are not supported yet.
pub const REMINDER_TIME_ZONE: &str = "Europe/Berlin";

/// Local time of the daily run in [`REMINDER_TIME_ZONE`].
pub const REMINDER_TIME: civil::Time = civil::time(8, 0, 0, 0);

#[derive(Clone, Debug)]
pub struct RemindersConfig {
    /// How often the loop checks whether today's run is due.
    pub poll_interval: Duration,
}

impl Default for RemindersConfig {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_secs(60),
        }
    }
}

/// The local day of `now` in the zone of the run and the instant of its 08:00, if its run is due
/// and has not happened yet:
/// `now` is at or after 08:00 and `last_run` is not that day. A worker that was off at 08:00
/// therefore catches up the run when it starts, but only once per day.
fn due_day(now: Timestamp, last_run: Option<civil::Date>) -> Option<(civil::Date, Timestamp)> {
    let zone = time::zone(REMINDER_TIME_ZONE).ok()?;
    let today = now.to_zoned_datetime(zone.clone()).date();
    let scheduled = time::resolve_local(today.to_datetime(REMINDER_TIME), &zone).ok()?;
    (now >= scheduled && last_run != Some(today)).then_some((today, scheduled))
}

/// Runs the daily reminders until `shutdown` is triggered. A failed run is logged and repeated
/// at the next check. Several workers may run this at the same time: the operation enters each
/// reminder once.
pub async fn run_reminders<C: Clock>(
    frame: &Frame,
    clock: &C,
    config: &RemindersConfig,
    shutdown: CancellationToken,
) {
    info!(
        time_zone = REMINDER_TIME_ZONE,
        at = %REMINDER_TIME,
        "reminders started"
    );
    let mut last_run = None;
    while !shutdown.is_cancelled() {
        let now = system_time_to_timestamp(clock.now());
        // The run is computed for 08:00, not for the moment it happens: a catch-up or a second
        // worker later that day must find the same appointments, or a person would get two
        // messages on one day.
        if let Some((day, scheduled)) = now.and_then(|now| due_day(now, last_run))
            && remind_once(frame, scheduled).await
        {
            last_run = Some(day);
        }
        tokio::select! {
            () = shutdown.cancelled() => {}
            () = sleep(config.poll_interval) => {}
        }
    }
    info!("reminders stopped");
}

fn system_time_to_timestamp(time: SystemTime) -> Option<Timestamp> {
    Timestamp::try_from(time).ok()
}

/// Returns whether the run went through.
async fn remind_once(frame: &Frame, scheduled: Timestamp) -> bool {
    let correlation_id = Uuid::new_v4();
    let outcome = frame
        .execute(
            &frame.rule_principal(),
            OPERATION,
            serde_json::json!({ "now": scheduled.to_string() }),
            correlation_id,
            Run::Apply,
        )
        .await;
    match outcome {
        Ok(outcome) => {
            let reminded = outcome.result["reminded_appointments"]
                .as_u64()
                .unwrap_or(0);
            info!(reminded, %correlation_id, "reminders run finished");
            true
        }
        Err(failure) => {
            error!(
                error_code = failure.code.as_str(),
                %correlation_id,
                "reminders run failed, repeating at the next check"
            );
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> Timestamp {
        text.parse().unwrap()
    }

    fn due(now: Timestamp, last_run: Option<civil::Date>) -> Option<civil::Date> {
        due_day(now, last_run).map(|(day, _)| day)
    }

    #[test]
    fn the_run_is_computed_for_eight_not_for_the_moment_it_happens() {
        let (_, scheduled) = due_day(at("2027-01-15T15:00:00Z"), None).unwrap();
        assert_eq!(scheduled, at("2027-01-15T07:00:00Z"));
    }

    fn day(year: i16, month: i8, day: i8) -> civil::Date {
        civil::date(year, month, day)
    }

    #[test]
    fn is_not_due_before_eight_in_winter_and_due_from_then() {
        // 08:00 CET is 07:00 UTC.
        assert_eq!(due(at("2027-01-15T06:59:59Z"), None), None);
        assert_eq!(
            due(at("2027-01-15T07:00:00Z"), None),
            Some(day(2027, 1, 15))
        );
    }

    #[test]
    fn follows_daylight_saving_time() {
        // 08:00 CEST is 06:00 UTC, and the clocks change on 2027-03-28.
        assert_eq!(due(at("2027-03-27T06:30:00Z"), None), None);
        assert_eq!(
            due(at("2027-03-27T07:00:00Z"), None),
            Some(day(2027, 3, 27))
        );
        assert_eq!(due(at("2027-03-28T05:59:59Z"), None), None);
        assert_eq!(
            due(at("2027-03-28T06:00:00Z"), None),
            Some(day(2027, 3, 28))
        );
        assert_eq!(due(at("2027-10-31T06:59:59Z"), None), None);
        assert_eq!(
            due(at("2027-10-31T07:00:00Z"), None),
            Some(day(2027, 10, 31))
        );
    }

    #[test]
    fn a_run_that_happened_today_is_not_due_again_but_tomorrow_is() {
        let today = Some(day(2027, 1, 15));
        assert_eq!(due(at("2027-01-15T12:00:00Z"), today), None);
        assert_eq!(
            due(at("2027-01-16T07:00:00Z"), today),
            Some(day(2027, 1, 16))
        );
    }

    #[test]
    fn a_start_late_in_the_day_catches_up_the_missed_run() {
        // 23:30 Berlin time on the day, local date still the 15th.
        assert_eq!(
            due(at("2027-01-15T22:30:00Z"), None),
            Some(day(2027, 1, 15))
        );
    }
}
