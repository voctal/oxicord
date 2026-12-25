use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use oxicord_api_types::v10::gateway::{
    GatewayRequestGuildMembers, GatewayRequestSoundboardSounds, GatewayUpdatePresence,
    GatewayUpdateVoiceState,
};
use oxicord_snowflake::GuildId;
use tokio::{sync::watch, time::timeout};

use super::requests::{RequestKey, RequestKind, Requests};
use crate::{CloseMode, Dispatch, GatewayError, ShardHandle, ShardId, ShardSender};

pub(super) struct Shared {
    pub(super) shards: Arc<[ShardHandle]>,
    pub(super) total_shards: u32,
    pub(super) timeout: Duration,
    pub(super) started: AtomicBool,
    pub(super) shutdown: watch::Sender<Option<CloseMode>>,
    pub(super) requests: Arc<Requests>,
}

/// A cloneable view of a gateway for sending commands and making requests.
///
/// The gateway owner must continue consuming events to avoid filling the event
/// buffer and applying backpressure to the shards.
#[derive(Clone)]
pub struct GatewayHandle(pub(super) Arc<Shared>);

impl GatewayHandle {
    fn ensure_started(&self) -> Result<(), GatewayError> {
        if self.0.started.load(Ordering::Acquire) {
            Ok(())
        } else {
            Err(GatewayError::NotStarted)
        }
    }

    /// Returns handles for the shards owned by this gateway.
    pub fn shards(&self) -> &[ShardHandle] {
        &self.0.shards
    }

    /// Finds a shard by its ID.
    pub fn shard(&self, id: ShardId) -> Option<&ShardHandle> {
        self.shards().iter().find(|shard| shard.id() == id)
    }

    /// Finds the shard responsible for a guild, if this gateway runs it.
    pub fn shard_for_guild(&self, guild_id: GuildId) -> Option<&ShardHandle> {
        self.shard(ShardId::for_guild(guild_id, self.0.total_shards))
    }

    /// Signals the shards to stop. The gateway owner can await `Gateway::shutdown`
    /// to join the shard tasks.
    pub fn shutdown(&self, mode: CloseMode) -> Result<(), GatewayError> {
        self.ensure_started()?;
        self.stop(mode);
        Ok(())
    }

    pub(super) fn stop(&self, mode: CloseMode) {
        self.0.started.store(false, Ordering::Release);
        self.0.shutdown.send_if_modified(|current| {
            if current.is_some() {
                false
            } else {
                *current = Some(mode);
                true
            }
        });
        self.0.requests.clear();
    }

    /// Sends a presence update to every shard.
    pub async fn update_presence(
        &self,
        presence: GatewayUpdatePresence,
    ) -> Result<(), GatewayError> {
        self.ensure_started()?;
        for shard in self.shards() {
            shard.sender().send(&presence).await?;
        }
        Ok(())
    }

    /// Sends a voice state update to the shard responsible for the guild.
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

    /// Requests all member chunks for a guild. Concurrent requests must use
    /// distinct nonces to run simultaneously. A nonce is generated if absent.
    /// Requests with the same guild and nonce wait for one another.
    pub async fn request_guild_members(
        &self,
        mut request: GatewayRequestGuildMembers,
    ) -> Result<Vec<Dispatch>, GatewayError> {
        let sender = self
            .shard_for_guild(request.guild_id)
            .ok_or(GatewayError::ShardNotFound)?
            .sender()
            .clone();
        let nonce = request
            .nonce
            .get_or_insert_with(|| format!("{:016x}", fastrand::u64(..)))
            .clone();
        timeout(self.0.timeout, async {
            // Hold the gate until the response arrives or this future is dropped.
            let _gates = self
                .0
                .requests
                .lock_keys(vec![RequestKey::Members(request.guild_id, nonce.clone())])
                .await;

            let (_registration, reply) = self.0.requests.register(
                &self.0.started,
                RequestKind::Members {
                    guild: request.guild_id,
                    nonce,
                    chunks: HashSet::new(),
                    count: None,
                },
            )?;

            sender.send(&request).await?;
            reply.await.map_err(|_| GatewayError::SenderClosed)?
        })
        .await
        .map_err(|_| GatewayError::Timeout("waiting for guild member chunks"))?
    }

    /// Requests sounds for the specified guilds. Requests sharing a guild wait
    /// for each other because sound responses have no request nonce.
    pub async fn request_soundboard_sounds(
        &self,
        request: GatewayRequestSoundboardSounds,
    ) -> Result<Vec<Dispatch>, GatewayError> {
        self.ensure_started()?;
        let mut expected = HashSet::new();
        let mut groups: HashMap<ShardId, (ShardSender, Vec<GuildId>)> = HashMap::new();
        for guild in request.guild_ids {
            if !expected.insert(guild) {
                continue;
            }
            let shard = self
                .shard_for_guild(guild)
                .ok_or(GatewayError::ShardNotFound)?;
            groups
                .entry(shard.id())
                .or_insert_with(|| (shard.sender().clone(), Vec::new()))
                .1
                .push(guild);
        }
        if expected.is_empty() {
            return Ok(Vec::new());
        }
        timeout(self.0.timeout, async {
            // Acquire guild gates in a consistent order to avoid deadlocks.
            let mut guilds: Vec<_> = expected.iter().copied().collect();
            guilds.sort_unstable_by_key(|guild| guild.get());

            let _gates = self
                .0
                .requests
                .lock_keys(guilds.into_iter().map(RequestKey::Sounds).collect())
                .await;

            let (_registration, reply) = self.0.requests.register(
                &self.0.started,
                RequestKind::Sounds {
                    remaining: expected,
                },
            )?;

            for (sender, guild_ids) in groups.into_values() {
                sender
                    .send(&GatewayRequestSoundboardSounds { guild_ids })
                    .await?;
            }
            reply.await.map_err(|_| GatewayError::SenderClosed)?
        })
        .await
        .map_err(|_| GatewayError::Timeout("waiting for soundboard sounds"))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GatewayBuilder, gateway::GatewayState};
    use oxicord_api_types::v10::gateway::GatewayIntents;

    #[tokio::test]
    async fn request_completes_without_polling_gateway_events() {
        let mut gateway = GatewayBuilder::new("token", GatewayIntents::empty())
            .build()
            .unwrap();
        let handle = gateway.handle();
        // Simulate the shard runner without opening a network connection.
        handle.0.started.store(true, Ordering::Release);
        let GatewayState::Prepared { commands, .. } = &mut gateway.state else {
            unreachable!()
        };
        let mut request = GatewayRequestGuildMembers::all(GuildId::new(42));
        request.nonce = Some("test".into());
        let respond = async {
            assert!(commands[0].recv().await.is_some());
            let raw = serde_json::value::to_raw_value(&serde_json::json!({
                "guild_id": "42", "nonce": "test", "chunk_index": 0, "chunk_count": 1
            }))
            .unwrap();
            handle
                .0
                .requests
                .dispatch(Dispatch::new("GUILD_MEMBERS_CHUNK", 1, raw));
        };
        let (result, ()) = tokio::join!(handle.request_guild_members(request), respond);
        assert_eq!(result.unwrap().len(), 1);
        handle.shutdown(CloseMode::default()).unwrap();
        assert!(matches!(
            handle.shutdown(CloseMode::default()),
            Err(GatewayError::NotStarted)
        ));
    }

    #[tokio::test]
    async fn requests_require_startup() {
        let gateway = GatewayBuilder::new("token", GatewayIntents::empty())
            .build()
            .unwrap();
        let request = GatewayRequestGuildMembers::all(GuildId::new(42));
        assert!(matches!(
            gateway.handle().request_guild_members(request).await,
            Err(GatewayError::NotStarted)
        ));
    }
}
