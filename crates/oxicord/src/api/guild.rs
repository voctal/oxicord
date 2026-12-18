use oxicord_api_types::v10::{guild::ApiGuild, routes::Route};
use oxicord_rest::RestError;
use oxicord_snowflake::GuildId;

use super::Api;

impl Api {
    /// Fetches a guild by ID.
    pub async fn get_guild(&self, guild_id: GuildId) -> Result<ApiGuild, RestError> {
        self.rest.get(Route::GetGuild { guild_id }).await
    }
}
