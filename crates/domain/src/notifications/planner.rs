//! Planer: entscheidet je Ereignisart, wer benachrichtigt wird (K-003 Punkt 2). Welche Kanäle
//! dann zum Zug kommen, entscheidet `notification.plan`, nicht der Planer.
//!
//! Wie die Operationen werden Planer über `inventory` eingetragen: Ein Fachbereich meldet
//! seinen Planer mit [`register_planner!`](crate::register_planner) an, und es gibt keine
//! zweite Liste, die beim Hinzufügen vergessen werden kann. Ein Planer ist zustandslos (er
//! liest nur die Datenbank), deshalb ist er eine Funktion ohne `&self`.

use std::future::Future;
use std::pin::Pin;

use chronos_core::{Error, OutboxEvent, PersonId};
use serde_json::Value;
use sqlx::PgConnection;

/// Ein Empfänger, den der Planer für das Ereignis bestimmt hat.
#[derive(Clone, Debug, PartialEq)]
pub struct Planned {
    pub recipient: PersonId,
    /// Parameter für den Text beim Empfänger, ohne Geheimnisse und ohne Übersetzung.
    pub params: Value,
}

/// Welche Kanäle für die Empfänger eines Planers zum Zug kommen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelPolicy {
    /// Push bei mindestens einem Abo, E-Mail an die bestätigte Adresse.
    Targets,
    /// Ausschließlich E-Mail an die noch unbestätigte Adresse, kein Push und kein Rückfall.
    /// Nur für die Bestätigungsmail selbst: Sie muss an die Adresse gehen, die sie erst
    /// bestätigen soll.
    UnconfirmedEmail,
}

/// Bestimmt die Empfänger für eine Ereignisart. Die Person, die das Ereignis ausgelöst hat
/// (`event.actor`), ist nur Empfänger, wenn der Planer sie aufnimmt.
pub trait Planner: 'static {
    /// Name des Ereignisses in der Outbox, zum Beispiel `appointment.created`.
    const EVENT: &'static str;

    const POLICY: ChannelPolicy = ChannelPolicy::Targets;

    /// Läuft in der Transaktion von `notification.plan` und darf nur lesen.
    fn plan(
        db: &mut PgConnection,
        event: &OutboxEvent,
    ) -> impl Future<Output = Result<Vec<Planned>, Error>> + Send;
}

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
type PlanFn =
    for<'a> fn(&'a mut PgConnection, &'a OutboxEvent) -> BoxFuture<'a, Result<Vec<Planned>, Error>>;

/// Typlose Fassung eines [`Planner`]s für das Verzeichnis; nur über [`PlannerRegistration::of`]
/// erzeugbar.
pub struct PlannerRegistration {
    pub event: &'static str,
    pub(crate) policy: ChannelPolicy,
    pub(crate) plan: PlanFn,
}

chronos_core::inventory::collect!(PlannerRegistration);

impl PlannerRegistration {
    pub const fn of<P: Planner>() -> Self {
        Self {
            event: P::EVENT,
            policy: P::POLICY,
            plan: |db, event| Box::pin(P::plan(db, event)),
        }
    }
}

/// Trägt einen [`Planner`] ins Verzeichnis ein.
#[macro_export]
macro_rules! register_planner {
    ($planner:ty) => {
        $crate::notifications::inventory::submit!(
            $crate::notifications::PlannerRegistration::of::<$planner>()
        );
    };
}

/// Die Planer für eine Ereignisart.
pub(crate) fn planners_for(event: &str) -> Vec<&'static PlannerRegistration> {
    chronos_core::inventory::iter::<PlannerRegistration>
        .into_iter()
        .filter(|registration| registration.event == event)
        .collect()
}

/// Namen aller Ereignisse, für die es einen Planer gibt, sortiert und ohne Doppelte. Der Worker
/// registriert genau für diese Ereignisse seinen Verbraucher.
pub fn planned_events() -> Vec<&'static str> {
    let mut events: Vec<_> = chronos_core::inventory::iter::<PlannerRegistration>
        .into_iter()
        .map(|registration| registration.event)
        .collect();
    events.sort_unstable();
    events.dedup();
    events
}

/// Ereignisse, deren Meldungen die Person abschalten darf. Systemmails wie die Bestätigung der
/// E-Mail-Adresse ([`ChannelPolicy::UnconfirmedEmail`]) gehören nicht dazu: Wer sie abschalten
/// könnte, könnte die Adresse nicht mehr bestätigen.
pub fn switchable_events() -> Vec<&'static str> {
    let mut events = planned_events();
    events.retain(|event| !is_system_event(event));
    events
}

/// Ob das Ereignis eine Systemmail ist, die keine Einstellung der Person berücksichtigt.
pub fn is_system_event(event: &str) -> bool {
    chronos_core::inventory::iter::<PlannerRegistration>
        .into_iter()
        .any(|registration| {
            registration.event == event && registration.policy == ChannelPolicy::UnconfirmedEmail
        })
}
