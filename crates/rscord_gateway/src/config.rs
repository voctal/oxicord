use std::{fmt, ops::Range, sync::Arc, time::Duration};

use rscord_api_types::v10::gateway::{
    GatewayCapabilities, GatewayIdentifyConnectionProperties, GatewayIntents, GatewayUpdatePresence,
};

use crate::{Compression, EventFilter, IdentifyQueue, SessionStore, ShardId};

/// The configuration shared by the shards of a gateway, created with [`GatewayBuilder`](crate::GatewayBuilder).
pub struct GatewayConfig {
    pub(crate) token: Box<str>,
    pub(crate) intents: GatewayIntents,
    pub(crate) url: Box<str>,
    pub(crate) shards: Range<u32>,
    pub(crate) total_shards: u32,
    pub(crate) max_concurrency: u32,
    pub(crate) presence: Option<GatewayUpdatePresence>,
    pub(crate) large_threshold: Option<u8>,
    pub(crate) compression: Compression,
    pub(crate) queue: Arc<dyn IdentifyQueue>,
    pub(crate) session_store: Arc<dyn SessionStore>,
    pub(crate) event_filter: EventFilter,
    pub(crate) capabilities: GatewayCapabilities,
    pub(crate) properties: GatewayIdentifyConnectionProperties,
    pub(crate) event_buffer: usize,
    pub(crate) command_buffer: usize,
    pub(crate) connect_timeout: Duration,
    pub(crate) request_timeout: Duration,
}

impl GatewayConfig {
    /// The total number of shards of the bot.
    pub fn total_shards(&self) -> u32 {
        self.total_shards
    }

    /// The shards run by this configuration, which can be a part of the total.
    pub fn shard_ids(&self) -> impl Iterator<Item = ShardId> + '_ {
        let total = self.total_shards;
        self.shards
            .clone()
            .map(move |number| ShardId::new(number, total))
    }
}

impl fmt::Debug for GatewayConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GatewayConfig")
            .field("token", &"<redacted>")
            .field("intents", &self.intents)
            .field("url", &self.url)
            .field("shards", &self.shards)
            .field("total_shards", &self.total_shards)
            .field("max_concurrency", &self.max_concurrency)
            .field("compression", &self.compression)
            .finish_non_exhaustive()
    }
}
