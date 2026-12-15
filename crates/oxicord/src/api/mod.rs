use std::sync::Arc;

use oxicord_api_types::v10::{
    channel::{ApiMessage, RestCreateMessageBody},
    gateway::ApiGatewayBotInfo,
    routes::Route,
};
use oxicord_rest::{Rest, RestError};
use oxicord_snowflake::ChannelId;

pub struct Api {
    rest: Arc<Rest>,
}

impl Api {
    pub fn new(rest: Arc<Rest>) -> Self {
        Self { rest }
    }

    pub async fn get_bot_gateway(&self) -> Result<ApiGatewayBotInfo, RestError> {
        self.rest.get(Route::GetBotGateway).await
    }

    pub async fn create_message(
        &self,
        channel_id: ChannelId,
        body: RestCreateMessageBody,
    ) -> Result<ApiMessage, RestError> {
        self.rest
            .post(Route::CreateMessage { channel_id }, &body)
            .await
    }
}
