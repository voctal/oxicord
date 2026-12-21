use oxicord_api_types::v10::{
    channel::{ApiChannel, ApiMessage, RestCreateMessageBody},
    routes::Route,
};
use oxicord_rest::MultipartForm;
use oxicord_snowflake::{ChannelId, MessageId};

use oxicord_cache::{CacheBackend, CacheModels};

use super::{Api, ApiError};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Fetches a channel by ID.
    pub async fn get_channel(
        &self,
        channel_id: ChannelId,
    ) -> Result<ApiChannel, ApiError<B::Error>> {
        let channel: ApiChannel = self
            .rest
            .request()
            .get(Route::GetChannel { channel_id })
            .send()
            .await?;
        self.cache
            .channels()
            .insert(channel.guild_id, channel.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(channel)
    }

    /// Sends a message to a channel.
    pub async fn create_message(
        &self,
        channel_id: ChannelId,
        body: RestCreateMessageBody,
    ) -> Result<ApiMessage, ApiError<B::Error>> {
        let message: ApiMessage = self
            .rest
            .request()
            .post(Route::CreateMessage { channel_id })
            .json(&body)
            .send()
            .await?;
        self.cache
            .messages()
            .insert(channel_id, message.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(message)
    }

    /// Sends a message with multipart attachments.
    pub async fn create_message_with_files(
        &self,
        channel_id: ChannelId,
        body: RestCreateMessageBody,
        form: MultipartForm,
    ) -> Result<ApiMessage, ApiError<B::Error>> {
        let message: ApiMessage = self
            .rest
            .request()
            .post(Route::CreateMessage { channel_id })
            .json(&body)
            .multipart(form)
            .send()
            .await?;
        self.cache
            .messages()
            .insert(channel_id, message.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(message)
    }

    /// Fetches a message by channel and message ID.
    pub async fn get_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Result<ApiMessage, ApiError<B::Error>> {
        let message: ApiMessage = self
            .rest
            .request()
            .get(Route::GetMessage {
                channel_id,
                message_id,
            })
            .send()
            .await?;
        self.cache
            .messages()
            .insert(channel_id, message.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(message)
    }

    /// Deletes a message from a channel.
    pub async fn delete_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Result<(), ApiError<B::Error>> {
        self.rest
            .request()
            .delete(Route::DeleteMessage {
                channel_id,
                message_id,
            })
            .send::<()>()
            .await?;
        self.cache
            .messages()
            .remove(message_id)
            .await
            .map_err(ApiError::Cache)?;
        Ok(())
    }
}
