use super::*;

impl<B, M> Cache<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Applies a supported guild or channel gateway dispatch to this cache.
    ///
    /// Returns `true` when the dispatch was handled. Unsupported event kinds
    /// are ignored and return `false`.
    pub async fn apply_gateway_dispatch(
        &self,
        dispatch: &GatewayDispatch,
    ) -> Result<bool, GatewayApplyError<B::Error>> {
        self.apply_gateway_dispatch_from_optional_shard(dispatch, None)
            .await
    }

    /// Applies a gateway dispatch and records its source shard for guild events.
    ///
    /// Call [`Cache::invalidate_shard`](crate::Cache::invalidate_shard) when
    /// that shard cannot resume its session.
    pub async fn apply_gateway_dispatch_from_shard(
        &self,
        shard: u32,
        dispatch: &GatewayDispatch,
    ) -> Result<bool, GatewayApplyError<B::Error>> {
        self.apply_gateway_dispatch_from_optional_shard(dispatch, Some(shard))
            .await
    }

    async fn apply_gateway_dispatch_from_optional_shard(
        &self,
        dispatch: &GatewayDispatch,
        shard: Option<u32>,
    ) -> Result<bool, GatewayApplyError<B::Error>> {
        let mut batch = CacheBatch::new();
        match dispatch.data() {
            GatewayDispatchData::GuildCreate(event) => {
                append_guild_create(&mut batch, event, shard);
            }
            GatewayDispatchData::MessageCreate(event) => {
                append_message_create(&mut batch, event.message.clone());
            }
            GatewayDispatchData::Raw(raw) => {
                return self
                    .apply_gateway_event_with_shard(raw.kind(), raw.raw().get(), shard)
                    .await;
            }
            _ => return Ok(false),
        }

        self.commit(batch)
            .await
            .map_err(GatewayApplyError::Backend)?;
        Ok(true)
    }

    /// Applies a gateway event payload by event kind.
    ///
    /// This is useful for integrations that decode gateway frames themselves.
    /// Returns `true` when the event kind is supported.
    pub async fn apply_gateway_event(
        &self,
        kind: GatewayDispatchEvent,
        payload: &str,
    ) -> Result<bool, GatewayApplyError<B::Error>> {
        self.apply_gateway_event_with_shard(kind, payload, None)
            .await
    }

    /// Applies a gateway event payload and associates guild data with its shard.
    pub async fn apply_gateway_event_from_shard(
        &self,
        shard: u32,
        kind: GatewayDispatchEvent,
        payload: &str,
    ) -> Result<bool, GatewayApplyError<B::Error>> {
        self.apply_gateway_event_with_shard(kind, payload, Some(shard))
            .await
    }

    async fn apply_gateway_event_with_shard(
        &self,
        kind: GatewayDispatchEvent,
        payload: &str,
        shard: Option<u32>,
    ) -> Result<bool, GatewayApplyError<B::Error>> {
        let mut batch = CacheBatch::new();
        match kind {
            GatewayDispatchEvent::GuildCreate => {
                let event: GatewayGuildCreate = serde_json::from_str(payload)?;
                append_guild_create(&mut batch, &event, shard);
            }
            GatewayDispatchEvent::GuildUpdate => {
                let guild: ApiGuild = serde_json::from_str(payload)?;
                let id = guild.id;
                batch
                    .upsert_guild(guild.into())
                    .set_guild_availability(id, GuildAvailability::Available);
                if let Some(shard) = shard {
                    batch.set_guild_shard(id, shard);
                }
            }
            GatewayDispatchEvent::GuildDelete => {
                let event: GuildDeletePayload = serde_json::from_str(payload)?;
                if event.unavailable == Some(true) {
                    batch.set_guild_availability(event.id, GuildAvailability::Unavailable);
                    if let Some(shard) = shard {
                        batch.set_guild_shard(event.id, shard);
                    }
                } else {
                    batch.remove_guild(event.id);
                }
            }
            GatewayDispatchEvent::ChannelCreate | GatewayDispatchEvent::ChannelUpdate => {
                let channel: ApiChannel = serde_json::from_str(payload)?;
                let guild_id = channel.guild_id;
                batch.upsert_channel(guild_id, channel.into());
                if let (Some(shard), Some(guild_id)) = (shard, guild_id) {
                    batch.set_guild_shard(guild_id, shard);
                }
            }
            GatewayDispatchEvent::ChannelDelete => {
                let event: ChannelDeletePayload = serde_json::from_str(payload)?;
                batch.remove_channel(event.id);
            }
            GatewayDispatchEvent::MessageCreate => {
                let message: ApiMessage = serde_json::from_str(payload)?;
                append_message_create(&mut batch, message);
            }
            GatewayDispatchEvent::MessageDelete => {
                let event: MessageDeletePayload = serde_json::from_str(payload)?;
                batch.remove_message(event.id);
            }
            _ => return Ok(false),
        }

        self.commit(batch)
            .await
            .map_err(GatewayApplyError::Backend)?;
        Ok(true)
    }
}

fn append_guild_create<M: CacheModels>(
    batch: &mut CacheBatch<M>,
    event: &GatewayGuildCreate,
    shard: Option<u32>,
) {
    match event {
        GatewayGuildCreate::Available(available) => {
            let guild_id = available.guild.id;
            batch
                .upsert_guild(available.guild.clone().into())
                .set_guild_availability(guild_id, GuildAvailability::Available);
            if let Some(shard) = shard {
                batch.set_guild_shard(guild_id, shard);
            }
            for channel in available.channels.iter().chain(available.threads.iter()) {
                batch.upsert_channel(
                    Some(channel.guild_id.unwrap_or(guild_id)),
                    channel.clone().into(),
                );
            }
        }

        GatewayGuildCreate::Unavailable(ApiUnavailableGuild { id, .. }) => {
            batch.set_guild_availability(*id, GuildAvailability::Unavailable);
            if let Some(shard) = shard {
                batch.set_guild_shard(*id, shard);
            }
        }
    }
}

fn append_message_create<M: CacheModels>(batch: &mut CacheBatch<M>, message: ApiMessage) {
    let channel_id = message.channel_id;
    batch.upsert_message(channel_id, message.into());
}
