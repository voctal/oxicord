use super::*;

impl<M: CacheModels> InMemoryBackend<M> {
    pub(super) fn new_entry<T>(&self, value: T, ttl: Option<Duration>) -> CacheEntry<T> {
        let generation = self.next_generation.fetch_add(1, Ordering::Relaxed);
        CacheEntry::new(value, ttl, generation)
    }

    pub(super) fn record_expiry(&self, record: ExpiryRecord) {
        let mut queue = self
            .expiry_queue
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        queue.push_back(record);

        self.compact_expiry_queue(&mut queue);
    }

    pub(super) fn compact_expiry_queue_if_needed(&self) {
        let mut queue = self
            .expiry_queue
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        self.compact_expiry_queue(&mut queue);
    }

    pub(super) fn compact_expiry_queue(&self, queue: &mut VecDeque<ExpiryRecord>) {
        let queue_limit = self
            .active_ttl_entries
            .load(Ordering::Relaxed)
            .saturating_mul(2)
            .saturating_add(32);
        if queue.len() > queue_limit {
            queue.retain(|record| match record.resource {
                ExpiringResource::Guild(id) => self
                    .guilds
                    .get(&id)
                    .is_some_and(|entry| entry.generation == record.generation),
                ExpiringResource::Channel(id) => self
                    .channels
                    .get(&id)
                    .is_some_and(|entry| entry.generation == record.generation),
                ExpiringResource::User(id) => self
                    .users
                    .get(&id)
                    .is_some_and(|entry| entry.generation == record.generation),
                ExpiringResource::Message(id) => self
                    .messages
                    .get(&id)
                    .is_some_and(|entry| entry.generation == record.generation),
            });
        }
    }

    pub(super) fn update_ttl_count(&self, previous: Option<Duration>, next: Option<Duration>) {
        match (previous.is_some(), next.is_some()) {
            (false, true) => {
                self.active_ttl_entries.fetch_add(1, Ordering::Relaxed);
            }
            (true, false) => {
                self.active_ttl_entries.fetch_sub(1, Ordering::Relaxed);
                self.compact_expiry_queue_if_needed();
            }
            _ => {}
        }
    }

    pub(super) fn remove_cached_guild(&self, id: GuildId) -> Option<CacheEntry<M::Guild>> {
        let (_, entry) = self.guilds.remove(&id)?;
        if entry.ttl.is_some() {
            self.active_ttl_entries.fetch_sub(1, Ordering::Relaxed);
            self.compact_expiry_queue_if_needed();
        }
        Some(entry)
    }

    pub(super) fn remove_cached_channel(&self, id: ChannelId) -> Option<CacheEntry<M::Channel>> {
        let (_, entry) = self.channels.remove(&id)?;
        if entry.ttl.is_some() {
            self.active_ttl_entries.fetch_sub(1, Ordering::Relaxed);
            self.compact_expiry_queue_if_needed();
        }
        self.remove_channel_messages(id);
        Some(entry)
    }

    pub(super) fn remove_cached_user(&self, id: UserId) -> Option<CacheEntry<M::User>> {
        let (_, entry) = self.users.remove(&id)?;
        if entry.ttl.is_some() {
            self.active_ttl_entries.fetch_sub(1, Ordering::Relaxed);
            self.compact_expiry_queue_if_needed();
        }
        Some(entry)
    }

    pub(super) fn remove_cached_message(&self, id: MessageId) -> Option<CacheEntry<M::Message>> {
        let (_, entry) = self.messages.remove(&id)?;
        if entry.ttl.is_some() {
            self.active_ttl_entries.fetch_sub(1, Ordering::Relaxed);
            self.compact_expiry_queue_if_needed();
        }
        self.remove_message_channel(id);
        Some(entry)
    }

    pub(super) fn remove_message_channel(&self, message_id: MessageId) {
        let Some((_, channel_id)) = self.message_channels.remove(&message_id) else {
            return;
        };
        let mut remove_channel = false;
        if let Some(mut message_ids) = self.channel_messages.get_mut(&channel_id) {
            if let Some(index) = message_ids.iter().position(|id| *id == message_id) {
                message_ids.remove(index);
            }
            remove_channel = message_ids.is_empty();
        }
        if remove_channel {
            self.channel_messages.remove(&channel_id);
        }
    }

    pub(super) fn record_guild_insertion(&self, id: GuildId, generation: u64) {
        let mut insertions = self
            .guild_insertions
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        insertions.push_back((id, generation));
        if insertions.len() > self.guilds.len().saturating_mul(2).saturating_add(32) {
            insertions.retain(|(guild_id, queued_generation)| {
                self.guilds
                    .get(guild_id)
                    .is_some_and(|entry| entry.generation == *queued_generation)
            });
        }
    }

    pub(super) fn record_channel_insertion(&self, id: ChannelId, generation: u64) {
        let mut insertions = self
            .channel_insertions
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        insertions.push_back((id, generation));
        if insertions.len() > self.channels.len().saturating_mul(2).saturating_add(32) {
            insertions.retain(|(channel_id, queued_generation)| {
                self.channels
                    .get(channel_id)
                    .is_some_and(|entry| entry.generation == *queued_generation)
            });
        }
    }

    pub(super) fn record_user_insertion(&self, id: UserId, generation: u64) {
        let mut insertions = self
            .user_insertions
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        insertions.push_back((id, generation));
        if insertions.len() > self.users.len().saturating_mul(2).saturating_add(32) {
            insertions.retain(|(user_id, queued_generation)| {
                self.users
                    .get(user_id)
                    .is_some_and(|entry| entry.generation == *queued_generation)
            });
        }
    }

    pub(super) fn record_message_insertion(&self, id: MessageId, generation: u64) {
        let mut insertions = self
            .message_insertions
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        insertions.push_back((id, generation));
        if insertions.len() > self.messages.len().saturating_mul(2).saturating_add(32) {
            insertions.retain(|(message_id, queued_generation)| {
                self.messages
                    .get(message_id)
                    .is_some_and(|entry| entry.generation == *queued_generation)
            });
        }
    }

    pub(super) fn evict_guilds_to_capacity(&self, capacity: usize) {
        while self.guilds.len() > capacity {
            let insertion = self
                .guild_insertions
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .pop_front();
            let Some((id, generation)) = insertion else {
                break;
            };
            let is_current = self
                .guilds
                .get(&id)
                .is_some_and(|entry| entry.generation == generation);
            if is_current {
                self.remove_cached_guild(id);
                self.guild_availability.remove(&id);
                self.remove_guild_shard(id);
                self.remove_guild_channels(id);
            }
        }
    }

    pub(super) fn evict_channels_to_capacity(&self, capacity: usize) {
        while self.channels.len() > capacity {
            let insertion = self
                .channel_insertions
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .pop_front();
            let Some((id, generation)) = insertion else {
                break;
            };
            let is_current = self
                .channels
                .get(&id)
                .is_some_and(|entry| entry.generation == generation);
            if is_current {
                self.remove_cached_channel(id);
                self.remove_channel_parent(id);
            }
        }
    }

    pub(super) fn evict_users_to_capacity(&self, capacity: usize) {
        while self.users.len() > capacity {
            let insertion = self
                .user_insertions
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .pop_front();
            let Some((id, generation)) = insertion else {
                break;
            };
            if self
                .users
                .get(&id)
                .is_some_and(|entry| entry.generation == generation)
            {
                self.remove_cached_user(id);
            }
        }
    }

    pub(super) fn evict_messages_to_capacity(&self, capacity: usize) {
        while self.messages.len() > capacity {
            let insertion = self
                .message_insertions
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .pop_front();
            let Some((id, generation)) = insertion else {
                break;
            };
            if self
                .messages
                .get(&id)
                .is_some_and(|entry| entry.generation == generation)
            {
                self.remove_cached_message(id);
            }
        }
    }

    pub(super) fn evict_channel_messages_to_capacity(
        &self,
        channel_id: ChannelId,
        capacity: usize,
    ) {
        loop {
            let oldest = self
                .channel_messages
                .get(&channel_id)
                .and_then(|message_ids| {
                    if message_ids.len() > capacity {
                        message_ids.front().copied()
                    } else {
                        None
                    }
                });
            let Some(message_id) = oldest else {
                break;
            };
            self.remove_cached_message(message_id);
        }
    }

    pub(super) fn expire_guild_if_due(&self, id: GuildId, now: Instant) -> bool {
        let expired = self
            .guilds
            .get(&id)
            .is_some_and(|entry| entry.is_expired(now));
        if expired {
            self.remove_cached_guild(id);
            self.guild_availability.remove(&id);
            self.remove_guild_shard(id);
            self.remove_guild_channels(id);
        }
        expired
    }

    pub(super) fn expire_channel_if_due(&self, id: ChannelId, now: Instant) -> bool {
        let expired = self
            .channels
            .get(&id)
            .is_some_and(|entry| entry.is_expired(now));
        if expired {
            self.remove_cached_channel(id);
            self.remove_channel_parent(id);
            self.remove_channel_messages(id);
        }
        expired
    }

    pub(super) fn expire_user_if_due(&self, id: UserId, now: Instant) -> bool {
        let expired = self
            .users
            .get(&id)
            .is_some_and(|entry| entry.is_expired(now));
        if expired {
            self.remove_cached_user(id);
        }
        expired
    }

    pub(super) fn expire_message_if_due(&self, id: MessageId, now: Instant) -> bool {
        let expired = self
            .messages
            .get(&id)
            .is_some_and(|entry| entry.is_expired(now));
        if expired {
            self.remove_cached_message(id);
        }
        expired
    }

    pub(super) fn sweep_expired_batch(&self, limit: usize) -> usize {
        let _state = self
            .state_lock
            .write()
            .unwrap_or_else(|error| error.into_inner());
        let now = Instant::now();
        let mut removed = 0;
        let mut examined = 0;

        while examined < limit {
            let record = self
                .expiry_queue
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .pop_front();
            let Some(record) = record else {
                break;
            };
            examined += 1;
            let is_current = match record.resource {
                ExpiringResource::Guild(id) => self
                    .guilds
                    .get(&id)
                    .is_some_and(|entry| entry.generation == record.generation),
                ExpiringResource::Channel(id) => self
                    .channels
                    .get(&id)
                    .is_some_and(|entry| entry.generation == record.generation),
                ExpiringResource::User(id) => self
                    .users
                    .get(&id)
                    .is_some_and(|entry| entry.generation == record.generation),
                ExpiringResource::Message(id) => self
                    .messages
                    .get(&id)
                    .is_some_and(|entry| entry.generation == record.generation),
            };
            if !is_current {
                continue;
            }
            if !record.is_expired(now) {
                self.expiry_queue
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .push_back(record);

                continue;
            }

            match record.resource {
                ExpiringResource::Guild(id) => {
                    if self.expire_guild_if_due(id, now) {
                        removed += 1;
                    }
                }
                ExpiringResource::Channel(id) => {
                    if self.expire_channel_if_due(id, now) {
                        removed += 1;
                    }
                }
                ExpiringResource::User(id) => {
                    if self.expire_user_if_due(id, now) {
                        removed += 1;
                    }
                }
                ExpiringResource::Message(id) => {
                    if self.expire_message_if_due(id, now) {
                        removed += 1;
                    }
                }
            }
        }

        removed
    }

    pub(super) fn stats_snapshot(&self) -> CacheStats {
        let _state = self
            .state_lock
            .read()
            .unwrap_or_else(|error| error.into_inner());
        CacheStats {
            guilds: self.guilds.len(),
            channels: self.channels.len(),
            users: self.users.len(),
            messages: self.messages.len(),
            guilds_with_channels: self.guild_channels.len(),
            channel_guild_links: self
                .guild_channels
                .iter()
                .map(|channels| channels.len())
                .sum(),
            pending_expiry_records: self
                .expiry_queue
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .len(),
            pending_guild_evictions: self
                .guild_insertions
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .len(),
            pending_channel_evictions: self
                .channel_insertions
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .len(),
            pending_user_evictions: self
                .user_insertions
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .len(),
            pending_message_evictions: self
                .message_insertions
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .len(),
            shard_tracked_guilds: self.guild_shards.len(),
            ttl_entries: self.active_ttl_entries.load(Ordering::Relaxed),
        }
    }

    pub(super) fn set_guild_shard(&self, guild_id: GuildId, shard: u32) -> Option<u32> {
        let previous = self.guild_shards.get(&guild_id).map(|shard| *shard);
        if previous == Some(shard) {
            return previous;
        }
        self.remove_guild_shard(guild_id);
        self.guild_shards.insert(guild_id, shard);
        self.shard_guilds.entry(shard).or_default().insert(guild_id);
        previous
    }

    pub(super) fn remove_guild_shard(&self, guild_id: GuildId) -> Option<u32> {
        let (_, shard) = self.guild_shards.remove(&guild_id)?;
        let mut remove_shard = false;
        if let Some(guilds) = self.shard_guilds.get(&shard) {
            guilds.remove(&guild_id);
            remove_shard = guilds.is_empty();
        }
        if remove_shard {
            self.shard_guilds.remove(&shard);
        }
        Some(shard)
    }

    pub(super) fn invalidate_shard_guilds(&self, shard: u32) -> usize {
        let _state = self
            .state_lock
            .write()
            .unwrap_or_else(|error| error.into_inner());
        let Some((_, guilds)) = self.shard_guilds.remove(&shard) else {
            return 0;
        };
        let guild_ids: Vec<GuildId> = guilds.into_iter().collect();
        for guild_id in &guild_ids {
            self.guild_shards.remove(guild_id);
            self.remove_cached_guild(*guild_id);
            self.guild_availability.remove(guild_id);
            self.remove_guild_channels(*guild_id);
        }
        guild_ids.len()
    }

    pub(super) fn get_guild_value(&self, id: GuildId) -> Option<Arc<M::Guild>> {
        let now = Instant::now();
        {
            let _state = self
                .state_lock
                .read()
                .unwrap_or_else(|error| error.into_inner());
            match self.guilds.get(&id) {
                Some(entry) if !entry.is_expired(now) => return Some(Arc::clone(&entry.value)),
                None => return None,
                _ => {}
            }
        }

        let _state = self
            .state_lock
            .write()
            .unwrap_or_else(|error| error.into_inner());
        self.expire_guild_if_due(id, now);
        self.guilds.get(&id).map(|entry| Arc::clone(&entry.value))
    }

    pub(super) fn get_guild_availability_value(&self, id: GuildId) -> Option<GuildAvailability> {
        let now = Instant::now();
        {
            let _state = self
                .state_lock
                .read()
                .unwrap_or_else(|error| error.into_inner());
            if !self
                .guilds
                .get(&id)
                .is_some_and(|entry| entry.is_expired(now))
            {
                return self
                    .guild_availability
                    .get(&id)
                    .map(|availability| *availability);
            }
        }

        let _state = self
            .state_lock
            .write()
            .unwrap_or_else(|error| error.into_inner());
        self.expire_guild_if_due(id, now);
        self.guild_availability
            .get(&id)
            .map(|availability| *availability)
    }

    pub(super) fn get_channel_value(&self, id: ChannelId) -> Option<Arc<M::Channel>> {
        let now = Instant::now();
        {
            let _state = self
                .state_lock
                .read()
                .unwrap_or_else(|error| error.into_inner());
            match self.channels.get(&id) {
                Some(entry) if !entry.is_expired(now) => return Some(Arc::clone(&entry.value)),
                None => return None,
                _ => {}
            }
        }

        let _state = self
            .state_lock
            .write()
            .unwrap_or_else(|error| error.into_inner());
        self.expire_channel_if_due(id, now);
        self.channels.get(&id).map(|entry| Arc::clone(&entry.value))
    }

    pub(super) fn get_user_value(&self, id: UserId) -> Option<Arc<M::User>> {
        let now = Instant::now();
        {
            let _state = self
                .state_lock
                .read()
                .unwrap_or_else(|error| error.into_inner());
            match self.users.get(&id) {
                Some(entry) if !entry.is_expired(now) => return Some(Arc::clone(&entry.value)),
                None => return None,
                _ => {}
            }
        }

        let _state = self
            .state_lock
            .write()
            .unwrap_or_else(|error| error.into_inner());
        self.expire_user_if_due(id, now);
        self.users.get(&id).map(|entry| Arc::clone(&entry.value))
    }

    pub(super) fn get_message_value(&self, id: MessageId) -> Option<Arc<M::Message>> {
        let now = Instant::now();
        {
            let _state = self
                .state_lock
                .read()
                .unwrap_or_else(|error| error.into_inner());
            match self.messages.get(&id) {
                Some(entry) if !entry.is_expired(now) => return Some(Arc::clone(&entry.value)),
                None => return None,
                _ => {}
            }
        }

        let _state = self
            .state_lock
            .write()
            .unwrap_or_else(|error| error.into_inner());
        self.expire_message_if_due(id, now);
        self.messages.get(&id).map(|entry| Arc::clone(&entry.value))
    }

    pub(super) fn get_channel_message_values(&self, channel_id: ChannelId) -> Vec<Arc<M::Message>> {
        let now = Instant::now();
        let message_ids = {
            let _state = self
                .state_lock
                .read()
                .unwrap_or_else(|error| error.into_inner());
            let message_ids: Vec<MessageId> = self
                .channel_messages
                .get(&channel_id)
                .map(|messages| messages.iter().copied().collect())
                .unwrap_or_default();
            if !message_ids.iter().any(|id| {
                self.messages
                    .get(id)
                    .is_some_and(|entry| entry.is_expired(now))
            }) {
                return message_ids
                    .iter()
                    .filter_map(|id| self.messages.get(id).map(|entry| Arc::clone(&entry.value)))
                    .collect();
            }
            message_ids
        };

        let _state = self
            .state_lock
            .write()
            .unwrap_or_else(|error| error.into_inner());
        for id in message_ids {
            self.expire_message_if_due(id, now);
        }
        self.channel_messages
            .get(&channel_id)
            .map(|messages| {
                messages
                    .iter()
                    .filter_map(|id| self.messages.get(id).map(|entry| Arc::clone(&entry.value)))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(super) fn get_guild_channel_ids(&self, guild_id: GuildId) -> Vec<ChannelId> {
        let now = Instant::now();
        let (channel_ids, has_expired_guild, has_expired_channel) = {
            let _state = self
                .state_lock
                .read()
                .unwrap_or_else(|error| error.into_inner());
            let has_expired_guild = self
                .guilds
                .get(&guild_id)
                .is_some_and(|guild| guild.is_expired(now));
            let channel_ids: Vec<ChannelId> = self
                .guild_channels
                .get(&guild_id)
                .map(|channels| channels.iter().map(|channel_id| *channel_id).collect())
                .unwrap_or_default();
            let has_expired_channel = channel_ids.iter().any(|channel_id| {
                self.channels
                    .get(channel_id)
                    .is_some_and(|channel| channel.is_expired(now))
            });
            (channel_ids, has_expired_guild, has_expired_channel)
        };
        if !has_expired_guild && !has_expired_channel {
            return channel_ids;
        }

        let _state = self
            .state_lock
            .write()
            .unwrap_or_else(|error| error.into_inner());
        self.expire_guild_if_due(guild_id, now);
        let current_ids: Vec<ChannelId> = self
            .guild_channels
            .get(&guild_id)
            .map(|channels| channels.iter().map(|channel_id| *channel_id).collect())
            .unwrap_or_default();
        for channel_id in current_ids {
            self.expire_channel_if_due(channel_id, now);
        }
        self.guild_channels
            .get(&guild_id)
            .map(|channels| channels.iter().map(|channel_id| *channel_id).collect())
            .unwrap_or_default()
    }

    pub(super) fn remove_channel_parent(&self, channel_id: ChannelId) {
        if let Some((_, guild_id)) = self.channel_guilds.remove(&channel_id) {
            let mut remove_parent = false;
            if let Some(channels) = self.guild_channels.get(&guild_id) {
                channels.remove(&channel_id);
                remove_parent = channels.is_empty();
            }
            if remove_parent {
                self.guild_channels.remove(&guild_id);
            }
        }
    }

    pub(super) fn remove_channel_messages(&self, channel_id: ChannelId) {
        if let Some((_, message_ids)) = self.channel_messages.remove(&channel_id) {
            for message_id in message_ids {
                self.message_channels.remove(&message_id);
                self.remove_cached_message(message_id);
            }
        }
    }

    pub(super) fn remove_guild_channels(&self, guild_id: GuildId) {
        if let Some((_, channel_ids)) = self.guild_channels.remove(&guild_id) {
            for channel_id in channel_ids.into_iter() {
                self.remove_cached_channel(channel_id);
                self.channel_guilds.remove(&channel_id);
            }
        }
    }
}
