use oxicord_api_types::v10::{
    channel::{ApiChannel, ApiMessage},
    gateway::{GatewayDispatchEvent, GatewayGuildCreate},
    guild::{ApiGuild, ApiUnavailableGuild},
};
use oxicord_gateway::{GatewayDispatch, GatewayDispatchData};
use oxicord_snowflake::{ChannelId, GuildId, MessageId};
use serde::Deserialize;
use thiserror::Error;

use crate::{Cache, CacheBackend, CacheBatch, CacheModels, GuildAvailability};

mod dispatch;

#[cfg(test)]
mod tests;

/// Errors returned while applying a gateway dispatch to a cache.
#[derive(Debug, Error)]
pub enum GatewayApplyError<E: std::error::Error + 'static> {
    /// The dispatch payload could not be decoded.
    #[error("failed to decode gateway dispatch payload: {0}")]
    Decode(#[from] serde_json::Error),
    /// The cache backend failed to apply the updates.
    #[error("cache backend failed while applying gateway dispatch: {0}")]
    Backend(E),
}

#[derive(Deserialize)]
struct GuildDeletePayload {
    id: GuildId,
    unavailable: Option<bool>,
}

#[derive(Deserialize)]
struct ChannelDeletePayload {
    id: ChannelId,
}

#[derive(Deserialize)]
struct MessageDeletePayload {
    id: MessageId,
}
