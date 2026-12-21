use std::{marker::PhantomData, sync::Arc};

use oxicord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::{
    CacheBackend, CacheBatch, CacheConfig, CacheModels, GuildAvailability, MutationOutcome,
};

// Note for this file:
// - The `insert` dont check if the resource cache is enabled because `apply_config`
//   will transform it in a removal mutation if not.
// - The `remove` methods should always work, even if the resource cache is disabled.

/// A view over guild operations for a [`Cache`].
pub struct Guilds<'a, B, M: CacheModels> {
    pub(super) backend: &'a B,
    pub(super) config: &'a CacheConfig<M>,
    pub(super) models: PhantomData<fn() -> M>,
}

impl<B, M> Guilds<'_, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Inserts a guild, converting it into the configured cached model.
    pub async fn insert(
        &self,
        guild: impl Into<M::Guild>,
    ) -> Result<Option<Arc<M::Guild>>, B::Error> {
        let guild = guild.into();

        let mut batch = CacheBatch::new();
        batch.upsert_guild(guild);
        batch.apply_config(self.config);
        let outcome = self.backend.commit(batch).await?;

        match outcome.into_mutations().into_iter().next() {
            Some(MutationOutcome::Guild(previous)) => Ok(previous),
            _ => unreachable!("backend must return outcomes matching batch mutations"),
        }
    }

    /// Returns a guild, if it is cached.
    pub async fn get(&self, id: GuildId) -> Result<Option<Arc<M::Guild>>, B::Error> {
        if !self.config.guilds().enabled() {
            return Ok(None);
        }

        let guild = self.backend.get_guild(id).await?;
        Ok(guild.filter(|guild| self.config.guilds().accepts(guild)))
    }

    /// Returns recorded gateway availability for a guild.
    pub async fn availability(&self, id: GuildId) -> Result<Option<GuildAvailability>, B::Error> {
        if !self.config.guilds().enabled() {
            return Ok(None);
        }

        self.backend.get_guild_availability(id).await
    }

    /// Removes a guild, returning it if it was cached.
    pub async fn remove(&self, id: GuildId) -> Result<Option<Arc<M::Guild>>, B::Error> {
        let mut batch = CacheBatch::new();

        batch.remove_guild(id);
        let outcome = self.backend.commit(batch).await?;

        match outcome.into_mutations().into_iter().next() {
            Some(MutationOutcome::Guild(previous)) => Ok(previous),
            _ => unreachable!("backend must return outcomes matching batch mutations"),
        }
    }
}

/// A view over channel operations for a [`Cache`].
pub struct Channels<'a, B, M: CacheModels> {
    pub(super) backend: &'a B,
    pub(super) config: &'a CacheConfig<M>,
    pub(super) models: PhantomData<fn() -> M>,
}

impl<B, M> Channels<'_, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Inserts a channel, converting it into the configured cached model.
    pub async fn insert(
        &self,
        guild_id: Option<GuildId>,
        channel: impl Into<M::Channel>,
    ) -> Result<Option<Arc<M::Channel>>, B::Error> {
        let channel = channel.into();

        let mut batch = CacheBatch::new();
        batch.upsert_channel(guild_id, channel);
        batch.apply_config(self.config);
        let outcome = self.backend.commit(batch).await?;

        match outcome.into_mutations().into_iter().next() {
            Some(MutationOutcome::Channel(previous)) => Ok(previous),
            _ => unreachable!("backend must return outcomes matching batch mutations"),
        }
    }

    /// Returns a channel, if it is cached.
    pub async fn get(&self, id: ChannelId) -> Result<Option<Arc<M::Channel>>, B::Error> {
        if !self.config.channels().enabled() {
            return Ok(None);
        }

        let channel = self.backend.get_channel(id).await?;
        Ok(channel.filter(|channel| self.config.channels().accepts(channel)))
    }

    /// Returns channel IDs indexed under a guild.
    pub async fn ids_in_guild(&self, guild_id: GuildId) -> Result<Vec<ChannelId>, B::Error> {
        if !self.config.channels().enabled() {
            return Ok(Vec::new());
        }

        self.backend.get_guild_channels(guild_id).await
    }

    /// Removes a channel, returning it if it was cached.
    pub async fn remove(&self, id: ChannelId) -> Result<Option<Arc<M::Channel>>, B::Error> {
        let mut batch = CacheBatch::new();

        batch.remove_channel(id);
        let outcome = self.backend.commit(batch).await?;

        match outcome.into_mutations().into_iter().next() {
            Some(MutationOutcome::Channel(previous)) => Ok(previous),
            _ => unreachable!("backend must return outcomes matching batch mutations"),
        }
    }
}

/// A view over user operations for a [`Cache`].
pub struct Users<'a, B, M: CacheModels> {
    pub(super) backend: &'a B,
    pub(super) config: &'a CacheConfig<M>,
    pub(super) models: PhantomData<fn() -> M>,
}

impl<B, M> Users<'_, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Inserts a user, converting it into the configured cached model.
    pub async fn insert(&self, user: impl Into<M::User>) -> Result<Option<Arc<M::User>>, B::Error> {
        let mut batch = CacheBatch::new();

        batch.upsert_user(user.into());
        batch.apply_config(self.config);
        let outcome = self.backend.commit(batch).await?;

        match outcome.into_mutations().into_iter().next() {
            Some(MutationOutcome::User(previous)) => Ok(previous),
            _ => unreachable!("backend must return outcomes matching batch mutations"),
        }
    }

    /// Returns a user, if it is cached.
    pub async fn get(&self, id: UserId) -> Result<Option<Arc<M::User>>, B::Error> {
        if !self.config.users().enabled() {
            return Ok(None);
        }

        let user = self.backend.get_user(id).await?;
        Ok(user.filter(|user| self.config.users().accepts(user)))
    }

    /// Removes a user, returning it if it was cached.
    pub async fn remove(&self, id: UserId) -> Result<Option<Arc<M::User>>, B::Error> {
        let mut batch = CacheBatch::new();

        batch.remove_user(id);
        let outcome = self.backend.commit(batch).await?;

        match outcome.into_mutations().into_iter().next() {
            Some(MutationOutcome::User(previous)) => Ok(previous),
            _ => unreachable!("backend must return outcomes matching batch mutations"),
        }
    }
}

/// A view over message operations for a [`Cache`].
pub struct Messages<'a, B, M: CacheModels> {
    pub(super) backend: &'a B,
    pub(super) config: &'a CacheConfig<M>,
    pub(super) models: PhantomData<fn() -> M>,
}

impl<B, M> Messages<'_, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Inserts a message into a channel, converting it into the configured cached model.
    pub async fn insert(
        &self,
        channel_id: ChannelId,
        message: impl Into<M::Message>,
    ) -> Result<Option<Arc<M::Message>>, B::Error> {
        let mut batch = CacheBatch::new();

        batch.upsert_message(channel_id, message.into());
        batch.apply_config(self.config);
        let outcome = self.backend.commit(batch).await?;

        match outcome.into_mutations().into_iter().next() {
            Some(MutationOutcome::Message(previous)) => Ok(previous),
            _ => unreachable!("backend must return outcomes matching batch mutations"),
        }
    }

    /// Returns a message, if it is cached.
    pub async fn get(&self, id: MessageId) -> Result<Option<Arc<M::Message>>, B::Error> {
        if !self.config.messages().enabled() {
            return Ok(None);
        }

        let message = self.backend.get_message(id).await?;
        Ok(message.filter(|message| self.config.messages().accepts(message)))
    }

    /// Returns messages in a channel in insertion order, oldest first.
    pub async fn in_channel(
        &self,
        channel_id: ChannelId,
    ) -> Result<Vec<Arc<M::Message>>, B::Error> {
        if !self.config.messages().enabled() {
            return Ok(Vec::new());
        }

        Ok(self
            .backend
            .get_channel_messages(channel_id)
            .await?
            .into_iter()
            .filter(|message| self.config.messages().accepts(message))
            .collect())
    }

    /// Removes a message, returning it if it was cached.
    pub async fn remove(&self, id: MessageId) -> Result<Option<Arc<M::Message>>, B::Error> {
        let mut batch = CacheBatch::new();

        batch.remove_message(id);
        let outcome = self.backend.commit(batch).await?;

        match outcome.into_mutations().into_iter().next() {
            Some(MutationOutcome::Message(previous)) => Ok(previous),
            _ => unreachable!("backend must return outcomes matching batch mutations"),
        }
    }
}
