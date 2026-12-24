//! Operation layer and shared framework (transaction, authorization, history, outbox).
//!
//! Layout and allowed dependencies: `docs/arc42/05-bausteine/02-crate-zuschnitt.md`.

pub mod accounts;
mod actor;
mod consumer;
mod context;
pub mod costs;
pub mod db;
mod environment;
mod error;
mod frame;
pub mod guest;
pub mod invite_links;
pub mod invite_token;
mod operation;
mod outbox;
pub mod person_name;
pub mod schema;
mod scope;
pub mod session;
pub mod time;

pub use actor::{ActorKind, PersonId, Principal};
pub use consumer::{Consumer, ConsumerError, ConsumerFuture, ConsumerRegistry, OutboxEvent};
pub use context::{Change, Context, Event};
pub use environment::{Environment, UnknownEnvironment};
pub use error::{Error, ErrorCode};
pub use frame::{Frame, Outcome, Run};
#[doc(hidden)]
pub use inventory;
pub use operation::{Mode, Operation, Registration, all as registered_operations};
pub use outbox::{BatchStats, Outbox, OutboxError, SECRET_PAYLOAD_PREFIX};
pub use scope::Scope;
