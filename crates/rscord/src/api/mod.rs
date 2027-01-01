use std::sync::Arc;

use rscord_api_types::v10::{
    channel::{ApiChannel, ApiMessage},
    guild::{ApiGuild, ApiGuildMember},
    role::ApiRole,
    user::ApiUser,
    voice::ApiVoiceState,
};
use rscord_cache::{Cache, CacheBackend, CacheModels, DefaultCacheModels, InMemoryBackend};
use rscord_rest::Rest;
use rscord_snowflake::{ChannelId, GuildId, MessageId, RoleId, UserId};
use thiserror::Error;

mod application;
mod audit_log;
mod auto_moderation;
mod channel;
mod emoji;
mod entitlement;
mod gateway;
mod guild;
mod interactions;
mod invite;
mod lobby;
mod oauth2;
mod poll;
mod request;
mod scheduled_event;
mod soundboard;
mod stage_instance;
mod sticker;
mod subscription;
mod template;
mod user;
mod voice;
mod webhook;

pub use request::{AcceptsFiles, Execute, ExecuteCached, NoFiles, NoQuery, PendingRequest};
use request::{delete, send, send_raw};

/// Lightweight API methods wrapper.
///
/// Cloning an `Api` is cheap.
pub struct Api<B = InMemoryBackend<DefaultCacheModels>, M = DefaultCacheModels>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    pub(crate) rest: Arc<Rest>,
    pub(crate) cache: Arc<Cache<B, M>>,
}

/// An error returned by an API request or its cache update.
#[derive(Debug, Error)]
pub enum ApiError<E: std::error::Error + Send + Sync + 'static> {
    /// The REST request failed.
    #[error(transparent)]
    Rest(#[from] rscord_rest::RestError),
    /// The configured cache failed to apply the result.
    #[error("failed to update the cache: {0}")]
    Cache(#[source] E),
}

impl<B, M> Clone for Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    fn clone(&self) -> Self {
        Self {
            rest: Arc::clone(&self.rest),
            cache: Arc::clone(&self.cache),
        }
    }
}

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Creates an API wrapper with the given cache.
    pub fn with_cache(rest: Arc<Rest>, cache: Arc<Cache<B, M>>) -> Self {
        Self { rest, cache }
    }

    /// Returns the rest.
    pub fn rest(&self) -> &Arc<Rest> {
        &self.rest
    }

    /// Returns the cache.
    pub fn cache(&self) -> &Arc<Cache<B, M>> {
        &self.cache
    }

    async fn cache_guild(&self, guild: &ApiGuild) -> Result<(), ApiError<B::Error>> {
        self.cache
            .guilds()
            .insert(guild.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }

    async fn cache_channel(&self, channel: &ApiChannel) -> Result<(), ApiError<B::Error>> {
        self.cache
            .channels()
            .insert(channel.guild_id, channel.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }

    async fn uncache_channel(&self, id: ChannelId) -> Result<(), ApiError<B::Error>> {
        self.cache
            .channels()
            .remove(id)
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }

    async fn cache_message(&self, message: &ApiMessage) -> Result<(), ApiError<B::Error>> {
        self.cache
            .messages()
            .insert(message.channel_id, message.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }

    async fn uncache_message(&self, id: MessageId) -> Result<(), ApiError<B::Error>> {
        self.cache
            .messages()
            .remove(id)
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }

    async fn cache_member(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        member: &ApiGuildMember,
    ) -> Result<(), ApiError<B::Error>> {
        self.cache
            .members()
            .insert(guild_id, user_id, member.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }

    async fn uncache_member(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> Result<(), ApiError<B::Error>> {
        self.cache
            .members()
            .remove(guild_id, user_id)
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }

    async fn cache_role(
        &self,
        guild_id: GuildId,
        role: &ApiRole,
    ) -> Result<(), ApiError<B::Error>> {
        self.cache
            .roles()
            .insert(guild_id, role.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }

    async fn uncache_role(&self, id: RoleId) -> Result<(), ApiError<B::Error>> {
        self.cache
            .roles()
            .remove(id)
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }

    async fn cache_voice_state(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        voice_state: &ApiVoiceState,
    ) -> Result<(), ApiError<B::Error>> {
        // The same as the ones the cache gets from the gateway.
        let voice_state = ApiVoiceState {
            guild_id: Some(guild_id),
            member: None,
            ..voice_state.clone()
        };
        let voice_states = self.cache.voice_states();
        if voice_state.channel_id.is_some() {
            voice_states.insert(guild_id, user_id, voice_state).await
        } else {
            voice_states.remove(guild_id, user_id).await
        }
        .map_err(ApiError::Cache)?;
        Ok(())
    }

    async fn cache_user(&self, user: &ApiUser) -> Result<(), ApiError<B::Error>> {
        self.cache
            .users()
            .insert(user.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }
}

impl From<ApiError<!>> for rscord_rest::RestError {
    fn from(error: ApiError<!>) -> Self {
        match error {
            ApiError::Rest(rest) => rest,
            ApiError::Cache(never) => match never {},
        }
    }
}
