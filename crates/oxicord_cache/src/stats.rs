/// A point-in-time count of in-memory cache entries and maintenance queues.
///
/// These counts do not estimate heap usage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheStats {
    /// Number of cached guilds.
    pub guilds: usize,
    /// Number of cached channels.
    pub channels: usize,
    /// Number of cached users.
    pub users: usize,
    /// Number of cached messages.
    pub messages: usize,
    /// Number of guilds with at least one indexed channel.
    pub guilds_with_channels: usize,
    /// Number of channel-to-guild index links.
    pub channel_guild_links: usize,
    /// Number of queued TTL records, including records made stale by updates.
    pub pending_expiry_records: usize,
    /// Number of queued guild insertions used by capacity eviction.
    pub pending_guild_evictions: usize,
    /// Number of queued channel insertions used by capacity eviction.
    pub pending_channel_evictions: usize,
    /// Number of queued user insertions used by capacity eviction.
    pub pending_user_evictions: usize,
    /// Number of queued message insertions used by capacity eviction.
    pub pending_message_evictions: usize,
    /// Number of guilds currently associated with a gateway shard.
    pub shard_tracked_guilds: usize,
    /// Number of resources with active TTL policies.
    pub ttl_entries: usize,
}
