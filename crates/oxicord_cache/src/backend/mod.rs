use std::{future::Future, sync::Arc};

use oxicord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::{CacheBatch, CacheModels, CacheStats, CommitOutcome, GuildAvailability};

mod in_memory;
mod no_cache;

pub use in_memory::{InMemoryBackend, InMemoryCache};
pub use no_cache::{NoCache, NoCacheBackend};

/// Storage operations required by the cache.
pub trait CacheBackend<M: CacheModels>: Send + Sync + 'static {
    /// Errors produced by this backend.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Applies a batch in mutation order and returns previous values in that order.
    ///
    /// Backends may provide differents atomicity guarantees.
    fn commit(
        &self,
        batch: CacheBatch<M>,
    ) -> impl Future<Output = Result<CommitOutcome<M>, Self::Error>> + Send + '_;

    /// Returns a guild, if present.
    fn get_guild(
        &self,
        id: GuildId,
    ) -> impl Future<Output = Result<Option<Arc<M::Guild>>, Self::Error>> + Send + '_;

    /// Returns recorded gateway availability for a guild.
    fn get_guild_availability(
        &self,
        id: GuildId,
    ) -> impl Future<Output = Result<Option<GuildAvailability>, Self::Error>> + Send + '_;

    /// Returns a channel, if present.
    fn get_channel(
        &self,
        id: ChannelId,
    ) -> impl Future<Output = Result<Option<Arc<M::Channel>>, Self::Error>> + Send + '_;

    /// Returns the channel IDs indexed under a guild.
    fn get_guild_channels(
        &self,
        guild_id: GuildId,
    ) -> impl Future<Output = Result<Vec<ChannelId>, Self::Error>> + Send + '_;

    /// Returns a user, if present.
    fn get_user(
        &self,
        id: UserId,
    ) -> impl Future<Output = Result<Option<Arc<M::User>>, Self::Error>> + Send + '_;

    /// Returns a message, if present.
    fn get_message(
        &self,
        id: MessageId,
    ) -> impl Future<Output = Result<Option<Arc<M::Message>>, Self::Error>> + Send + '_;

    /// Returns cached messages in a channel in insertion order, oldest first.
    fn get_channel_messages(
        &self,
        channel_id: ChannelId,
    ) -> impl Future<Output = Result<Vec<Arc<M::Message>>, Self::Error>> + Send + '_;

    /// Removes up to `limit` expired resources and returns the number removed.
    fn sweep_expired(
        &self,
        limit: usize,
    ) -> impl Future<Output = Result<usize, Self::Error>> + Send + '_;

    /// Returns backend statistics, if supported by the backend.
    fn stats(&self) -> impl Future<Output = Result<Option<CacheStats>, Self::Error>> + Send + '_ {
        async { Ok(None) }
    }

    /// Removes all guild data associated with a gateway shard.
    fn invalidate_shard(
        &self,
        _shard: u32,
    ) -> impl Future<Output = Result<Option<usize>, Self::Error>> + Send + '_ {
        async { Ok(None) }
    }
}
