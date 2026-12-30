use std::{
    future::{Future, IntoFuture},
    pin::Pin,
    task::{Context, Poll, ready},
    time::Duration,
};

use rscord_api_types::v10::components::ComponentType;
use rscord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::{
    Collect, Collector, Collectors, Components, EndReason, HasCustomId, HasMessage,
    builder::{Options, shared_options},
    scope::CustomId,
};

/// Waits for a single item.
///
/// Awaiting it registers the collector and waits. If the item can arrive before that, for
/// example because you send a message first, register it earlier with [`arm`](Self::arm).
#[derive(Debug)]
#[must_use = "nothing is collected until it is awaited or armed"]
pub struct AwaitOne<K: Collect> {
    options: Options<K>,
}

shared_options!(AwaitOne);

impl<K: Collect> AwaitOne<K> {
    pub(crate) fn new(collectors: Collectors) -> Self {
        Self {
            options: Options::new(collectors),
        }
    }

    /// Registers the collector now, to await the item later.
    pub fn arm(self) -> Armed<K> {
        Armed {
            collector: self.options.start(None, Some(1), 1),
        }
    }
}

impl<K: Collect> IntoFuture for AwaitOne<K> {
    type Output = Result<K::Item, EndReason>;
    type IntoFuture = Armed<K>;

    fn into_future(self) -> Self::IntoFuture {
        self.arm()
    }
}

/// A registered [`AwaitOne`]. It is unregistered when dropped.
#[derive(Debug)]
#[must_use = "it stops when it is dropped"]
pub struct Armed<K: Collect> {
    collector: Collector<K>,
}

impl<K: Collect> Future for Armed<K> {
    type Output = Result<K::Item, EndReason>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let item = ready!(self.collector.poll_item(cx));
        Poll::Ready(item.ok_or_else(|| self.collector.end_reason().unwrap_or(EndReason::Stopped)))
    }
}
