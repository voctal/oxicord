use oxicord_api_types::v10::{
    channel::ApiChannel,
    routes::Route,
    user::{ApiUser, RestCreateDmBody},
};
use oxicord_rest::RestError;
use oxicord_snowflake::UserId;

use super::Api;

impl Api {
    /// Fetches a user by ID.
    pub async fn get_user(&self, user_id: UserId) -> Result<ApiUser, RestError> {
        self.rest.get(Route::GetUser { user_id }).await
    }

    /// Opens a direct message channel with a user.
    pub async fn create_dm(&self, body: RestCreateDmBody) -> Result<ApiChannel, RestError> {
        self.rest.post(Route::CreateDm, &body).await
    }
}
