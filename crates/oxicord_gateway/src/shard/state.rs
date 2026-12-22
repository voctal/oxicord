use std::{
    sync::{
        Arc,
        atomic::{AtomicU8, AtomicU64, Ordering},
    },
    time::Duration,
};

use tokio::sync::mpsc;

use crate::{ShardId, ShardSender};

/// Where a shard is in its lifecycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[repr(u8)]
pub enum ShardState {
    /// There is no connection.
    Disconnected = 0,
    /// Opening the websocket.
    Connecting = 1,
    /// The websocket is open, waiting for `Hello`.
    AwaitingHello = 2,
    /// Waiting for the turn to identify, or for `READY`.
    Identifying = 3,
    /// Waiting for `RESUMED`.
    Resuming = 4,
    /// The session is active.
    Ready = 5,
    /// Discord closed the connection with a code that makes reconnecting pointless.
    Fatal = 6,
    /// The shard was closed.
    Closed = 7,
}

impl ShardState {
    fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::Disconnected,
            1 => Self::Connecting,
            2 => Self::AwaitingHello,
            3 => Self::Identifying,
            4 => Self::Resuming,
            5 => Self::Ready,
            6 => Self::Fatal,
            _ => Self::Closed,
        }
    }
}

const NO_LATENCY: u64 = u64::MAX;

/// What a shard shares with its handles.
#[derive(Debug)]
pub(crate) struct ShardInfo {
    state: AtomicU8,
    latency_micros: AtomicU64,
}

impl ShardInfo {
    pub(crate) fn new() -> Self {
        Self {
            state: AtomicU8::new(ShardState::Disconnected as u8),
            latency_micros: AtomicU64::new(NO_LATENCY),
        }
    }

    pub(crate) fn set_state(&self, state: ShardState) {
        self.state.store(state as u8, Ordering::Relaxed);
    }

    pub(crate) fn set_latency(&self, latency: Option<Duration>) {
        let micros = latency.map_or(NO_LATENCY, |l| {
            u64::try_from(l.as_micros()).unwrap_or(NO_LATENCY - 1)
        });
        self.latency_micros.store(micros, Ordering::Relaxed);
    }
}

/// A cheap, clonable handle to a running shard.
#[derive(Clone, Debug)]
pub struct ShardHandle {
    pub(super) id: ShardId,
    pub(super) info: Arc<ShardInfo>,
    pub(super) sender: ShardSender,
}

impl ShardHandle {
    pub(crate) fn channel(id: ShardId, capacity: usize) -> (Self, mpsc::Receiver<String>) {
        let (tx, rx) = mpsc::channel(capacity);
        (
            Self::new(id, Arc::new(ShardInfo::new()), ShardSender::new(tx)),
            rx,
        )
    }

    pub(crate) fn new(id: ShardId, info: Arc<ShardInfo>, sender: ShardSender) -> Self {
        Self { id, info, sender }
    }

    pub fn id(&self) -> ShardId {
        self.id
    }

    pub fn state(&self) -> ShardState {
        ShardState::from_u8(self.info.state.load(Ordering::Relaxed))
    }

    /// The round trip time of the last heartbeat, with microseconds precision.
    pub fn latency(&self) -> Option<Duration> {
        match self.info.latency_micros.load(Ordering::Relaxed) {
            NO_LATENCY => None,
            micros => Some(Duration::from_micros(micros)),
        }
    }

    /// Sends commands, such as presence updates, to the shard.
    pub fn sender(&self) -> &ShardSender {
        &self.sender
    }
}

/// How a shard closes its connection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CloseMode {
    /// The session stays valid for a few minutes, so a new shard can resume it
    /// (the bot keeps appearing online meanwhile).
    #[default]
    Resumable,
    /// The session is invalidated and the bot appears offline immediately.
    Invalidate,
}
