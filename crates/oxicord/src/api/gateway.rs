use oxicord_api_types::v10::{gateway::ApiGatewayBotInfo, routes::Route};
use oxicord_rest::RestError;

use super::Api;

impl Api {
    /// Fetches the gateway URL and session-start limits for the authenticated bot.
    pub async fn get_bot_gateway(&self) -> Result<ApiGatewayBotInfo, RestError> {
        self.rest.get(Route::GetBotGateway).await
    }
}
