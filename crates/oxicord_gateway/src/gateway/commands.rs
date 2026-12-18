use std::collections::HashSet;

use oxicord_api_types::v10::gateway::{
    GatewayDispatchEvent, GatewayRequestGuildMembers, GatewayRequestSoundboardSounds,
    GatewayUpdatePresence, GatewayUpdateVoiceState,
};
use oxicord_snowflake::GuildId;
use serde::Deserialize;
use tokio::time::{Instant, timeout_at};

use super::{Gateway, RawGatewayItem};
use crate::{Dispatch, GatewayError, RawGatewayEvent, ShardId, ShardSender};

impl Gateway {
    /// Requests guild members and waits for every matching chunk.
    ///
    /// A nonce is added when the request does not already have one, so unrelated
    /// member chunks are not mistaken for this request's response.
    pub async fn request_guild_members(
        &mut self,
        mut request: GatewayRequestGuildMembers,
    ) -> Result<Vec<Dispatch>, GatewayError> {
        self.ensure_started()?;

        // Send the request

        let guild_id = request.guild_id;
        let sender = self
            .shard_for_guild(guild_id)
            .ok_or(GatewayError::ShardNotFound)?
            .sender()
            .clone();
        let nonce = request
            .nonce
            .clone()
            .unwrap_or_else(|| format!("{:016x}", fastrand::u64(..)));
        request.nonce = Some(nonce.clone());
        sender.send(&request).await?;

        // Wait for the response

        let mut chunk_count = None;
        let mut received_chunks = HashSet::new();

        self.wait_for_dispatches("waiting for guild member chunks", |dispatch| {
            if dispatch.kind() != GatewayDispatchEvent::GuildMembersChunk {
                return Ok((false, false));
            }

            let chunk: GuildMembersChunkHeader = dispatch.decode()?;
            if chunk.guild_id != guild_id || chunk.nonce.as_deref() != Some(&nonce) {
                return Ok((false, false));
            }
            if chunk.chunk_count == 0 || chunk.chunk_index >= chunk.chunk_count {
                return Err(GatewayError::Protocol(
                    "invalid guild members chunk indices",
                ));
            }
            if chunk_count.is_some_and(|count| count != chunk.chunk_count) {
                return Err(GatewayError::Protocol(
                    "inconsistent guild members chunk count",
                ));
            }
            chunk_count = Some(chunk.chunk_count);
            received_chunks.insert(chunk.chunk_index);
            Ok((true, received_chunks.len() == chunk.chunk_count as usize))
        })
        .await
    }

    /// Requests sounds for the specified guilds and waits for their responses.
    pub async fn request_soundboard_sounds(
        &mut self,
        request: GatewayRequestSoundboardSounds,
    ) -> Result<Vec<Dispatch>, GatewayError> {
        self.ensure_started()?;

        let mut expected = HashSet::new();
        let mut groups: Vec<(ShardId, ShardSender, Vec<GuildId>)> = Vec::new();
        for guild_id in request.guild_ids {
            if !expected.insert(guild_id) {
                continue;
            }
            let shard = self
                .shard_for_guild(guild_id)
                .ok_or(GatewayError::ShardNotFound)?;
            if let Some((_, _, guild_ids)) = groups.iter_mut().find(|(id, _, _)| *id == shard.id())
            {
                guild_ids.push(guild_id);
            } else {
                groups.push((shard.id(), shard.sender().clone(), vec![guild_id]));
            }
        }

        if expected.is_empty() {
            return Ok(Vec::new());
        }

        for (_, sender, guild_ids) in groups {
            sender
                .send(&GatewayRequestSoundboardSounds { guild_ids })
                .await?;
        }

        self.wait_for_dispatches("waiting for soundboard sounds", |dispatch| {
            if dispatch.kind() != GatewayDispatchEvent::SoundboardSounds {
                return Ok((false, false));
            }

            let response: SoundboardSoundsHeader = dispatch.decode()?;
            let matched = expected.remove(&response.guild_id);
            Ok((matched, expected.is_empty()))
        })
        .await
    }

    /// Updates the presence on every shard.
    pub async fn update_presence(
        &self,
        presence: GatewayUpdatePresence,
    ) -> Result<(), GatewayError> {
        self.ensure_started()?;
        for shard in &self.handles {
            shard.sender().send(&presence).await?;
        }
        Ok(())
    }

    /// Updates the voice state on the shard for the guild.
    pub async fn update_voice_state(
        &self,
        update: GatewayUpdateVoiceState,
    ) -> Result<(), GatewayError> {
        self.ensure_started()?;
        self.shard_for_guild(update.guild_id)
            .ok_or(GatewayError::ShardNotFound)?
            .sender()
            .send(&update)
            .await
    }

    pub(super) async fn wait_for_dispatches<F>(
        &mut self,
        waiting: &'static str,
        mut matches: F,
    ) -> Result<Vec<Dispatch>, GatewayError>
    where
        F: FnMut(&Dispatch) -> Result<(bool, bool), GatewayError>,
    {
        let deadline = Instant::now() + self.request_timeout;
        let mut observed = Vec::new();

        loop {
            let item = if let Some(item) = self.pending.pop_front() {
                item
            } else {
                match timeout_at(deadline, self.rx.recv()).await {
                    Ok(Some(item)) => item,
                    Ok(None) => {
                        self.restore_observed(observed.into_iter().map(|(item, _)| item).collect());
                        return Err(GatewayError::SenderClosed);
                    }
                    Err(_) => {
                        self.restore_observed(observed.into_iter().map(|(item, _)| item).collect());
                        return Err(GatewayError::Timeout(waiting));
                    }
                }
            };

            let response = match &item.1 {
                Ok(RawGatewayEvent::Dispatch(dispatch)) => matches(dispatch),
                _ => Ok((false, false)),
            };
            let (is_match, is_complete) = match response {
                Ok(result) => result,
                Err(error) => {
                    observed.push((item, false));
                    self.restore_observed(observed.into_iter().map(|(item, _)| item).collect());
                    return Err(error);
                }
            };
            observed.push((item, is_match));

            if is_complete {
                let mut responses = Vec::new();
                let mut unrelated = Vec::new();
                for (item, is_match) in observed {
                    if is_match {
                        if let Ok(RawGatewayEvent::Dispatch(dispatch)) = item.1 {
                            responses.push(dispatch);
                        }
                    } else {
                        unrelated.push(item);
                    }
                }
                self.restore_observed(unrelated);
                return Ok(responses);
            }
        }
    }

    fn restore_observed(&mut self, observed: Vec<RawGatewayItem>) {
        for item in observed.into_iter().rev() {
            self.pending.push_front(item);
        }
    }
}

#[derive(Deserialize)]
struct GuildMembersChunkHeader {
    guild_id: GuildId,
    #[serde(default)]
    nonce: Option<String>,
    chunk_index: u32,
    chunk_count: u32,
}

#[derive(Deserialize)]
struct SoundboardSoundsHeader {
    guild_id: GuildId,
}
