use oxicord_api_types::v10::gateway::{
    GatewayRequestGuildMembers, GatewayRequestSoundboardSounds, GatewayUpdatePresence,
    GatewayUpdateVoiceState,
};

use super::Gateway;
use crate::{Dispatch, GatewayError};

impl Gateway {
    /// Requests guild members and waits for every matching chunk.
    pub async fn request_guild_members(
        &self,
        request: GatewayRequestGuildMembers,
    ) -> Result<Vec<Dispatch>, GatewayError> {
        self.handle.request_guild_members(request).await
    }

    /// Requests sounds for the specified guilds and waits for their responses.
    pub async fn request_soundboard_sounds(
        &self,
        request: GatewayRequestSoundboardSounds,
    ) -> Result<Vec<Dispatch>, GatewayError> {
        self.handle.request_soundboard_sounds(request).await
    }

    /// Updates the presence on every shard.
    pub async fn update_presence(
        &self,
        presence: GatewayUpdatePresence,
    ) -> Result<(), GatewayError> {
        self.handle.update_presence(presence).await
    }

    /// Updates the voice state on the shard for the guild.
    pub async fn update_voice_state(
        &self,
        update: GatewayUpdateVoiceState,
    ) -> Result<(), GatewayError> {
        self.handle.update_voice_state(update).await
    }
}
