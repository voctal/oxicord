use std::{
    collections::VecDeque,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Mutex, MutexGuard, PoisonError},
    task::{Context, Waker},
    time::Duration,
};

use rscord_api_types::v10::gateway::GatewayDispatchEvent;
use tokio::time::Instant;

use crate::{Collect, EndReason, Event, scope::Scope};

pub(crate) type Filter<T> = Box<dyn Fn(&T) -> bool + Send + Sync>;

/// Nothing panics while our locks are held, but don't make it worse if it happens.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A collector, as seen by the registry.
pub(crate) trait Slot: Send + Sync {
    fn events(&self) -> &'static [GatewayDispatchEvent];
    fn scope(&self) -> &Scope;
    fn exclusive(&self) -> bool;
    /// Gives an event in scope to the collector. Returns whether it was collected.
    ///
    /// Runs user code, so no lock can be held by the caller.
    fn offer(&self, event: Event<'_>) -> bool;
    /// Ends the collector, unless it already did.
    fn end(&self, reason: EndReason);
    fn end_reason(&self) -> Option<EndReason>;
}

pub(crate) struct Entry<K: Collect> {
    pub scope: Scope,
    pub filters: Vec<Filter<K::Item>>,
    pub exclusive: bool,
    buffer: usize,
    idle: Option<Duration>,
    deadline: Option<Instant>,
    state: Mutex<State<K::Item>>,
}

struct State<T> {
    queue: VecDeque<T>,
    waker: Option<Waker>,
    /// How many items can still be collected.
    remaining: Option<usize>,
    idle_deadline: Option<Instant>,
    collected: usize,
    dropped: usize,
    end: Option<EndReason>,
}

pub(crate) struct Limits {
    pub timeout: Option<Duration>,
    pub idle: Option<Duration>,
    pub max: Option<usize>,
    pub buffer: usize,
}

/// What a collector waits for when its queue is empty.
pub(crate) enum Next<T> {
    Item(T),
    Ended,
    /// Until there is an item, or this instant.
    Wait(Option<Instant>),
}

impl<K: Collect> Entry<K> {
    pub fn new(
        scope: Scope,
        filters: Vec<Filter<K::Item>>,
        exclusive: bool,
        limits: Limits,
    ) -> Self {
        let now = Instant::now();

        Self {
            scope,
            filters,
            exclusive,
            buffer: limits.buffer.max(1),
            idle: limits.idle,
            // A duration too long to be represented is the same as none.
            deadline: limits.timeout.and_then(|timeout| now.checked_add(timeout)),
            state: Mutex::new(State {
                queue: VecDeque::new(),
                waker: None,
                remaining: limits.max,
                idle_deadline: limits.idle.and_then(|idle| now.checked_add(idle)),
                collected: 0,
                dropped: 0,
                end: (limits.max == Some(0)).then_some(EndReason::Limit),
            }),
        }
    }

    pub fn collected(&self) -> usize {
        lock(&self.state).collected
    }

    pub fn dropped(&self) -> usize {
        lock(&self.state).dropped
    }

    pub fn next(&self, cx: &Context<'_>) -> Next<K::Item> {
        let mut state = lock(&self.state);

        // Items collected before the end are still yielded.
        if let Some(item) = state.queue.pop_front() {
            return Next::Item(item);
        }
        self.expire(&mut state);
        if state.end.is_some() {
            return Next::Ended;
        }

        match &mut state.waker {
            Some(waker) => waker.clone_from(cx.waker()),
            None => state.waker = Some(cx.waker().clone()),
        }
        Next::Wait(match (self.deadline, state.idle_deadline) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        })
    }

    /// Ends the collector if its time elapsed, even if nothing polled it since.
    fn expire(&self, state: &mut State<K::Item>) {
        if state.end.is_some() {
            return;
        }
        let now = Instant::now();
        let total = self.deadline.filter(|deadline| *deadline <= now);
        let idle = state.idle_deadline.filter(|deadline| *deadline <= now);

        state.end = match (total, idle) {
            (Some(total), Some(idle)) if idle < total => Some(EndReason::Idle),
            (Some(_), _) => Some(EndReason::Timeout),
            (None, Some(_)) => Some(EndReason::Idle),
            (None, None) => None,
        };
    }

    /// Whether the collector is still running.
    fn is_open(&self) -> bool {
        let mut state = lock(&self.state);
        self.expire(&mut state);
        state.end.is_none()
    }

    fn accept(&self, event: Event<'_>) -> Option<K::Item> {
        let item = K::extract(event)?;
        self.filters
            .iter()
            .all(|filter| filter(&item))
            .then(|| item.into_owned())
    }

    fn push(&self, item: K::Item) -> bool {
        let waker = {
            let mut state = lock(&self.state);

            // It may have ended while the filters were running.
            self.expire(&mut state);
            if state.end.is_some() {
                return false;
            }
            if state.queue.len() >= self.buffer {
                state.dropped += 1;
                tracing::debug!("the buffer of a collector is full, dropping an item");
                return false;
            }

            state.queue.push_back(item);
            state.collected += 1;
            state.idle_deadline = self.idle.and_then(|idle| Instant::now().checked_add(idle));
            if let Some(remaining) = &mut state.remaining {
                *remaining -= 1;
                if *remaining == 0 {
                    state.end = Some(EndReason::Limit);
                }
            }
            state.waker.take()
        };

        if let Some(waker) = waker {
            waker.wake();
        }
        true
    }
}

impl<K: Collect> Slot for Entry<K> {
    fn events(&self) -> &'static [GatewayDispatchEvent] {
        K::EVENTS
    }

    fn scope(&self) -> &Scope {
        &self.scope
    }

    fn exclusive(&self) -> bool {
        self.exclusive
    }

    fn offer(&self, event: Event<'_>) -> bool {
        if !self.is_open() {
            return false;
        }

        // The collector is ended after a panic, so its filters are never seen in a broken state.
        match catch_unwind(AssertUnwindSafe(|| self.accept(event))) {
            Ok(Some(item)) => self.push(item),
            Ok(None) => false,
            Err(_) => {
                tracing::error!("a collector filter panicked, ending the collector");
                self.end(EndReason::FilterPanicked);
                false
            }
        }
    }

    fn end(&self, reason: EndReason) {
        let waker = {
            let mut state = lock(&self.state);
            self.expire(&mut state);
            state.end.get_or_insert(reason);
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    fn end_reason(&self) -> Option<EndReason> {
        let mut state = lock(&self.state);
        self.expire(&mut state);
        state.end
    }
}
