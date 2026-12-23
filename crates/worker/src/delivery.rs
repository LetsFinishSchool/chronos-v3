//! Zustelllauf (K-003 Punkt 3 und 4, QA-004, #323): übernimmt fällige Zustellungen, rendert den
//! Text, sendet über den Kanal und hält das Ergebnis fest.
//!
//! Zustellsemantik: **höchstens einmal je Kanal.** Ob ein Versand ankam, wissen wir nur, wenn
//! der Kanal antwortet. Eine Zeile, die nach der Übernahme in `sending` hängen bleibt (Absturz),
//! wird deshalb nicht wiederholt, sondern als `unknown_outcome` beendet und löst den Rückfall
//! aus: Ein doppelter Push ist schlimmer als ein verspäteter Rückfall.
//!
//! Der Worker ändert Daten nur über Operationen (Kapitel 5): `notification.recover`,
//! `notification.claim` und `notification.settle`.

mod channels;
mod render;

use std::time::Duration;

use chronos_channels::{ChannelError, Charge, Outcome, PushTarget, Target};
use chronos_core::{Frame, PersonId, Run};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::time::{Instant, sleep, timeout_at};
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};
use uuid::Uuid;

pub use channels::ChannelRegistry;
pub use render::{DEFAULT_TIME_ZONE, RenderError, Renderer};

const CLAIM: &str = "notification.claim";
const RECOVER: &str = "notification.recover";
const SETTLE: &str = "notification.settle";
const REMOVE_EXPIRED: &str = "push_subscription.remove_expired";

/// Kanäle, die der Zustelllauf kennt; fehlt einer in der Registry, bleiben seine Zeilen `pending`.
const KNOWN_CHANNELS: [&str; 2] = ["push", "email"];

#[derive(Clone, Debug)]
pub struct DeliveryConfig {
    /// Pause, wenn nichts mehr fällig ist (`CHRONOS_WORKER_POLL_MS`).
    pub poll_interval: Duration,
    /// Versuche je Zustellung, den ersten mitgezählt.
    pub max_attempts: u32,
    /// Wartezeit nach dem n-ten fehlgeschlagenen Versuch; über das Ende hinaus gilt der letzte
    /// Wert.
    pub retry_delays: Vec<Duration>,
    /// Ab wann eine Zeile in `sending` als unklar gilt.
    pub stuck_after: Duration,
    /// Zeilen je Übernahme. Klein, weil ein abgebrochener Lauf alle übernommenen, noch nicht
    /// versendeten Zeilen als `unknown_outcome` enden ließe.
    pub batch_size: u32,
}

impl Default for DeliveryConfig {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_secs(2),
            max_attempts: 5,
            retry_delays: [1, 5, 30, 120]
                .into_iter()
                .map(|minutes| Duration::from_secs(minutes * 60))
                .collect(),
            stuck_after: Duration::from_secs(600),
            batch_size: 1,
        }
    }
}

impl DeliveryConfig {
    fn delay_after(&self, attempts: u32) -> Duration {
        let index = usize::try_from(attempts.saturating_sub(1)).unwrap_or(usize::MAX);
        self.retry_delays
            .get(index)
            .or_else(|| self.retry_delays.last())
            .copied()
            .unwrap_or_default()
    }
}

/// Bis zum Stoppsignal: je Takt hängende Zeilen beenden, fällige übernehmen und versenden. Eine
/// laufende Übernahme wird zu Ende gebracht.
pub async fn run_delivery(
    frame: &Frame,
    channels: &ChannelRegistry,
    renderer: &Renderer,
    config: &DeliveryConfig,
    shutdown: CancellationToken,
) {
    info!(
        channels = ?channels.names(),
        max_attempts = config.max_attempts,
        stuck_after_secs = config.stuck_after.as_secs(),
        "delivery started"
    );
    for name in KNOWN_CHANNELS
        .iter()
        .filter(|name| !channels.contains(name))
    {
        warn!(
            channel = name,
            "channel is not configured, its deliveries stay pending"
        );
    }
    while !shutdown.is_cancelled() {
        if deliver_due(frame, channels, renderer, config).await >= config.batch_size as usize {
            continue;
        }
        tokio::select! {
            () = shutdown.cancelled() => {}
            () = sleep(config.poll_interval) => {}
        }
    }
    info!("delivery stopped");
}

/// Ein Takt von [`run_delivery`]; gibt die Zahl der übernommenen Zeilen zurück.
pub async fn deliver_due(
    frame: &Frame,
    channels: &ChannelRegistry,
    renderer: &Renderer,
    config: &DeliveryConfig,
) -> usize {
    recover_stuck(frame, config).await;
    let names = channels.names();
    if names.is_empty() {
        return 0;
    }
    let claimed = match call(
        frame,
        CLAIM,
        json!({ "channels": names, "limit": config.batch_size }),
        Uuid::new_v4(),
    )
    .await
    {
        Ok(result) => result,
        Err(code) => {
            error!(error_code = code, "claiming deliveries failed");
            return 0;
        }
    };
    let deliveries: Vec<Delivery> = match serde_json::from_value(claimed["deliveries"].clone()) {
        Ok(deliveries) => deliveries,
        Err(_) => {
            error!("claimed deliveries have an unexpected shape");
            return 0;
        }
    };
    let count = deliveries.len();
    for delivery in deliveries {
        deliver(frame, channels, renderer, config, delivery).await;
    }
    count
}

async fn recover_stuck(frame: &Frame, config: &DeliveryConfig) {
    let params = json!({ "stuck_after_secs": config.stuck_after.as_secs() });
    match call(frame, RECOVER, params, Uuid::new_v4()).await {
        Ok(result) if result["failed"].as_u64().unwrap_or(0) > 0 => warn!(
            failed = result["failed"].as_u64().unwrap_or(0),
            fallbacks = result["fallbacks"].as_u64().unwrap_or(0),
            "deliveries stuck in sending ended as unknown_outcome"
        ),
        Ok(_) => {}
        Err(code) => error!(error_code = code, "recovering stuck deliveries failed"),
    }
}

/// Rückgabe von `notification.claim`. Enthält Adressen und Schlüssel; nie loggen.
#[derive(Deserialize)]
struct Delivery {
    id: i64,
    kind: String,
    channel: String,
    attempts: u32,
    correlation_id: Uuid,
    recipient: Uuid,
    params: Value,
    language: Option<String>,
    time_zone: Option<String>,
    targets: Vec<DeliveryTarget>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum DeliveryTarget {
    Push {
        id: Uuid,
        endpoint: String,
        p256dh: String,
        auth: String,
    },
    Email {
        address: String,
    },
}

/// Was aus einer Zustellung wird; wird als Parameter von `notification.settle` gesendet.
enum Verdict {
    Sent,
    Retry { in_secs: u64, error: String },
    Failed(String),
    Skipped(&'static str),
}

async fn deliver(
    frame: &Frame,
    channels: &ChannelRegistry,
    renderer: &Renderer,
    config: &DeliveryConfig,
    delivery: Delivery,
) {
    let (verdict, expired) = attempt(channels, renderer, config, &delivery).await;
    for subscription in expired {
        let removed = call(
            frame,
            REMOVE_EXPIRED,
            json!({ "id": subscription }),
            delivery.correlation_id,
        )
        .await;
        if let Err(code) = removed {
            warn!(error_code = code, "removing an expired subscription failed");
        }
    }
    let (label, params) = match verdict {
        Verdict::Sent => ("sent", json!({ "outcome": "sent" })),
        Verdict::Retry { in_secs, error } => (
            "retry",
            json!({ "outcome": "retry", "in_secs": in_secs, "error": error }),
        ),
        Verdict::Failed(error) => ("failed", json!({ "outcome": "failed", "error": error })),
        Verdict::Skipped(reason) => ("skipped", json!({ "outcome": "skipped", "reason": reason })),
    };
    let mut params = params;
    params["id"] = json!(delivery.id);
    match call(frame, SETTLE, params, delivery.correlation_id).await {
        Ok(_) => info!(
            notification_id = delivery.id,
            channel = delivery.channel,
            attempt = delivery.attempts,
            outcome = label,
            correlation_id = %delivery.correlation_id,
            "delivery settled"
        ),
        // Die Zeile bleibt in `sending` und endet nach der Frist als `unknown_outcome`.
        Err(code) => error!(
            notification_id = delivery.id,
            error_code = code,
            correlation_id = %delivery.correlation_id,
            "recording the delivery result failed"
        ),
    }
}

/// Rendert und versendet; liefert das Urteil und die Abos, die der Anbieter als erloschen meldet.
async fn attempt(
    channels: &ChannelRegistry,
    renderer: &Renderer,
    config: &DeliveryConfig,
    delivery: &Delivery,
) -> (Verdict, Vec<Uuid>) {
    if delivery.targets.is_empty() {
        return (Verdict::Skipped("no_target"), Vec::new());
    }
    let message = match renderer.render(
        &delivery.kind,
        &delivery.params,
        delivery.language.as_deref(),
        delivery.time_zone.as_deref(),
    ) {
        Ok(message) => message,
        Err(error) => return (Verdict::Failed(error.reason().to_owned()), Vec::new()),
    };
    // Dauert alles zusammen länger als die Hälfte der Frist, könnte `recover` die Zeile schon
    // beendet haben; der Ausgang ist dann unklar und wird nicht wiederholt.
    let charge = Charge {
        person: PersonId::new(delivery.recipient),
        team: None,
        trigger_name: delivery.kind.clone(),
        correlation_id: delivery.correlation_id,
    };
    let deadline = Instant::now() + config.stuck_after / 2;
    let mut delivered = false;
    let mut gone = Vec::new();
    let mut retryable: Option<String> = None;
    let mut permanent: Option<String> = None;
    for target in &delivery.targets {
        let (subscription, target) = match target {
            DeliveryTarget::Push {
                id,
                endpoint,
                p256dh,
                auth,
            } => (
                Some(*id),
                Target::Push(PushTarget {
                    endpoint: endpoint.clone(),
                    p256dh: p256dh.clone(),
                    auth: auth.clone(),
                }),
            ),
            DeliveryTarget::Email { address } => (None, Target::Address(address.clone())),
        };
        let sending = channels.send(&delivery.channel, &message, &target, &charge);
        let answer = timeout_at(deadline, sending)
            .await
            .unwrap_or_else(|_| Err(ChannelError::permanent("send_timeout")));
        match answer {
            Ok(Outcome::Delivered) => delivered = true,
            Ok(Outcome::TargetGone) => gone.extend(subscription),
            Err(error) if error.retryable => retryable = Some(error.reason),
            Err(error) => permanent = Some(error.reason),
        }
    }
    let verdict = if delivered {
        Verdict::Sent
    } else if let Some(reason) = retryable {
        if delivery.attempts < config.max_attempts {
            Verdict::Retry {
                in_secs: config.delay_after(delivery.attempts).as_secs(),
                error: reason,
            }
        } else {
            Verdict::Failed(format!("max_attempts: {reason}"))
        }
    } else if let Some(reason) = permanent {
        Verdict::Failed(reason)
    } else {
        Verdict::Failed("target_gone".to_owned())
    };
    (verdict, gone)
}

/// Ruft eine Operation als Regel; bei einem Fehler nur der Code, nie Parameter oder Ergebnis.
async fn call(
    frame: &Frame,
    operation: &str,
    params: Value,
    correlation_id: Uuid,
) -> Result<Value, &'static str> {
    frame
        .execute(
            &frame.rule_principal(),
            operation,
            params,
            correlation_id,
            Run::Apply,
        )
        .await
        .map(|outcome| outcome.result)
        .map_err(|failure| failure.code.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_one_five_thirty_and_one_hundred_twenty_minutes_then_keeps_the_last() {
        let config = DeliveryConfig::default();
        let minutes = |attempts| config.delay_after(attempts).as_secs() / 60;

        assert_eq!([1, 2, 3, 4].map(minutes), [1, 5, 30, 120]);
        assert_eq!(minutes(9), 120);
    }
}
