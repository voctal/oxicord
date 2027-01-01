use std::{
    fmt,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    task::{Context, Poll},
};

use futures_util::Stream;
use rscord_snowflake::GuildId;
use tokio::{
    sync::{mpsc, watch},
    task::JoinSet,
};

use crate::{
    CloseMode, GatewayConfig, GatewayError, GatewayEvent, RawGatewayEvent, Shard, ShardHandle,
    ShardId, event::EventFilter,
};

mod commands;
mod handle;
mod requests;

pub use handle::GatewayHandle;
use handle::Shared;
use requests::Requests;

enum GatewayState {
    Prepared {
        config: Arc<GatewayConfig>,
        commands: Vec<mpsc::Receiver<String>>,
        tx: mpsc::Sender<RawGatewayItem>,
        shutdown_rx: watch::Receiver<Option<CloseMode>>,
    },
    Started,
}

/// What a [`Gateway`] yields: the shard an event comes from, and the event.
pub type GatewayItem = (ShardId, Result<GatewayEvent, GatewayError>);

/// What [`Gateway::next_raw`] yields: the shard and an undecoded gateway event.
pub type RawGatewayItem = (ShardId, Result<RawGatewayEvent, GatewayError>);

/// A group of shards (cluster), each running on its own task, whose events are merged
/// into a single stream.
///
/// A [fatal](GatewayError::is_fatal) error, such as an invalid token, is yielded
/// once and stops the shard that got it. The other errors are informative.
///
/// A slow consumer slows the shards down: when the event buffer is full they stop
/// reading from the websocket, and don't heartbeat either. Handling the events in
/// other tasks is recommended if they take long.
///
/// Dropping the gateway aborts the shards, use [`Gateway::shutdown`] to close
/// their connections properly.
pub struct Gateway {
    rx: mpsc::Receiver<RawGatewayItem>,
    state: GatewayState,
    handle: GatewayHandle,
    event_filter: EventFilter,
    tasks: JoinSet<()>,
}

impl Gateway {
    /// Prepares the gateway and its shard runners without spawning tasks.
    pub fn new(config: GatewayConfig) -> Self {
        let config = Arc::new(config);
        let (tx, rx) = mpsc::channel(config.event_buffer);
        let (shutdown, shutdown_rx) = watch::channel(None);
        let total_shards = config.total_shards;
        let event_filter = config.event_filter;
        let request_timeout = config.request_timeout;
        let mut handles = Vec::with_capacity(config.shards.len());
        let mut commands = Vec::with_capacity(config.shards.len());

        for id in config.shard_ids() {
            let (handle, receiver) = ShardHandle::channel(id, config.command_buffer);
            handles.push(handle);
            commands.push(receiver);
        }

        let handle = GatewayHandle(Arc::new(Shared {
            shards: handles.into(),
            total_shards,
            timeout: request_timeout,
            started: AtomicBool::new(false),
            shutdown,
            requests: Arc::new(Requests::default()),
        }));

        Self {
            rx,
            state: GatewayState::Prepared {
                config,
                commands,
                tx,
                shutdown_rx,
            },
            handle,
            event_filter,
            tasks: JoinSet::new(),
        }
    }

    /// Spawns the prepared shard runners.
    ///
    /// Must be called from within a Tokio runtime. A gateway can only be started once.
    pub fn start(&mut self) -> Result<(), GatewayError> {
        tokio::runtime::Handle::try_current().map_err(|_| GatewayError::NoRuntime)?;

        let prepared = match std::mem::replace(&mut self.state, GatewayState::Started) {
            GatewayState::Prepared {
                config,
                commands,
                tx,
                shutdown_rx,
            } => (config, commands, tx, shutdown_rx),
            GatewayState::Started => return Err(GatewayError::AlreadyStarted),
        };
        let (config, commands, tx, shutdown_rx) = prepared;

        self.handle.0.started.store(true, Ordering::Release);
        for (handle, receiver) in self.handle.0.shards.iter().cloned().zip(commands) {
            let shard = Shard::from_handle(Arc::clone(&config), handle, receiver);
            self.tasks.spawn(run_shard(
                shard,
                tx.clone(),
                shutdown_rx.clone(),
                Arc::clone(&self.handle.0.requests),
            ));
        }

        drop(tx);
        Ok(())
    }

    /// Waits for the next event of any shard, decoding supported dispatch payloads.
    ///
    /// Returns `None` once every shard has stopped. Dispatches without a typed payload
    /// remain available as raw events.
    pub async fn next(&mut self) -> Option<GatewayItem> {
        self.next_raw().await.map(into_typed_item)
    }

    /// Waits for the next undecoded event of any shard, or `None` once every shard stopped.
    ///
    /// Use this when you need to decode dispatch data into a custom type.
    pub async fn next_raw(&mut self) -> Option<RawGatewayItem> {
        loop {
            let item = self.rx.recv().await?;
            if self.event_is_visible(&item) {
                return Some(item);
            }
        }
    }

    /// The shards run by this gateway.
    pub fn shards(&self) -> &[ShardHandle] {
        self.handle.shards()
    }

    /// Returns a cloneable handle for commands and requests.
    pub fn handle(&self) -> GatewayHandle {
        self.handle.clone()
    }

    /// Get a shard by its id.
    pub fn shard(&self, id: ShardId) -> Option<&ShardHandle> {
        self.handle.shard(id)
    }

    /// The shard that receives the events of a guild, if this gateway runs it.
    pub fn shard_for_guild(&self, guild_id: GuildId) -> Option<&ShardHandle> {
        self.handle.shard_for_guild(guild_id)
    }

    fn event_is_visible(&self, item: &RawGatewayItem) -> bool {
        !matches!(
            &item.1,
            Ok(RawGatewayEvent::Dispatch(dispatch))
                if !self.event_filter.contains(dispatch.kind())
        )
    }

    /// The configured events filter.
    ///
    /// Only those events will be given by [`next`](Self::next) and [`next_raw`](Self::next_raw).
    pub fn event_filter(&self) -> EventFilter {
        self.event_filter
    }

    /// Closes every shard and waits for them to be done.
    pub async fn shutdown(mut self, mode: CloseMode) {
        self.handle.stop(mode);
        while self.tasks.join_next().await.is_some() {}
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.handle.stop(CloseMode::default());
    }
}

impl fmt::Debug for Gateway {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gateway")
            .field("total_shards", &self.handle.0.total_shards)
            .field("started", &matches!(self.state, GatewayState::Started))
            .finish_non_exhaustive()
    }
}

impl Stream for Gateway {
    type Item = GatewayItem;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        loop {
            let this = self.as_mut().get_mut();
            match this.rx.poll_recv(cx) {
                Poll::Ready(Some(item)) if this.event_is_visible(&item) => {
                    return Poll::Ready(Some(into_typed_item(item)));
                }
                Poll::Ready(Some(_)) => continue,
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

fn into_typed_item((shard_id, event): RawGatewayItem) -> GatewayItem {
    (
        shard_id,
        event.and_then(|event| event.into_typed().map_err(GatewayError::from)),
    )
}

async fn run_shard(
    mut shard: Shard,
    tx: mpsc::Sender<RawGatewayItem>,
    mut shutdown: watch::Receiver<Option<CloseMode>>,
    requests: Arc<Requests>,
) {
    let id = shard.id();

    loop {
        let item = tokio::select! {
            biased;
            _ = shutdown.changed() => break,
            item = shard.next_event() => item,
        };
        let fatal = matches!(&item, Err(e) if e.is_fatal());

        // A matched response belongs to its request. Forward all other events
        // without copying their payloads.
        let item = match item {
            Ok(RawGatewayEvent::Dispatch(dispatch)) => {
                let Some(dispatch) = requests.dispatch(dispatch) else {
                    continue;
                };

                Ok(RawGatewayEvent::Dispatch(dispatch))
            }
            item => item,
        };

        tokio::select! {
            biased;
            _ = shutdown.changed() => break,
            sent = tx.send((id, item)) => {
                if sent.is_err() {
                    break;
                }
            }
        }

        if fatal {
            return;
        }
    }

    let mode = shutdown.borrow().unwrap_or_default();
    shard.close(mode).await;
}

#[cfg(test)]
mod tests {
    use rscord_api_types::v10::gateway::GatewayIntents;

    use crate::{GatewayBuilder, ShardState};

    #[tokio::test]
    async fn starting_preserves_existing_shard_handles() {
        let mut gateway = GatewayBuilder::new("token", GatewayIntents::empty())
            .shards(1..3, 4)
            .build()
            .unwrap();
        let handles = gateway.shards().to_vec();
        assert_eq!(handles.len(), 2);
        assert!(
            handles
                .iter()
                .all(|handle| handle.state() == ShardState::Disconnected)
        );

        gateway.start().unwrap();
        // The runners share the same state and command channels as the original handles.
        assert!(handles.iter().all(|handle| !handle.sender().is_closed()));
        assert!(matches!(
            gateway.start(),
            Err(crate::GatewayError::AlreadyStarted)
        ));
        gateway.shutdown(crate::CloseMode::default()).await;
        assert!(handles.iter().all(|handle| handle.sender().is_closed()));
    }
}
