use oxicord_api_types::v10::{guild::ApiGuild, routes::Route};
use oxicord_snowflake::GuildId;

use oxicord_cache::{CacheBackend, CacheModels};

use super::{Api, ApiError};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Fetches a guild by ID.
    pub async fn get_guild(&self, guild_id: GuildId) -> Result<ApiGuild, ApiError<B::Error>> {
        let guild: ApiGuild = self.rest.get(Route::GetGuild { guild_id }).await?;
        self.cache
            .guilds()
            .insert(guild.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(guild)
    }
}
