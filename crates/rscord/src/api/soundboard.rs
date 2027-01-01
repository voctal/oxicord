use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    routes::Route,
    soundboard::{
        ApiSoundboardSound, RestCreateGuildSoundboardSoundBody,
        RestListGuildSoundboardSoundsResponse, RestSendSoundboardSoundBody,
        RestUpdateGuildSoundboardSoundBody,
    },
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{ChannelId, GuildId, SoundboardSoundId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// List default soundboard sounds.
    ///
    /// `GET /soundboard-default-sounds`
    ///
    /// See: <https://docs.discord.com/developers/resources/soundboard#list-default-soundboard-sounds>
    pub fn get_soundboard_default_sounds(
        &self,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiSoundboardSound>, Error = RestError>>
    {
        send(self.rest.request().get(Route::GetSoundboardDefaultSounds))
    }

    /// Send soundboard sound.
    ///
    /// `POST /channels/{channel_id}/send-soundboard-sound`
    ///
    /// See: <https://docs.discord.com/developers/resources/soundboard#send-soundboard-sound>
    pub fn send_soundboard_sound(
        &self,
        channel_id: ChannelId,
        body: RestSendSoundboardSoundBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::SendSoundboardSound { channel_id })
                .json(&body),
        )
    }

    /// List guild soundboard sounds.
    ///
    /// `GET /guilds/{guild_id}/soundboard-sounds`
    ///
    /// See: <https://docs.discord.com/developers/resources/soundboard#list-guild-soundboard-sounds>
    pub fn list_guild_soundboard_sounds(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestListGuildSoundboardSoundsResponse, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListGuildSoundboardSounds { guild_id }),
        )
    }

    /// Get guild soundboard sound.
    ///
    /// `GET /guilds/{guild_id}/soundboard-sounds/{sound_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/soundboard#get-guild-soundboard-sound>
    pub fn get_guild_soundboard_sound(
        &self,
        guild_id: GuildId,
        sound_id: SoundboardSoundId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiSoundboardSound, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetGuildSoundboardSound { guild_id, sound_id }),
        )
    }

    /// Create guild soundboard sound.
    ///
    /// `POST /guilds/{guild_id}/soundboard-sounds`
    ///
    /// See: <https://docs.discord.com/developers/resources/soundboard#create-guild-soundboard-sound>
    pub fn create_guild_soundboard_sound(
        &self,
        guild_id: GuildId,
        body: RestCreateGuildSoundboardSoundBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiSoundboardSound, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateGuildSoundboardSound { guild_id })
                .json(&body),
        )
    }

    /// Modify guild soundboard sound.
    ///
    /// `PATCH /guilds/{guild_id}/soundboard-sounds/{sound_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/soundboard#modify-guild-soundboard-sound>
    pub fn update_guild_soundboard_sound(
        &self,
        guild_id: GuildId,
        sound_id: SoundboardSoundId,
        body: RestUpdateGuildSoundboardSoundBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiSoundboardSound, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateGuildSoundboardSound { guild_id, sound_id })
                .json(&body),
        )
    }

    /// Delete guild soundboard sound.
    ///
    /// `DELETE /guilds/{guild_id}/soundboard-sounds/{sound_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/soundboard#delete-guild-soundboard-sound>
    pub fn delete_guild_soundboard_sound(
        &self,
        guild_id: GuildId,
        sound_id: SoundboardSoundId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteGuildSoundboardSound { guild_id, sound_id }),
        )
    }
}
