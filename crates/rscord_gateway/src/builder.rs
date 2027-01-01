use std::{env::consts::OS, ops::Range, sync::Arc, time::Duration};

use rscord_api_types::v10::gateway::{
    ApiGatewayBotInfo, GatewayCapabilities, GatewayIdentifyConnectionProperties, GatewayIntents,
    GatewayUpdatePresence,
};

use crate::{
    Compression, EventFilter, GATEWAY_URL, Gateway, GatewayConfig, GatewayError, IdentifyQueue,
    InMemoryIdentifyQueue, InMemorySessionStore, LIBRARY_NAME, SessionStore,
    queue::SessionStartLimit,
};

/// A builder for [`Gateway`].
///
/// Apply optional bot information, then use [`GatewayBuilder::build`] to prepare a
/// [`Gateway`]. Call [`Gateway::start`] to spawn its shard runners.
///
/// ```no_run
/// # use rscord_api_types::v10::gateway::{GatewayDispatchEvent, GatewayIntents, GatewayActivity, GatewayUpdatePresence};
/// # use rscord_api_types::v10::gateway::ApiGatewayBotInfo;
/// # use rscord_api_types::v10::user::PresenceStatus;
/// # use rscord_gateway::{GatewayBuilder, EventFilter};
/// # let bot_info: ApiGatewayBotInfo = unimplemented!();
///
/// let intents =
///     GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES | GatewayIntents::DIRECT_MESSAGES;
///
/// let mut gateway = GatewayBuilder::new("token", intents)
///     .bot_info(&bot_info)
///     .presence(
///         GatewayUpdatePresence::new(PresenceStatus::Online)
///             .with_activity(GatewayActivity::playing("with rscord")),
///     )
///     .event_filter(EventFilter::of(&[
///         GatewayDispatchEvent::Ready,
///         GatewayDispatchEvent::Resumed,
///         GatewayDispatchEvent::GuildCreate,
///         GatewayDispatchEvent::MessageCreate,
///         GatewayDispatchEvent::InteractionCreate,
///     ]))
///     .build()
///     .expect("invalid gateway configuration");
/// gateway.start().expect("failed to start gateway");
/// ```
///
/// - See <https://docs.discord.com/developers/events/gateway>
/// - See <https://docs.discord.com/developers/events/gateway-events#identify-identify-structure>
pub struct GatewayBuilder {
    url: String,
    shards: Range<u32>,
    total_shards: u32,
    max_concurrency: u32,
    session_start_limit: Option<SessionStartLimit>,
    queue: Option<Arc<dyn IdentifyQueue>>,
    session_store: Option<Arc<dyn SessionStore>>,
    event_filter: EventFilter,
    event_buffer: usize,
    command_buffer: usize,
    connect_timeout: Duration,
    request_timeout: Duration,
    // Identify Payload
    token: String,
    properties: GatewayIdentifyConnectionProperties,
    compression: Compression,
    large_threshold: Option<u8>,
    presence: Option<GatewayUpdatePresence>,
    intents: GatewayIntents,
    capabilities: GatewayCapabilities,
}

impl GatewayBuilder {
    pub fn new(token: impl Into<String>, intents: GatewayIntents) -> Self {
        Self {
            url: GATEWAY_URL.to_owned(),
            shards: 0..1,
            total_shards: 1,
            max_concurrency: 1,
            session_start_limit: None,
            queue: None,
            session_store: None,
            event_filter: EventFilter::ALL,
            event_buffer: 1024,
            command_buffer: 32,
            connect_timeout: Duration::from_secs(15),
            request_timeout: Duration::from_secs(15),
            token: token.into(),
            properties: GatewayIdentifyConnectionProperties {
                os: OS.to_owned(),
                browser: LIBRARY_NAME.to_owned(),
                device: LIBRARY_NAME.to_owned(),
            },
            compression: Compression::default(),
            large_threshold: None,
            presence: None,
            intents,
            capabilities: GatewayCapabilities::empty(),
        }
    }

    /// Runs the shards `shards` out of `total`.
    ///
    /// This is how a bot is split between processes: each one runs a part of the shards.
    /// Without it, a single shard is run.
    pub fn shards(mut self, shards: Range<u32>, total: u32) -> Self {
        self.shards = shards;
        self.total_shards = total;
        self
    }

    /// Uses the gateway URL, recommended number of shards, concurrency and session start limit
    /// of `GET /gateway/bot`.
    ///
    /// The session start limit is how many times the bot can still identify today. Once it is
    /// reached, the shards wait for its reset, because Discord resets the token of a bot that
    /// goes over it. A custom [`identify_queue`](Self::identify_queue) has to do it itself.
    pub fn bot_info(mut self, info: &ApiGatewayBotInfo) -> Self {
        self.url = info.url.clone();
        self.max_concurrency = info.session_start_limit.max_concurrency;
        self.session_start_limit = Some(SessionStartLimit::new(&info.session_start_limit));
        self.shards = 0..info.shards;
        self.total_shards = info.shards;
        self
    }

    /// The gateway URL to connect to, see [`GATEWAY_URL`].
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    /// Bitfield representing capabilities of your gateway client.
    ///
    /// See <https://docs.discord.com/developers/events/gateway-events#identify-identify-structure>
    pub fn capabilities(mut self, capabilities: GatewayCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }

    /// The number of identifies allowed every 5 seconds, `max_concurrency` of `GET /gateway/bot`.
    pub fn max_concurrency(mut self, max_concurrency: u32) -> Self {
        self.max_concurrency = max_concurrency;
        self
    }

    /// The presence the bot has when it connects.
    ///
    /// See <https://docs.discord.com/developers/events/gateway-events#identify-identify-structure>
    pub fn presence(mut self, presence: GatewayUpdatePresence) -> Self {
        self.presence = Some(presence);
        self
    }

    /// Total number of members where the gateway will stop sending offline members in the guild member list.
    ///
    /// See the valid values range: <https://docs.discord.com/developers/events/gateway-events#identify-identify-structure>
    pub fn large_threshold(mut self, threshold: u8) -> Self {
        self.large_threshold = Some(threshold.clamp(50, 250));
        self
    }

    /// The transport compression. The best one enabled by the crate features by default.
    ///
    /// See <https://docs.discord.com/developers/events/gateway-events#identify-identify-structure>
    pub fn compression(mut self, compression: Compression) -> Self {
        self.compression = compression;
        self
    }

    /// Replaces the [`IdentifyQueue`], for example to share it between processes.
    ///
    /// The session start limit of [`bot_info`](Self::bot_info) is only used by the default queue.
    pub fn identify_queue(mut self, queue: impl IdentifyQueue) -> Self {
        self.queue = Some(Arc::new(queue));
        self
    }

    /// Replaces the [`SessionStore`], for example to resume sessions after a restart.
    pub fn session_store(mut self, store: impl SessionStore) -> Self {
        self.session_store = Some(Arc::new(store));
        self
    }

    /// Only yields these dispatch events.
    pub fn event_filter(mut self, filter: EventFilter) -> Self {
        self.event_filter = filter;
        self
    }

    /// See <https://docs.discord.com/developers/events/gateway-events#identify-identify-structure>
    pub fn identify_properties(mut self, properties: GatewayIdentifyConnectionProperties) -> Self {
        self.properties = properties;
        self
    }

    /// How many events can wait for the consumer before the shards stop reading.
    pub fn event_buffer(mut self, size: usize) -> Self {
        self.event_buffer = size;
        self
    }

    /// How many commands of a shard can wait to be sent.
    pub fn command_buffer(mut self, size: usize) -> Self {
        self.command_buffer = size;
        self
    }

    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    /// How long gateway requests wait for their dispatch responses.
    pub fn request_timeout(mut self, timeout: Duration) -> Self {
        self.request_timeout = timeout;
        self
    }

    /// Validates the configuration.
    ///
    /// Useful to run a [`Shard`](crate::Shard) yourself, see [`GatewayBuilder::build`] otherwise.
    pub fn into_config(self) -> Result<GatewayConfig, GatewayError> {
        if self.token.is_empty() {
            return Err(GatewayError::InvalidConfig("the token is empty"));
        }
        if self.total_shards == 0 {
            return Err(GatewayError::InvalidConfig(
                "the total number of shards is zero",
            ));
        }
        if self.shards.is_empty() || self.shards.end > self.total_shards {
            return Err(GatewayError::InvalidConfig(
                "the shards to run must be a non-empty range within the total number of shards",
            ));
        }
        if self.max_concurrency == 0 {
            return Err(GatewayError::InvalidConfig("max_concurrency is zero"));
        }
        if self.event_buffer == 0 || self.command_buffer == 0 {
            return Err(GatewayError::InvalidConfig("buffers can't be empty"));
        }

        Ok(GatewayConfig {
            token: self.token.into(),
            intents: self.intents,
            url: self.url.into(),
            shards: self.shards,
            total_shards: self.total_shards,
            max_concurrency: self.max_concurrency,
            presence: self.presence,
            large_threshold: self.large_threshold,
            compression: self.compression,
            queue: self.queue.unwrap_or_else(|| {
                Arc::new(InMemoryIdentifyQueue::limited(self.session_start_limit))
            }),
            session_store: self
                .session_store
                .unwrap_or_else(|| Arc::new(InMemorySessionStore::new())),
            event_filter: self.event_filter,
            capabilities: self.capabilities,
            properties: self.properties,
            event_buffer: self.event_buffer,
            command_buffer: self.command_buffer,
            connect_timeout: self.connect_timeout,
            request_timeout: self.request_timeout,
        })
    }

    /// Builds a gateway with its shard runners prepared but not started.
    pub fn build(self) -> Result<Gateway, GatewayError> {
        Ok(Gateway::new(self.into_config()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builder() -> GatewayBuilder {
        GatewayBuilder::new("token", GatewayIntents::GUILDS)
    }

    #[test]
    fn rejects_invalid_shard_ranges() {
        assert!(builder().shards(0..0, 2).into_config().is_err());
        assert!(builder().shards(1..3, 2).into_config().is_err());
        assert!(builder().shards(0..1, 0).into_config().is_err());
        assert!(builder().shards(2..4, 4).into_config().is_ok());
    }

    #[test]
    fn lists_the_shards_to_run() {
        let config = builder().shards(2..4, 8).into_config().unwrap();
        let numbers: Vec<_> = config
            .shard_ids()
            .map(|id| (id.number(), id.total()))
            .collect();
        assert_eq!(numbers, [(2, 8), (3, 8)]);
    }

    #[test]
    fn debug_hides_the_token() {
        let config = GatewayBuilder::new("secret", GatewayIntents::GUILDS)
            .into_config()
            .unwrap();
        assert!(!format!("{config:?}").contains("secret"));
    }
}
