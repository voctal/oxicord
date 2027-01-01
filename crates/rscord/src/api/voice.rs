use super::{Api, ApiError, Execute, ExecuteCached, PendingRequest, send};
use rscord_api_types::v10::{
    routes::Route,
    voice::{
        ApiVoiceRegion, ApiVoiceState, RestUpdateSelfVoiceStateBody, RestUpdateVoiceStateBody,
    },
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{GuildId, UserId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// List voice regions.
    ///
    /// `GET /voice/regions`
    ///
    /// See: <https://docs.discord.com/developers/resources/voice#list-voice-regions>
    pub fn list_voice_regions(
        &self,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiVoiceRegion>, Error = RestError>> {
        send(self.rest.request().get(Route::ListVoiceRegions))
    }

    /// Get guild voice regions.
    ///
    /// `GET /guilds/{guild_id}/regions`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-voice-regions>
    pub fn list_guild_voice_regions(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiVoiceRegion>, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::ListGuildVoiceRegions { guild_id }),
        )
    }

    /// Get current user voice state.
    ///
    /// `GET /guilds/{guild_id}/voice-states/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/voice#get-current-user-voice-state>
    pub fn get_self_voice_state(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiVoiceState, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetSelfVoiceState { guild_id }),
        )
    }

    /// Get user voice state.
    ///
    /// `GET /guilds/{guild_id}/voice-states/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/voice#get-user-voice-state>
    pub fn get_voice_state(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> PendingRequest<
        '_,
        impl ExecuteCached<'_, Output = ApiVoiceState, Error = ApiError<B::Error>>,
    > {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::GetVoiceState { guild_id, user_id }),
            move |request| async move {
                let voice_state: ApiVoiceState = request.send().await?;
                self.cache_voice_state(guild_id, user_id, &voice_state)
                    .await?;
                Ok(voice_state)
            },
        )
    }

    /// Modify current user voice state.
    ///
    /// `PATCH /guilds/{guild_id}/voice-states/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/voice#modify-current-user-voice-state>
    pub fn update_self_voice_state(
        &self,
        guild_id: GuildId,
        body: RestUpdateSelfVoiceStateBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateSelfVoiceState { guild_id })
                .json(&body),
        )
    }

    /// Modify user voice state.
    ///
    /// `PATCH /guilds/{guild_id}/voice-states/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/voice#modify-user-voice-state>
    pub fn update_voice_state(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        body: RestUpdateVoiceStateBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateVoiceState { guild_id, user_id })
                .json(&body),
        )
    }
}
