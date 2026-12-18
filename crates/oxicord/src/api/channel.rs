use oxicord_api_types::v10::{
    channel::{ApiChannel, ApiMessage, RestCreateMessageBody},
    routes::Route,
};
use oxicord_rest::RestError;
use oxicord_snowflake::{ChannelId, MessageId};

use super::Api;

impl Api {
    /// Fetches a channel by ID.
    pub async fn get_channel(&self, channel_id: ChannelId) -> Result<ApiChannel, RestError> {
        self.rest.get(Route::GetChannel { channel_id }).await
    }

    /// Sends a message to a channel.
    pub async fn create_message(
        &self,
        channel_id: ChannelId,
        body: RestCreateMessageBody,
    ) -> Result<ApiMessage, RestError> {
        self.rest
            .post(Route::CreateMessage { channel_id }, &body)
            .await
    }

    /// Fetches a message by channel and message ID.
    pub async fn get_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Result<ApiMessage, RestError> {
        self.rest
            .get(Route::GetMessage {
                channel_id,
                message_id,
            })
            .await
    }

    /// Deletes a message from a channel.
    pub async fn delete_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Result<(), RestError> {
        self.rest
            .delete(Route::DeleteMessage {
                channel_id,
                message_id,
            })
            .await
    }
}
