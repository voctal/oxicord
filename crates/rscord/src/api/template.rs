use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    routes::Route,
    template::{ApiGuildTemplate, RestCreateGuildTemplateBody, RestUpdateGuildTemplateBody},
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::GuildId;

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Get guild template.
    ///
    /// `GET /guilds/templates/{code}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-template#get-guild-template>
    pub fn get_guild_template<'a>(
        &'a self,
        code: &str,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiGuildTemplate, Error = RestError> + use<'a, B, M>,
    > {
        send(self.rest.request().get(Route::GetGuildTemplate { code }))
    }

    /// Get guild templates.
    ///
    /// `GET /guilds/{guild_id}/templates`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-template#get-guild-templates>
    pub fn list_guild_templates(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiGuildTemplate>, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .get(Route::ListGuildTemplates { guild_id }),
        )
    }

    /// Create guild template.
    ///
    /// `POST /guilds/{guild_id}/templates`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-template#create-guild-template>
    pub fn create_guild_template(
        &self,
        guild_id: GuildId,
        body: RestCreateGuildTemplateBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildTemplate, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateGuildTemplate { guild_id })
                .json(&body),
        )
    }

    /// Sync guild template.
    ///
    /// `PUT /guilds/{guild_id}/templates/{code}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-template#sync-guild-template>
    pub fn sync_guild_template<'a>(
        &'a self,
        guild_id: GuildId,
        code: &str,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiGuildTemplate, Error = RestError> + use<'a, B, M>,
    > {
        send(
            self.rest
                .request()
                .put(Route::SyncGuildTemplate { guild_id, code }),
        )
    }

    /// Modify guild template.
    ///
    /// `PATCH /guilds/{guild_id}/templates/{code}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-template#modify-guild-template>
    pub fn update_guild_template<'a>(
        &'a self,
        guild_id: GuildId,
        code: &str,
        body: RestUpdateGuildTemplateBody,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiGuildTemplate, Error = RestError> + use<'a, B, M>,
    > {
        send(
            self.rest
                .request()
                .patch(Route::UpdateGuildTemplate { guild_id, code })
                .json(&body),
        )
    }

    /// Delete guild template.
    ///
    /// `DELETE /guilds/{guild_id}/templates/{code}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild-template#delete-guild-template>
    pub fn delete_guild_template<'a>(
        &'a self,
        guild_id: GuildId,
        code: &str,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiGuildTemplate, Error = RestError> + use<'a, B, M>,
    > {
        send(
            self.rest
                .request()
                .delete(Route::DeleteGuildTemplate { guild_id, code }),
        )
    }
}
