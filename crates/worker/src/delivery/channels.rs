//! Kanäle nach Name. `Channel` ist nicht objektsicher (`impl Future` im Rückgabetyp), die
//! Registry braucht aber Kanäle verschiedener Typen unter einem Namen.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use chronos_channels::{Channel, ChannelError, Message, Outcome, Target};

type SendFuture<'a> = Pin<Box<dyn Future<Output = Result<Outcome, ChannelError>> + Send + 'a>>;

trait ErasedChannel: Send + Sync {
    fn send<'a>(&'a self, message: &'a Message, target: &'a Target) -> SendFuture<'a>;
}

impl<C: Channel> ErasedChannel for C {
    fn send<'a>(&'a self, message: &'a Message, target: &'a Target) -> SendFuture<'a> {
        Box::pin(Channel::send(self, message, target))
    }
}

#[derive(Clone, Default)]
pub struct ChannelRegistry {
    channels: BTreeMap<&'static str, Arc<dyn ErasedChannel>>,
}

impl ChannelRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Meldet `channel` unter seinem Namen an; ein Kanal gleichen Namens wird ersetzt.
    pub fn register<C: Channel + 'static>(&mut self, channel: C) {
        self.channels.insert(channel.name(), Arc::new(channel));
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.channels.keys().copied().collect()
    }

    pub fn contains(&self, name: &str) -> bool {
        self.channels.contains_key(name)
    }

    pub(super) async fn send(
        &self,
        name: &str,
        message: &Message,
        target: &Target,
    ) -> Result<Outcome, ChannelError> {
        match self.channels.get(name) {
            Some(channel) => channel.send(message, target).await,
            None => Err(ChannelError::permanent("channel_not_configured")),
        }
    }
}
