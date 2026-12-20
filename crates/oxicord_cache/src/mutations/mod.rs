use std::{sync::Arc, time::Duration};

use oxicord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::CacheModels;

mod batch;

pub use batch::*;

/// Whether a guild is currently available according to the gateway.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuildAvailability {
    /// The guild is available.
    Available,
    /// Discord reported the guild unavailable, usually during an outage.
    Unavailable,
}

/// One resource mutation in a [`CacheBatch`].
pub enum CacheMutation<M: CacheModels> {
    /// Insert or replace a guild.
    UpsertGuild {
        id: GuildId,
        guild: M::Guild,
        ttl: Option<Duration>,
        capacity: Option<usize>,
    },
    /// Remove a guild.
    RemoveGuild { id: GuildId },
    /// Insert or replace a channel.
    UpsertChannel {
        id: ChannelId,
        guild_id: Option<GuildId>,
        channel: M::Channel,
        ttl: Option<Duration>,
        capacity: Option<usize>,
    },
    /// Remove a channel.
    RemoveChannel { id: ChannelId },
    /// Insert or replace a user.
    UpsertUser {
        id: UserId,
        user: M::User,
        ttl: Option<Duration>,
        capacity: Option<usize>,
    },
    /// Remove a user.
    RemoveUser { id: UserId },
    /// Insert or replace a message in its channel.
    UpsertMessage {
        id: MessageId,
        channel_id: ChannelId,
        message: M::Message,
        ttl: Option<Duration>,
        capacity: Option<usize>,
        per_channel_capacity: Option<usize>,
    },
    /// Remove a message.
    RemoveMessage { id: MessageId },
    /// Set gateway availability for a guild without removing its cached data.
    SetGuildAvailability {
        id: GuildId,
        availability: GuildAvailability,
    },
    /// Associate a guild with the gateway shard that supplied its state.
    SetGuildShard { id: GuildId, shard: u32 },
}

/// The previous value associated with one committed mutation.
pub enum MutationOutcome<M: CacheModels> {
    /// Previous guild value, if one existed.
    Guild(Option<Arc<M::Guild>>),
    /// Previous channel value, if one existed.
    Channel(Option<Arc<M::Channel>>),
    /// Previous user value, if one existed.
    User(Option<Arc<M::User>>),
    /// Previous message value, if one existed.
    Message(Option<Arc<M::Message>>),
    /// Previous guild availability, if one was recorded.
    GuildAvailability(Option<GuildAvailability>),
    /// Previous shard number associated with a guild, if one was recorded.
    GuildShard(Option<u32>),
}

/// Previous values returned by a backend commit, in mutation order.
pub struct CommitOutcome<M: CacheModels> {
    mutations: Vec<MutationOutcome<M>>,
}

impl<M: CacheModels> CommitOutcome<M> {
    /// Creates an outcome from per-mutation results in mutation order.
    pub fn new(mutations: Vec<MutationOutcome<M>>) -> Self {
        Self { mutations }
    }

    /// Returns one typed result for each mutation, in mutation order.
    pub fn mutations(&self) -> &[MutationOutcome<M>] {
        &self.mutations
    }

    /// Consumes the outcome and returns its per-mutation results.
    pub fn into_mutations(self) -> Vec<MutationOutcome<M>> {
        self.mutations
    }
}
