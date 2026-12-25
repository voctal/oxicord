//! Poll API methods.

use super::{Api, PendingRequest};
use oxicord_api_types::v10::{
    channel::ApiMessage,
    poll::{RestGetAnswerVotersQuery, RestGetAnswerVotersResponse},
    routes::Route,
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;
use oxicord_snowflake::{ChannelId, MessageId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Get answer voters.
    ///
    /// `GET /channels/{channel_id}/polls/{message_id}/answers/{answer_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/poll#get-answer-voters>
    pub fn get_answer_voters(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        answer_id: u8,
    ) -> PendingRequest<'_, RestGetAnswerVotersQuery, RestGetAnswerVotersResponse> {
        PendingRequest::new(self.rest.request().get(Route::GetAnswerVoters {
            channel_id,
            message_id,
            answer_id,
        }))
    }

    /// End poll.
    ///
    /// `POST /channels/{channel_id}/polls/{message_id}/expire`
    ///
    /// See: <https://docs.discord.com/developers/resources/poll#end-poll>
    pub async fn poll_expire(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Result<ApiMessage, RestError> {
        self.rest
            .request()
            .post(Route::PollExpire {
                channel_id,
                message_id,
            })
            .send()
            .await
    }
}
