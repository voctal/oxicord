use super::{Api, ApiError, Execute, ExecuteCached, PendingRequest, send};
use rscord_api_types::v10::{
    channel::ApiChannel,
    routes::Route,
    user::{
        ApiApplicationRoleConnection, ApiConnection, ApiCurrentUserGuild, ApiUser,
        RestCreateDmBody, RestListMyGuildsQuery, RestUpdateApplicationUserRoleConnectionBody,
        RestUpdateMyUserBody,
    },
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{ApplicationId, GuildId, UserId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Get user.
    ///
    /// `GET /users/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#get-user>
    pub fn get_user(
        &self,
        user_id: UserId,
    ) -> PendingRequest<'_, impl ExecuteCached<'_, Output = ApiUser, Error = ApiError<B::Error>>>
    {
        PendingRequest::new(
            self.rest.request().get(Route::GetUser { user_id }),
            move |request| async move {
                let user: ApiUser = request.send().await?;
                self.cache_user(&user).await?;
                Ok(user)
            },
        )
    }

    /// Create DM.
    ///
    /// `POST /users/@me/channels`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#create-dm>
    pub fn create_dm(
        &self,
        body: RestCreateDmBody,
    ) -> PendingRequest<'_, impl ExecuteCached<'_, Output = ApiChannel, Error = ApiError<B::Error>>>
    {
        PendingRequest::new(
            self.rest.request().post(Route::CreateDm).json(&body),
            move |request| async move {
                let channel: ApiChannel = request.send().await?;
                self.cache_channel(&channel).await?;
                Ok(channel)
            },
        )
    }

    /// Get current user.
    ///
    /// `GET /users/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#get-current-user>
    pub fn get_my_user(
        &self,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiUser, Error = RestError>> {
        send(self.rest.request().get(Route::GetMyUser))
    }

    /// Modify current user.
    ///
    /// `PATCH /users/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#modify-current-user>
    pub fn update_my_user(
        &self,
        body: RestUpdateMyUserBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiUser, Error = RestError>> {
        send(self.rest.request().patch(Route::UpdateMyUser).json(&body))
    }

    /// Get current user guilds.
    ///
    /// `GET /users/@me/guilds`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#get-current-user-guilds>
    pub fn list_my_guilds(
        &self,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiCurrentUserGuild>, Error = RestError>,
        RestListMyGuildsQuery,
    > {
        send(self.rest.request().get(Route::ListMyGuilds)).accept_query()
    }

    /// Get current user connections.
    ///
    /// `GET /users/@me/connections`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#get-current-user-connections>
    pub fn list_my_connections(
        &self,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiConnection>, Error = RestError>> {
        send(self.rest.request().get(Route::ListMyConnections))
    }

    /// Leave guild.
    ///
    /// `DELETE /users/@me/guilds/{guild_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#leave-guild>
    pub fn leave_guild(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::LeaveGuild { guild_id }))
    }

    /// Get current user application role connection. Requires a `Bearer` token.
    ///
    /// `GET /users/@me/applications/{application_id}/role-connection`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#get-current-user-application-role-connection>
    pub fn get_application_user_role_connection(
        &self,
        application_id: ApplicationId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiApplicationRoleConnection, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetApplicationUserRoleConnection { application_id }),
        )
    }

    /// Update current user application role connection. Requires a `Bearer` token.
    ///
    /// `PUT /users/@me/applications/{application_id}/role-connection`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#update-current-user-application-role-connection>
    pub fn update_application_user_role_connection(
        &self,
        application_id: ApplicationId,
        body: RestUpdateApplicationUserRoleConnectionBody,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiApplicationRoleConnection, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .put(Route::UpdateApplicationUserRoleConnection { application_id })
                .json(&body),
        )
    }

    /// Delete current user application role connection. Requires a `Bearer` token.
    /// Not documented by Discord, so it may change at any time.
    ///
    /// `DELETE /users/@me/applications/{application_id}/role-connection`
    pub fn delete_application_user_role_connection(
        &self,
        application_id: ApplicationId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteApplicationUserRoleConnection { application_id }),
        )
    }
}
