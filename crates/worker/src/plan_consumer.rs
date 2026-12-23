//! Consumer that plans deliveries for an event (#321, K-003).
//!
//! The worker changes data only through operations (chapter 5), so the consumer just calls
//! `notification.plan` as the rule actor with the correlation id of the event. The operation
//! is idempotent, which makes a repeated call after a crash harmless.

use chronos_core::{Consumer, ConsumerFuture, Frame, OutboxEvent, Run};

const OPERATION: &str = "notification.plan";

pub struct PlanConsumer {
    frame: Frame,
}

impl PlanConsumer {
    pub const fn new(frame: Frame) -> Self {
        Self { frame }
    }
}

impl Consumer for PlanConsumer {
    fn handle<'a>(&'a self, event: &'a OutboxEvent) -> ConsumerFuture<'a> {
        Box::pin(async move {
            self.frame
                .execute(
                    &self.frame.rule_principal(),
                    OPERATION,
                    serde_json::json!({ "event_id": event.id }),
                    event.correlation_id,
                    Run::Apply,
                )
                .await?;
            Ok(())
        })
    }
}
