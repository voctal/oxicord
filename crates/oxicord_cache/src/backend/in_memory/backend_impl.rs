use super::*;

impl<M: CacheModels> Default for InMemoryBackend<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: CacheModels> CacheBackend<M> for InMemoryBackend<M> {
    type Error = !;

    #[allow(clippy::manual_async_fn)]
    fn commit(
        &self,
        batch: CacheBatch<M>,
    ) -> impl Future<Output = Result<CommitOutcome<M>, Self::Error>> + Send + '_ {
        async move { Ok(self.commit_batch(batch)) }
    }

    #[allow(clippy::manual_async_fn)]
    fn get_guild(
        &self,
        id: GuildId,
    ) -> impl Future<Output = Result<Option<Arc<M::Guild>>, Self::Error>> + Send + '_ {
        async move { Ok(self.get_guild_value(id)) }
    }

    #[allow(clippy::manual_async_fn)]
    fn get_guild_availability(
        &self,
        id: GuildId,
    ) -> impl Future<Output = Result<Option<GuildAvailability>, Self::Error>> + Send + '_ {
        async move { Ok(self.get_guild_availability_value(id)) }
    }

    #[allow(clippy::manual_async_fn)]
    fn get_channel(
        &self,
        id: ChannelId,
    ) -> impl Future<Output = Result<Option<Arc<M::Channel>>, Self::Error>> + Send + '_ {
        async move { Ok(self.get_channel_value(id)) }
    }

    #[allow(clippy::manual_async_fn)]
    fn get_guild_channels(
        &self,
        guild_id: GuildId,
    ) -> impl Future<Output = Result<Vec<ChannelId>, Self::Error>> + Send + '_ {
        async move { Ok(self.get_guild_channel_ids(guild_id)) }
    }

    #[allow(clippy::manual_async_fn)]
    fn get_user(
        &self,
        id: UserId,
    ) -> impl Future<Output = Result<Option<Arc<M::User>>, Self::Error>> + Send + '_ {
        async move { Ok(self.get_user_value(id)) }
    }

    #[allow(clippy::manual_async_fn)]
    fn get_message(
        &self,
        id: MessageId,
    ) -> impl Future<Output = Result<Option<Arc<M::Message>>, Self::Error>> + Send + '_ {
        async move { Ok(self.get_message_value(id)) }
    }

    #[allow(clippy::manual_async_fn)]
    fn get_channel_messages(
        &self,
        channel_id: ChannelId,
    ) -> impl Future<Output = Result<Vec<Arc<M::Message>>, Self::Error>> + Send + '_ {
        async move { Ok(self.get_channel_message_values(channel_id)) }
    }

    #[allow(clippy::manual_async_fn)]
    fn sweep_expired(
        &self,
        limit: usize,
    ) -> impl Future<Output = Result<usize, Self::Error>> + Send + '_ {
        async move { Ok(self.sweep_expired_batch(limit)) }
    }

    #[allow(clippy::manual_async_fn)]
    fn stats(&self) -> impl Future<Output = Result<Option<CacheStats>, Self::Error>> + Send + '_ {
        async move { Ok(Some(self.stats_snapshot())) }
    }

    #[allow(clippy::manual_async_fn)]
    fn invalidate_shard(
        &self,
        shard: u32,
    ) -> impl Future<Output = Result<Option<usize>, Self::Error>> + Send + '_ {
        async move { Ok(Some(self.invalidate_shard_guilds(shard))) }
    }
}
