use std::{future::Future, sync::Arc};

use oxicord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::{
    Cache, CacheBackend, CacheBatch, CacheModels, CacheMutation, CacheStats, CommitOutcome,
    DefaultCacheModels, GuildAvailability, MutationOutcome,
};

/// A backend that stores nothing, in case you do not need a cache.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoCacheBackend;

/// A convenience alias for a cache using [`NoCacheBackend`].
pub type NoCache<M = DefaultCacheModels> = Cache<NoCacheBackend, M>;

#[allow(clippy::manual_async_fn)]
impl<M: CacheModels> CacheBackend<M> for NoCacheBackend {
    type Error = !;

    fn commit(
        &self,
        batch: CacheBatch<M>,
    ) -> impl Future<Output = Result<CommitOutcome<M>, Self::Error>> + Send + '_ {
        async move {
            let outcomes =
                batch
                    .into_mutations()
                    .into_iter()
                    .map(|mutation| match mutation {
                        CacheMutation::UpsertGuild { .. } | CacheMutation::RemoveGuild { .. } => {
                            MutationOutcome::Guild(None)
                        }
                        CacheMutation::UpsertChannel { .. }
                        | CacheMutation::RemoveChannel { .. } => MutationOutcome::Channel(None),
                        CacheMutation::UpsertUser { .. } | CacheMutation::RemoveUser { .. } => {
                            MutationOutcome::User(None)
                        }
                        CacheMutation::UpsertMessage { .. }
                        | CacheMutation::RemoveMessage { .. } => MutationOutcome::Message(None),
                        CacheMutation::SetGuildAvailability { .. } => {
                            MutationOutcome::GuildAvailability(None)
                        }
                        CacheMutation::SetGuildShard { .. } => MutationOutcome::GuildShard(None),
                    })
                    .collect();

            Ok(CommitOutcome::new(outcomes))
        }
    }

    fn get_guild(
        &self,
        _id: GuildId,
    ) -> impl Future<Output = Result<Option<Arc<M::Guild>>, Self::Error>> + Send + '_ {
        async { Ok(None) }
    }

    fn get_guild_availability(
        &self,
        _id: GuildId,
    ) -> impl Future<Output = Result<Option<GuildAvailability>, Self::Error>> + Send + '_ {
        async { Ok(None) }
    }

    fn get_channel(
        &self,
        _id: ChannelId,
    ) -> impl Future<Output = Result<Option<Arc<M::Channel>>, Self::Error>> + Send + '_ {
        async { Ok(None) }
    }

    fn get_guild_channels(
        &self,
        _guild_id: GuildId,
    ) -> impl Future<Output = Result<Vec<ChannelId>, Self::Error>> + Send + '_ {
        async { Ok(Vec::new()) }
    }

    fn get_user(
        &self,
        _id: UserId,
    ) -> impl Future<Output = Result<Option<Arc<M::User>>, Self::Error>> + Send + '_ {
        async { Ok(None) }
    }

    fn get_message(
        &self,
        _id: MessageId,
    ) -> impl Future<Output = Result<Option<Arc<M::Message>>, Self::Error>> + Send + '_ {
        async { Ok(None) }
    }

    fn get_channel_messages(
        &self,
        _channel_id: ChannelId,
    ) -> impl Future<Output = Result<Vec<Arc<M::Message>>, Self::Error>> + Send + '_ {
        async { Ok(Vec::new()) }
    }

    fn sweep_expired(
        &self,
        _limit: usize,
    ) -> impl Future<Output = Result<usize, Self::Error>> + Send + '_ {
        async { Ok(0) }
    }

    fn stats(&self) -> impl Future<Output = Result<Option<CacheStats>, Self::Error>> + Send + '_ {
        async { Ok(Some(CacheStats::default())) }
    }

    fn invalidate_shard(
        &self,
        _shard: u32,
    ) -> impl Future<Output = Result<Option<usize>, Self::Error>> + Send + '_ {
        async { Ok(Some(0)) }
    }
}

#[cfg(test)]
mod tests {
    use oxicord_api_types::v10::{
        channel::{ApiChannel, ApiMessage},
        guild::ApiGuild,
        user::ApiUser,
    };
    use oxicord_snowflake::GuildId;

    use crate::{CacheModel, CacheModels};

    use super::NoCache;

    struct TestGuild {
        id: GuildId,
    }

    impl CacheModel for TestGuild {
        type Id = GuildId;

        fn id(&self) -> Self::Id {
            self.id
        }
    }

    impl From<ApiGuild> for TestGuild {
        fn from(guild: ApiGuild) -> Self {
            Self { id: guild.id }
        }
    }

    struct TestModels;

    impl CacheModels for TestModels {
        type Guild = TestGuild;
        type Channel = ApiChannel;
        type User = ApiUser;
        type Message = ApiMessage;
    }

    #[tokio::test]
    async fn cache_facade_with_no_cache_backend_does_not_retain_values() {
        let cache = NoCache::<TestModels>::new();
        let id = GuildId::new(1);

        assert!(
            cache
                .guilds()
                .insert(TestGuild { id })
                .await
                .unwrap()
                .is_none()
        );
        assert!(cache.guilds().get(id).await.unwrap().is_none());
        assert_eq!(cache.stats().await.unwrap().unwrap().guilds, 0);
    }
}
