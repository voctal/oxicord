use std::{
    collections::VecDeque,
    future::Future,
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use dashmap::{DashMap, DashSet};
use oxicord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::{
    Cache, CacheBackend, CacheBatch, CacheModels, CacheMutation, CacheStats, CommitOutcome,
    DefaultCacheModels, GuildAvailability, MutationOutcome,
};

mod backend_impl;
mod commit;
mod maintenance;

/// A convenience alias for a cache using [InMemoryBackend].
pub type InMemoryCache<M = DefaultCacheModels> = Cache<InMemoryBackend<M>, M>;

#[cfg(test)]
mod tests;

/// An in-memory cache backend.
pub struct InMemoryBackend<M: CacheModels = DefaultCacheModels> {
    guilds: DashMap<GuildId, CacheEntry<M::Guild>>,
    guild_availability: DashMap<GuildId, GuildAvailability>,
    guild_shards: DashMap<GuildId, u32>,
    shard_guilds: DashMap<u32, DashSet<GuildId>>,
    channels: DashMap<ChannelId, CacheEntry<M::Channel>>,
    guild_channels: DashMap<GuildId, DashSet<ChannelId>>,
    channel_guilds: DashMap<ChannelId, GuildId>,
    users: DashMap<UserId, CacheEntry<M::User>>,
    messages: DashMap<MessageId, CacheEntry<M::Message>>,
    channel_messages: DashMap<ChannelId, VecDeque<MessageId>>,
    message_channels: DashMap<MessageId, ChannelId>,
    state_lock: RwLock<()>,
    expiry_queue: Mutex<VecDeque<ExpiryRecord>>,
    guild_insertions: Mutex<VecDeque<(GuildId, u64)>>,
    channel_insertions: Mutex<VecDeque<(ChannelId, u64)>>,
    user_insertions: Mutex<VecDeque<(UserId, u64)>>,
    message_insertions: Mutex<VecDeque<(MessageId, u64)>>,
    next_generation: AtomicU64,
    active_ttl_entries: AtomicUsize,
}

struct CacheEntry<T> {
    value: Arc<T>,
    inserted_at: Instant,
    ttl: Option<Duration>,
    generation: u64,
}

impl<T> CacheEntry<T> {
    fn new(value: T, ttl: Option<Duration>, generation: u64) -> Self {
        Self {
            value: Arc::new(value),
            inserted_at: Instant::now(),
            ttl,
            generation,
        }
    }

    fn is_expired(&self, now: Instant) -> bool {
        self.ttl
            .is_some_and(|ttl| now.saturating_duration_since(self.inserted_at) >= ttl)
    }
}

#[derive(Clone, Copy)]
enum ExpiringResource {
    Guild(GuildId),
    Channel(ChannelId),
    User(UserId),
    Message(MessageId),
}

struct ExpiryRecord {
    resource: ExpiringResource,
    inserted_at: Instant,
    ttl: Duration,
    generation: u64,
}

impl ExpiryRecord {
    fn is_expired(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.inserted_at) >= self.ttl
    }
}

impl<M: CacheModels> InMemoryBackend<M> {
    /// Creates an empty in-memory backend.
    pub fn new() -> Self {
        Self {
            guilds: DashMap::new(),
            guild_availability: DashMap::new(),
            guild_shards: DashMap::new(),
            shard_guilds: DashMap::new(),
            channels: DashMap::new(),
            guild_channels: DashMap::new(),
            channel_guilds: DashMap::new(),
            users: DashMap::new(),
            messages: DashMap::new(),
            channel_messages: DashMap::new(),
            message_channels: DashMap::new(),
            state_lock: RwLock::new(()),
            expiry_queue: Mutex::new(VecDeque::new()),
            guild_insertions: Mutex::new(VecDeque::new()),
            channel_insertions: Mutex::new(VecDeque::new()),
            user_insertions: Mutex::new(VecDeque::new()),
            message_insertions: Mutex::new(VecDeque::new()),
            next_generation: AtomicU64::new(1),
            active_ttl_entries: AtomicUsize::new(0),
        }
    }
}
