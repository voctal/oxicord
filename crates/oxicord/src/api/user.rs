use oxicord_api_types::v10::{
    channel::ApiChannel,
    routes::Route,
    user::{ApiUser, RestCreateDmBody},
};
use oxicord_snowflake::UserId;

use oxicord_cache::{CacheBackend, CacheModels};

use super::{Api, ApiError};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Fetches a user by ID.
    pub async fn get_user(&self, user_id: UserId) -> Result<ApiUser, ApiError<B::Error>> {
        let user: ApiUser = self.rest.get(Route::GetUser { user_id }).await?;
        self.cache
            .users()
            .insert(user.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(user)
    }

    /// Opens a direct message channel with a user.
    pub async fn create_dm(
        &self,
        body: RestCreateDmBody,
    ) -> Result<ApiChannel, ApiError<B::Error>> {
        let channel: ApiChannel = self.rest.post(Route::CreateDm, &body).await?;
        self.cache
            .channels()
            .insert(channel.guild_id, channel.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(channel)
    }
}
