use super::{Api, ApiError, PendingRequest};
use oxicord_api_types::v10::{
    channel::ApiChannel,
    routes::Route,
    user::{
        ApiConnection, ApiCurrentUserGuild, ApiUser, RestCreateDmBody, RestListMyGuildsQuery,
        RestUpdateMyUserBody,
    },
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;
use oxicord_snowflake::{GuildId, UserId};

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
    pub async fn get_user(&self, user_id: UserId) -> Result<ApiUser, ApiError<B::Error>> {
        let user: ApiUser = self
            .rest
            .request()
            .get(Route::GetUser { user_id })
            .send()
            .await?;
        self.cache
            .users()
            .insert(user.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(user)
    }

    /// Create DM.
    ///
    /// `POST /users/@me/channels`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#create-dm>
    pub async fn create_dm(
        &self,
        body: RestCreateDmBody,
    ) -> Result<ApiChannel, ApiError<B::Error>> {
        let channel: ApiChannel = self
            .rest
            .request()
            .post(Route::CreateDm)
            .json(&body)
            .send()
            .await?;
        self.cache
            .channels()
            .insert(channel.guild_id, channel.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(channel)
    }

    /// Get current user.
    ///
    /// `GET /users/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#get-current-user>
    pub async fn get_my_user(&self) -> Result<ApiUser, RestError> {
        self.rest.request().get(Route::GetMyUser).send().await
    }

    /// Modify current user.
    ///
    /// `PATCH /users/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#modify-current-user>
    pub async fn update_my_user(&self, body: RestUpdateMyUserBody) -> Result<ApiUser, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateMyUser)
            .json(&body)
            .send()
            .await
    }

    /// Get current user guilds.
    ///
    /// `GET /users/@me/guilds`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#get-current-user-guilds>
    pub fn list_my_guilds(
        &self,
    ) -> PendingRequest<'_, RestListMyGuildsQuery, Vec<ApiCurrentUserGuild>> {
        PendingRequest::new(self.rest.request().get(Route::ListMyGuilds))
    }

    /// Get current user connections.
    ///
    /// `GET /users/@me/connections`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#get-current-user-connections>
    pub async fn list_my_connections(&self) -> Result<Vec<ApiConnection>, RestError> {
        self.rest
            .request()
            .get(Route::ListMyConnections)
            .send()
            .await
    }

    /// Leave guild.
    ///
    /// `DELETE /users/@me/guilds/{guild_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#leave-guild>
    pub async fn leave_guild(&self, guild_id: GuildId) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::LeaveGuild { guild_id })
            .send()
            .await
    }
}
