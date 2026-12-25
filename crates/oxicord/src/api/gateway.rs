use super::Api;
use oxicord_api_types::v10::{
    gateway::{ApiGatewayBotInfo, ApiGatewayInfo},
    routes::Route,
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Get gateway bot.
    ///
    /// `GET /gateway/bot`
    ///
    /// See: <https://docs.discord.com/developers/events/gateway#get-gateway-bot>
    pub async fn get_bot_gateway(&self) -> Result<ApiGatewayBotInfo, RestError> {
        self.rest.request().get(Route::GetBotGateway).send().await
    }

    /// Get gateway.
    ///
    /// `GET /gateway`
    ///
    /// See: <https://docs.discord.com/developers/events/gateway#get-gateway>
    pub async fn get_gateway(&self) -> Result<ApiGatewayInfo, RestError> {
        self.rest.request().get(Route::GetGateway).send().await
    }
}
