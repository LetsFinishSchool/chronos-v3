//! Consumer that records a system message in the appointment for an event (#426).
//!
//! Like `PlanConsumer`, it changes data only through an operation: `message.record_system` as
//! the rule actor with the correlation id of the event. The operation writes at most one
//! message per event, so a repeated call after a crash is harmless. The consumer plans no
//! notification itself.

use chronos_core::{Consumer, ConsumerFuture, Frame, OutboxEvent, Run};

const OPERATION: &str = "message.record_system";

pub struct SystemMessageConsumer {
    frame: Frame,
}

impl SystemMessageConsumer {
    pub const fn new(frame: Frame) -> Self {
        Self { frame }
    }
}

impl Consumer for SystemMessageConsumer {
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
