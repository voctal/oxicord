use std::hash::Hash;

use oxicord_api_types::v10::guild::ApiGuild;
use oxicord_api_types::v10::{
    channel::{ApiChannel, ApiMessage},
    user::ApiUser,
};
use oxicord_snowflake::{ChannelId, GuildId, MessageId, UserId};

/// Represents a cacheable model. It provides the cache key for a model.
///
/// Composite keys such as `(GuildId, UserId)` are possible.
pub trait CacheModel: Send + Sync + 'static {
    /// Key type used to index this model.
    type Id: Copy + Eq + Hash + Send + Sync + 'static;

    /// Returns the key used by the cache.
    fn id(&self) -> Self::Id;
}

/// The models used by a cache.
pub trait CacheModels: Send + Sync + 'static {
    /// The cached guild representation.
    ///
    /// Implement `CacheModel<Id = GuildId>` and `From<ApiGuild>` for the chosen
    /// model.
    type Guild: CacheModel<Id = GuildId> + From<ApiGuild> + Send + Sync + 'static;

    /// The cached channel representation.
    ///
    /// Implement `CacheModel<Id = ChannelId>` and `From<ApiChannel>` for the
    /// chosen model.
    type Channel: CacheModel<Id = ChannelId> + From<ApiChannel> + Send + Sync + 'static;

    /// The cached user representation.
    ///
    /// Implement `CacheModel<Id = UserId>` and `From<ApiUser>` for the chosen
    /// model.
    type User: CacheModel<Id = UserId> + From<ApiUser> + Send + Sync + 'static;

    /// The cached message representation.
    ///
    /// The channel ID is supplied separately when inserting messages so custom
    /// models need not retain that relationship.
    type Message: CacheModel<Id = MessageId> + From<ApiMessage> + Send + Sync + 'static;
}

/// The default cache models, with the full types from oxicord_api_types.
///
/// This is not recommended in production:
///
/// The types contains all the existing fields, but you probably only need to cache
/// a tiny subset of them. For example, a single message takes more than 2Ko of memory.
/// By providing custom reduced types, you can cut your memory footprint by a lot.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultCacheModels;

impl CacheModels for DefaultCacheModels {
    type Guild = ApiGuild;
    type Channel = ApiChannel;
    type User = ApiUser;
    type Message = ApiMessage;
}

impl CacheModel for ApiGuild {
    type Id = GuildId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl CacheModel for ApiChannel {
    type Id = ChannelId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl CacheModel for ApiUser {
    type Id = UserId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl CacheModel for ApiMessage {
    type Id = MessageId;

    fn id(&self) -> Self::Id {
        self.id
    }
}
