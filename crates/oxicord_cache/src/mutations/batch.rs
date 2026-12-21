use std::time::Duration;

use oxicord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::{CacheConfig, CacheModel, CacheModels, CacheMutation, GuildAvailability};

/// An ordered collection of cache mutations to commit to a backend.
pub struct CacheBatch<M: CacheModels> {
    mutations: Vec<CacheMutation<M>>,
}

impl<M: CacheModels> CacheBatch<M> {
    /// Creates an empty batch.
    pub fn new() -> Self {
        Self {
            mutations: Vec::new(),
        }
    }

    /// Returns the ordered mutations in this batch.
    pub fn mutations(&self) -> &[CacheMutation<M>] {
        &self.mutations
    }

    /// Returns whether the batch contains no mutations.
    pub fn is_empty(&self) -> bool {
        self.mutations.is_empty()
    }

    /// Consumes the batch and returns its ordered mutations.
    pub fn into_mutations(self) -> Vec<CacheMutation<M>> {
        self.mutations
    }

    pub(crate) fn apply_config(&mut self, config: &CacheConfig<M>) {
        for mutation in &mut self.mutations {
            match mutation {
                CacheMutation::UpsertGuild {
                    id,
                    guild,
                    ttl,
                    capacity,
                } => {
                    let policy = config.guilds();
                    if !policy.accepts(guild) {
                        *mutation = CacheMutation::RemoveGuild { id: *id };
                        continue;
                    }
                    if ttl.is_none() {
                        *ttl = policy.ttl();
                    }
                    if capacity.is_none() {
                        *capacity = policy.capacity();
                    }
                }
                CacheMutation::UpsertChannel {
                    id,
                    channel,
                    ttl,
                    capacity,
                    ..
                } => {
                    let policy = config.channels();
                    if !policy.accepts(channel) {
                        *mutation = CacheMutation::RemoveChannel { id: *id };
                        continue;
                    }
                    if ttl.is_none() {
                        *ttl = policy.ttl();
                    }
                    if capacity.is_none() {
                        *capacity = policy.capacity();
                    }
                }
                CacheMutation::UpsertUser {
                    id,
                    user,
                    ttl,
                    capacity,
                } => {
                    let policy = config.users();
                    if !policy.accepts(user) {
                        *mutation = CacheMutation::RemoveUser { id: *id };
                        continue;
                    }
                    if ttl.is_none() {
                        *ttl = policy.ttl();
                    }
                    if capacity.is_none() {
                        *capacity = policy.capacity();
                    }
                }
                CacheMutation::UpsertMessage {
                    id,
                    message,
                    ttl,
                    capacity,
                    per_channel_capacity,
                    ..
                } => {
                    let policy = config.messages();
                    if !policy.accepts(message) {
                        *mutation = CacheMutation::RemoveMessage { id: *id };
                        continue;
                    }
                    if ttl.is_none() {
                        *ttl = policy.ttl();
                    }
                    if capacity.is_none() {
                        *capacity = policy.capacity();
                    }
                    if per_channel_capacity.is_none() {
                        *per_channel_capacity = policy.per_channel_capacity();
                    }
                }
                _ => {}
            }
        }
    }
}

impl<M: CacheModels> Default for CacheBatch<M> {
    fn default() -> Self {
        Self::new()
    }
}

// Resources operations
impl<M: CacheModels> CacheBatch<M> {
    /// Adds a guild insert or replacement to the batch.
    pub fn upsert_guild(&mut self, guild: M::Guild) -> &mut Self {
        self.mutations.push(CacheMutation::UpsertGuild {
            id: guild.id(),
            guild,
            ttl: None,
            capacity: None,
        });
        self
    }

    /// Adds a guild insert with an explicit time-to-live.
    pub fn upsert_guild_with_ttl(&mut self, guild: M::Guild, ttl: Duration) -> &mut Self {
        self.mutations.push(CacheMutation::UpsertGuild {
            id: guild.id(),
            guild,
            ttl: Some(ttl),
            capacity: None,
        });
        self
    }

    /// Adds a guild removal to the batch.
    pub fn remove_guild(&mut self, id: GuildId) -> &mut Self {
        self.mutations.push(CacheMutation::RemoveGuild { id });
        self
    }

    /// Adds a channel insert or replacement to the batch.
    pub fn upsert_channel(&mut self, guild_id: Option<GuildId>, channel: M::Channel) -> &mut Self {
        self.mutations.push(CacheMutation::UpsertChannel {
            id: channel.id(),
            guild_id,
            channel,
            ttl: None,
            capacity: None,
        });
        self
    }

    /// Adds a channel insert with an explicit time-to-live.
    pub fn upsert_channel_with_ttl(
        &mut self,
        guild_id: Option<GuildId>,
        channel: M::Channel,
        ttl: Duration,
    ) -> &mut Self {
        self.mutations.push(CacheMutation::UpsertChannel {
            id: channel.id(),
            guild_id,
            channel,
            ttl: Some(ttl),
            capacity: None,
        });
        self
    }

    /// Adds a channel removal to the batch.
    pub fn remove_channel(&mut self, id: ChannelId) -> &mut Self {
        self.mutations.push(CacheMutation::RemoveChannel { id });
        self
    }

    /// Adds a user insert or replacement to the batch.
    pub fn upsert_user(&mut self, user: M::User) -> &mut Self {
        self.mutations.push(CacheMutation::UpsertUser {
            id: user.id(),
            user,
            ttl: None,
            capacity: None,
        });
        self
    }

    /// Adds a user insert with an explicit time-to-live.
    pub fn upsert_user_with_ttl(&mut self, user: M::User, ttl: Duration) -> &mut Self {
        self.mutations.push(CacheMutation::UpsertUser {
            id: user.id(),
            user,
            ttl: Some(ttl),
            capacity: None,
        });
        self
    }

    /// Adds a user removal to the batch.
    pub fn remove_user(&mut self, id: UserId) -> &mut Self {
        self.mutations.push(CacheMutation::RemoveUser { id });
        self
    }

    /// Adds a message insert or replacement to the batch.
    pub fn upsert_message(&mut self, channel_id: ChannelId, message: M::Message) -> &mut Self {
        self.mutations.push(CacheMutation::UpsertMessage {
            id: message.id(),
            channel_id,
            message,
            ttl: None,
            capacity: None,
            per_channel_capacity: None,
        });
        self
    }

    /// Adds a message insert with an explicit time-to-live.
    pub fn upsert_message_with_ttl(
        &mut self,
        channel_id: ChannelId,
        message: M::Message,
        ttl: Duration,
    ) -> &mut Self {
        self.mutations.push(CacheMutation::UpsertMessage {
            id: message.id(),
            channel_id,
            message,
            ttl: Some(ttl),
            capacity: None,
            per_channel_capacity: None,
        });
        self
    }

    /// Adds a message removal to the batch.
    pub fn remove_message(&mut self, id: MessageId) -> &mut Self {
        self.mutations.push(CacheMutation::RemoveMessage { id });
        self
    }

    /// Adds a gateway availability update for a guild.
    pub fn set_guild_availability(
        &mut self,
        id: GuildId,
        availability: GuildAvailability,
    ) -> &mut Self {
        self.mutations
            .push(CacheMutation::SetGuildAvailability { id, availability });
        self
    }

    /// Adds the source shard for a guild.
    pub fn set_guild_shard(&mut self, id: GuildId, shard: u32) -> &mut Self {
        self.mutations
            .push(CacheMutation::SetGuildShard { id, shard });
        self
    }
}
