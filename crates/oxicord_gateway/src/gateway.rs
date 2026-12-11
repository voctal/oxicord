use std::{
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};

use futures_util::Stream;
use oxicord_snowflake::GuildId;
use tokio::{
    sync::{mpsc, watch},
    task::JoinSet,
};

use crate::{CloseMode, GatewayConfig, GatewayError, GatewayEvent, Shard, ShardHandle, ShardId};

/// What a [`Gateway`] yields: the shard an event comes from, and the event.
pub type GatewayItem = (ShardId, Result<GatewayEvent, GatewayError>);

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
#[derive(Debug)]
pub struct Gateway {
    rx: mpsc::Receiver<GatewayItem>,
    handles: Vec<ShardHandle>,
    total_shards: u32,
    shutdown: watch::Sender<Option<CloseMode>>,
    tasks: JoinSet<()>,
}

impl Gateway {
    /// Starts the shards of `config`, which connect in the background.
    ///
    /// Must be called from within a Tokio runtime.
    pub fn start(config: GatewayConfig) -> Result<Self, GatewayError> {
        tokio::runtime::Handle::try_current().map_err(|_| GatewayError::NoRuntime)?;

        let config = Arc::new(config);
        let (tx, rx) = mpsc::channel(config.event_buffer);
        let (shutdown, shutdown_rx) = watch::channel(None);

        let mut tasks = JoinSet::new();
        let mut handles = Vec::with_capacity(config.shards.len());

        for id in config.shard_ids() {
            let shard = Shard::new(id, Arc::clone(&config));
            handles.push(shard.handle());
            tasks.spawn(run_shard(shard, tx.clone(), shutdown_rx.clone()));
        }

        Ok(Self {
            rx,
            handles,
            total_shards: config.total_shards,
            shutdown,
            tasks,
        })
    }

    /// Waits for the next event of any shard, `None` once every shard stopped.
    pub async fn next(&mut self) -> Option<GatewayItem> {
        self.rx.recv().await
    }

    /// The shards run by this gateway.
    pub fn shards(&self) -> &[ShardHandle] {
        &self.handles
    }

    /// Get a shard by its id.
    pub fn shard(&self, id: ShardId) -> Option<&ShardHandle> {
        self.handles.iter().find(|handle| handle.id() == id)
    }

    /// The shard that receives the events of a guild, if this gateway runs it.
    pub fn shard_for_guild(&self, guild_id: GuildId) -> Option<&ShardHandle> {
        self.shard(ShardId::for_guild(guild_id, self.total_shards))
    }

    /// Closes every shard and waits for them to be done.
    pub async fn shutdown(mut self, mode: CloseMode) {
        let _ = self.shutdown.send(Some(mode));
        while self.tasks.join_next().await.is_some() {}
    }
}

impl Stream for Gateway {
    type Item = GatewayItem;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.rx.poll_recv(cx)
    }
}

async fn run_shard(
    mut shard: Shard,
    tx: mpsc::Sender<GatewayItem>,
    mut shutdown: watch::Receiver<Option<CloseMode>>,
) {
    let id = shard.id();

    loop {
        let item = tokio::select! {
            biased;
            _ = shutdown.changed() => break,
            item = shard.next_event() => item,
        };
        let fatal = matches!(&item, Err(e) if e.is_fatal());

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
