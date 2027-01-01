use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    gateway::{ApiGatewayBotInfo, ApiGatewayInfo},
    routes::Route,
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;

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
    pub fn get_bot_gateway(
        &self,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGatewayBotInfo, Error = RestError>> {
        send(self.rest.request().get(Route::GetBotGateway))
    }

    /// Get gateway.
    ///
    /// `GET /gateway`
    ///
    /// See: <https://docs.discord.com/developers/events/gateway#get-gateway>
    pub fn get_gateway(
        &self,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGatewayInfo, Error = RestError>> {
        send(self.rest.request().get(Route::GetGateway))
    }
}
