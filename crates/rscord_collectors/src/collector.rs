use std::{
    fmt,
    future::{Future, poll_fn},
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};

use futures_util::Stream;
use tokio::time::{Sleep, sleep_until};

use crate::{
    Collect, Collectors, EndReason,
    entry::{Entry, Next},
    registry::Registration,
};

/// A running collector, created by [`CollectorBuilder::start`](crate::CollectorBuilder::start).
///
/// Items are received with [`next`](Self::next), or by using it as a [`Stream`].
/// It is unregistered when dropped.
#[must_use = "a collector stops when it is dropped"]
pub struct Collector<K: Collect> {
    entry: Arc<Entry<K>>,
    registration: Registration,
    sleep: Option<Pin<Box<Sleep>>>,
}

impl<K: Collect> Collector<K> {
    pub(crate) fn new(collectors: &Collectors, entry: Entry<K>) -> Self {
        let entry = Arc::new(entry);
        let registration = collectors.register(entry.clone());

        Self {
            entry,
            registration,
            sleep: None,
        }
    }

    /// Waits for the next item, or returns `None` once the collector ended.
    ///
    /// Items collected before the end are always returned first. No item is lost if the
    /// future is dropped, so it can be used in `tokio::select!`.
    ///
    /// # Panics
    ///
    /// Panics if the collector has a time limit and is polled outside of a Tokio runtime
    /// with its time driver enabled.
    pub async fn next(&mut self) -> Option<K::Item> {
        poll_fn(|cx| self.poll_item(cx)).await
    }

    /// Stops collecting. The items already collected can still be read.
    pub fn stop(&self) {
        self.registration.end(EndReason::Stopped);
    }

    /// Returns a handle to stop the collector from somewhere else.
    pub fn handle(&self) -> CollectorHandle {
        CollectorHandle {
            registration: self.registration.clone(),
        }
    }

    /// The number of items collected, including the ones not read yet.
    pub fn collected(&self) -> usize {
        self.entry.collected()
    }

    /// The number of items lost because the buffer was full.
    pub fn dropped(&self) -> usize {
        self.entry.dropped()
    }

    /// Why the collector ended, or `None` if it is running.
    ///
    /// There may still be items to read.
    pub fn end_reason(&self) -> Option<EndReason> {
        self.registration.end_reason()
    }

    pub(crate) fn poll_item(&mut self, cx: &mut Context<'_>) -> Poll<Option<K::Item>> {
        loop {
            let deadline = match self.entry.next(cx) {
                Next::Item(item) => return Poll::Ready(Some(item)),
                Next::Ended => {
                    self.registration.unregister();
                    return Poll::Ready(None);
                }
                Next::Wait(None) => return Poll::Pending,
                Next::Wait(Some(deadline)) => deadline,
            };

            let sleep = self
                .sleep
                .get_or_insert_with(|| Box::pin(sleep_until(deadline)));
            if sleep.deadline() != deadline {
                sleep.as_mut().reset(deadline);
            }
            // Once elapsed, the entry is checked again and is expired.
            if sleep.as_mut().poll(cx).is_pending() {
                return Poll::Pending;
            }
        }
    }

    pub(crate) async fn collect_all(mut self) -> Collected<K::Item> {
        let mut items = Vec::new();
        while let Some(item) = self.next().await {
            items.push(item);
        }

        Collected {
            items,
            reason: self.end_reason().unwrap_or(EndReason::Stopped),
        }
    }
}

impl<K: Collect> Stream for Collector<K> {
    type Item = K::Item;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.get_mut().poll_item(cx)
    }
}

impl<K: Collect> Drop for Collector<K> {
    fn drop(&mut self) {
        self.stop();
    }
}

impl<K: Collect> fmt::Debug for Collector<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Collector")
            .field("scope", &self.entry.scope)
            .field("collected", &self.collected())
            .field("dropped", &self.dropped())
            .field("end_reason", &self.end_reason())
            .finish_non_exhaustive()
    }
}

/// Stops a [`Collector`] from somewhere else.
#[derive(Clone)]
pub struct CollectorHandle {
    registration: Registration,
}

impl CollectorHandle {
    /// Stops the collector. The items already collected can still be read.
    pub fn stop(&self) {
        self.registration.end(EndReason::Stopped);
    }

    /// Why the collector ended, or `None` if it is running.
    pub fn end_reason(&self) -> Option<EndReason> {
        self.registration.end_reason()
    }
}

impl fmt::Debug for CollectorHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CollectorHandle")
            .field("end_reason", &self.end_reason())
            .finish()
    }
}

/// Everything a collector received, see
/// [`CollectorBuilder::collect_all`](crate::CollectorBuilder::collect_all).
#[derive(Debug, Clone, PartialEq)]
pub struct Collected<T> {
    /// The items, in the order they were received.
    pub items: Vec<T>,
    /// Why the collector ended.
    pub reason: EndReason,
}
