use oxicord_api_types::v10::{gateway::ApiGatewayBotInfo, routes::Route};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;

use super::Api;

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Fetches the gateway URL and session-start limits for the authenticated bot.
    pub async fn get_bot_gateway(&self) -> Result<ApiGatewayBotInfo, RestError> {
        self.rest.request().get(Route::GetBotGateway).send().await
    }
}
