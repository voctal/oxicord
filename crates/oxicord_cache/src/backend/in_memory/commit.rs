use super::*;

impl<M: CacheModels> InMemoryBackend<M> {
    pub(super) fn commit_batch(&self, batch: CacheBatch<M>) -> CommitOutcome<M> {
        // Keep resource updates and their secondary indexes coherent.
        let _state = self
            .state_lock
            .write()
            .unwrap_or_else(|error| error.into_inner());

        let mutations = batch
            .into_mutations()
            .into_iter()
            .map(|mutation| match mutation {
                CacheMutation::UpsertGuild {
                    id,
                    guild,
                    ttl,
                    capacity,
                } => {
                    self.expire_guild_if_due(id, Instant::now());
                    let entry = self.new_entry(guild, ttl);
                    let generation = entry.generation;
                    let inserted_at = entry.inserted_at;
                    let previous = self.guilds.insert(id, entry);
                    self.update_ttl_count(previous.as_ref().and_then(|entry| entry.ttl), ttl);
                    let previous = previous.map(|entry| entry.value);
                    if let Some(ttl) = ttl {
                        self.record_expiry(ExpiryRecord {
                            resource: ExpiringResource::Guild(id),
                            inserted_at,
                            ttl,
                            generation,
                        });
                    }
                    if let Some(capacity) = capacity {
                        self.record_guild_insertion(id, generation);
                        self.evict_guilds_to_capacity(capacity);
                    }
                    MutationOutcome::Guild(previous)
                }
                CacheMutation::RemoveGuild { id } => {
                    self.expire_guild_if_due(id, Instant::now());
                    let previous = self.remove_cached_guild(id).map(|entry| entry.value);
                    self.guild_availability.remove(&id);
                    self.remove_guild_shard(id);
                    self.remove_guild_channels(id);
                    MutationOutcome::Guild(previous)
                }
                CacheMutation::UpsertChannel {
                    id,
                    guild_id,
                    channel,
                    ttl,
                    capacity,
                } => {
                    self.expire_channel_if_due(id, Instant::now());
                    self.remove_channel_parent(id);
                    let entry = self.new_entry(channel, ttl);
                    let generation = entry.generation;
                    let inserted_at = entry.inserted_at;
                    let previous = self.channels.insert(id, entry);
                    self.update_ttl_count(previous.as_ref().and_then(|entry| entry.ttl), ttl);
                    let previous = previous.map(|entry| entry.value);
                    if let Some(ttl) = ttl {
                        self.record_expiry(ExpiryRecord {
                            resource: ExpiringResource::Channel(id),
                            inserted_at,
                            ttl,
                            generation,
                        });
                    }
                    if let Some(guild_id) = guild_id {
                        self.guild_channels.entry(guild_id).or_default().insert(id);
                        self.channel_guilds.insert(id, guild_id);
                    }
                    if let Some(capacity) = capacity {
                        self.record_channel_insertion(id, generation);
                        self.evict_channels_to_capacity(capacity);
                    }
                    MutationOutcome::Channel(previous)
                }
                CacheMutation::RemoveChannel { id } => {
                    self.expire_channel_if_due(id, Instant::now());
                    self.remove_channel_parent(id);
                    MutationOutcome::Channel(
                        self.remove_cached_channel(id).map(|entry| entry.value),
                    )
                }
                CacheMutation::UpsertUser {
                    id,
                    user,
                    ttl,
                    capacity,
                } => {
                    self.expire_user_if_due(id, Instant::now());
                    let entry = self.new_entry(user, ttl);
                    let generation = entry.generation;
                    let inserted_at = entry.inserted_at;
                    let previous = self.users.insert(id, entry);
                    self.update_ttl_count(previous.as_ref().and_then(|entry| entry.ttl), ttl);
                    let previous = previous.map(|entry| entry.value);
                    if let Some(ttl) = ttl {
                        self.record_expiry(ExpiryRecord {
                            resource: ExpiringResource::User(id),
                            inserted_at,
                            ttl,
                            generation,
                        });
                    }
                    if let Some(capacity) = capacity {
                        self.record_user_insertion(id, generation);
                        self.evict_users_to_capacity(capacity);
                    }
                    MutationOutcome::User(previous)
                }
                CacheMutation::RemoveUser { id } => {
                    self.expire_user_if_due(id, Instant::now());
                    MutationOutcome::User(self.remove_cached_user(id).map(|entry| entry.value))
                }
                CacheMutation::UpsertMessage {
                    id,
                    channel_id,
                    message,
                    ttl,
                    capacity,
                    per_channel_capacity,
                } => {
                    self.expire_message_if_due(id, Instant::now());
                    self.remove_message_channel(id);
                    let entry = self.new_entry(message, ttl);
                    let generation = entry.generation;
                    let inserted_at = entry.inserted_at;
                    let previous = self.messages.insert(id, entry);
                    self.update_ttl_count(previous.as_ref().and_then(|entry| entry.ttl), ttl);
                    let previous = previous.map(|entry| entry.value);
                    self.message_channels.insert(id, channel_id);
                    self.channel_messages
                        .entry(channel_id)
                        .or_default()
                        .push_back(id);
                    if let Some(ttl) = ttl {
                        self.record_expiry(ExpiryRecord {
                            resource: ExpiringResource::Message(id),
                            inserted_at,
                            ttl,
                            generation,
                        });
                    }
                    if let Some(capacity) = capacity {
                        self.record_message_insertion(id, generation);
                        self.evict_messages_to_capacity(capacity);
                    }
                    if let Some(capacity) = per_channel_capacity {
                        self.evict_channel_messages_to_capacity(channel_id, capacity);
                    }
                    MutationOutcome::Message(previous)
                }
                CacheMutation::RemoveMessage { id } => {
                    self.expire_message_if_due(id, Instant::now());
                    MutationOutcome::Message(
                        self.remove_cached_message(id).map(|entry| entry.value),
                    )
                }
                CacheMutation::SetGuildAvailability { id, availability } => {
                    MutationOutcome::GuildAvailability(
                        self.guild_availability.insert(id, availability),
                    )
                }
                CacheMutation::SetGuildShard { id, shard } => {
                    MutationOutcome::GuildShard(self.set_guild_shard(id, shard))
                }
            })
            .collect();

        CommitOutcome::new(mutations)
    }
}
