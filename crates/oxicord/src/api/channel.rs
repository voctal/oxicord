use super::{Api, ApiError, PendingRequest};
use oxicord_api_types::v10::{
    channel::{
        ApiArchivedThreadList, ApiChannel, ApiFollowedChannel, ApiMessage, ApiThreadMember,
        RestAddGroupDmUserBody, RestBulkDeleteMessagesBody, RestCreateChannelInviteBody,
        RestCreateMessageBody, RestCreateThreadBody, RestCreateThreadFromMessageBody,
        RestFollowChannelBody, RestGetThreadMemberQuery, RestListMessageReactionsByEmojiQuery,
        RestListMessagesQuery, RestListMyPrivateArchivedThreadsQuery, RestListPinsQuery,
        RestListPinsResponse, RestListPrivateArchivedThreadsQuery,
        RestListPublicArchivedThreadsQuery, RestListThreadMembersQuery, RestUpdateChannelBody,
        RestUpdateMessageBody, RestUpdateVoiceChannelStatusBody,
    },
    invite::{ApiInvite, ApiInviteWithMetadata},
    routes::Route,
    user::ApiUser,
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::{MultipartForm, RestError};
use oxicord_snowflake::{ChannelId, MessageId, UserId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Get channel.
    ///
    /// `GET /channels/{channel_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#get-channel>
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

    /// Create message.
    ///
    /// `POST /channels/{channel_id}/messages`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#create-message>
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

    /// Create message.
    ///
    /// `POST /channels/{channel_id}/messages`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#create-message>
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

    /// Get channel message.
    ///
    /// `GET /channels/{channel_id}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#get-channel-message>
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

    /// Delete message.
    ///
    /// `DELETE /channels/{channel_id}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#delete-message>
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

    /// Modify channel.
    ///
    /// `PATCH /channels/{channel_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#modify-channel>
    pub async fn update_channel(
        &self,
        channel_id: ChannelId,
        body: RestUpdateChannelBody,
    ) -> Result<ApiChannel, ApiError<B::Error>> {
        let channel: ApiChannel = self
            .rest
            .request()
            .patch(Route::UpdateChannel { channel_id })
            .json(&body)
            .send()
            .await?;
        self.cache
            .channels()
            .insert(channel.guild_id, channel.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(channel)
    }

    /// Delete/close channel.
    ///
    /// `DELETE /channels/{channel_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#deleteclose-channel>
    pub async fn delete_channel(
        &self,
        channel_id: ChannelId,
    ) -> Result<ApiChannel, ApiError<B::Error>> {
        let channel = self
            .rest
            .request()
            .delete(Route::DeleteChannel { channel_id })
            .send()
            .await?;
        self.cache
            .channels()
            .remove(channel_id)
            .await
            .map_err(ApiError::Cache)?;
        Ok(channel)
    }

    /// Get channel messages.
    ///
    /// `GET /channels/{channel_id}/messages`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#get-channel-messages>
    pub fn list_messages(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, RestListMessagesQuery, Vec<ApiMessage>> {
        PendingRequest::new(self.rest.request().get(Route::ListMessages { channel_id }))
    }

    /// Edit message.
    ///
    /// `PATCH /channels/{channel_id}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#edit-message>
    pub async fn update_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        body: RestUpdateMessageBody,
    ) -> Result<ApiMessage, ApiError<B::Error>> {
        let message: ApiMessage = self
            .rest
            .request()
            .patch(Route::UpdateMessage {
                channel_id,
                message_id,
            })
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

    /// Bulk delete messages.
    ///
    /// `POST /channels/{channel_id}/messages/bulk-delete`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#bulk-delete-messages>
    pub async fn bulk_delete_messages(
        &self,
        channel_id: ChannelId,
        body: RestBulkDeleteMessagesBody,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .post(Route::BulkDeleteMessages { channel_id })
            .json(&body)
            .send()
            .await
    }

    /// Crosspost message.
    ///
    /// `POST /channels/{channel_id}/messages/{message_id}/crosspost`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#crosspost-message>
    pub async fn crosspost_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Result<ApiMessage, RestError> {
        self.rest
            .request()
            .post(Route::CrosspostMessage {
                channel_id,
                message_id,
            })
            .send()
            .await
    }

    /// Create reaction.
    /// Pass a Unicode emoji or a custom emoji as `name:id`. The path is encoded automatically.
    ///
    /// `PUT /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#create-reaction>
    pub async fn add_my_message_reaction(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: &str,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .put(Route::AddMyMessageReaction {
                channel_id,
                message_id,
                emoji_name,
            })
            .send()
            .await
    }

    /// Delete own reaction.
    /// Pass a Unicode emoji or a custom emoji as `name:id`. The path is encoded automatically.
    ///
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#delete-own-reaction>
    pub async fn delete_my_message_reaction(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: &str,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteMyMessageReaction {
                channel_id,
                message_id,
                emoji_name,
            })
            .send()
            .await
    }

    /// Delete all reactions.
    ///
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#delete-all-reactions>
    pub async fn delete_all_message_reactions(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteAllMessageReactions {
                channel_id,
                message_id,
            })
            .send()
            .await
    }

    /// Delete all reactions for emoji.
    /// Pass a Unicode emoji or a custom emoji as `name:id`. The path is encoded automatically.
    ///
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#delete-all-reactions-for-emoji>
    pub async fn delete_all_message_reactions_by_emoji(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: &str,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteAllMessageReactionsByEmoji {
                channel_id,
                message_id,
                emoji_name,
            })
            .send()
            .await
    }

    /// Delete user reaction.
    /// Pass a Unicode emoji or a custom emoji as `name:id`. The path is encoded automatically.
    ///
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#delete-user-reaction>
    pub async fn delete_user_message_reaction(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: &str,
        user_id: UserId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteUserMessageReaction {
                channel_id,
                message_id,
                emoji_name,
                user_id,
            })
            .send()
            .await
    }

    /// Get reactions.
    /// Pass a Unicode emoji or a custom emoji as `name:id`. The path is encoded automatically.
    ///
    /// `GET /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#get-reactions>
    pub fn list_message_reactions_by_emoji(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji_name: &str,
    ) -> PendingRequest<'_, RestListMessageReactionsByEmojiQuery, Vec<ApiUser>> {
        PendingRequest::new(self.rest.request().get(Route::ListMessageReactionsByEmoji {
            channel_id,
            message_id,
            emoji_name,
        }))
    }

    /// Pin message.
    ///
    /// `PUT /channels/{channel_id}/messages/pins/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#pin-message>
    pub async fn create_pin(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .put(Route::CreatePin {
                channel_id,
                message_id,
            })
            .send()
            .await
    }

    /// Unpin message.
    ///
    /// `DELETE /channels/{channel_id}/messages/pins/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#unpin-message>
    pub async fn delete_pin(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeletePin {
                channel_id,
                message_id,
            })
            .send()
            .await
    }

    /// Get channel pins.
    ///
    /// `GET /channels/{channel_id}/messages/pins`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#get-channel-pins>
    pub fn list_pins(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, RestListPinsQuery, RestListPinsResponse> {
        PendingRequest::new(self.rest.request().get(Route::ListPins { channel_id }))
    }

    /// Trigger typing indicator.
    ///
    /// `POST /channels/{channel_id}/typing`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#trigger-typing-indicator>
    pub async fn trigger_typing_indicator(&self, channel_id: ChannelId) -> Result<(), RestError> {
        self.rest
            .request()
            .post(Route::TriggerTypingIndicator { channel_id })
            .send()
            .await
    }

    /// Start thread without message.
    ///
    /// `POST /channels/{channel_id}/threads`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#start-thread-without-message>
    pub async fn create_thread(
        &self,
        channel_id: ChannelId,
        body: RestCreateThreadBody,
    ) -> Result<ApiChannel, RestError> {
        self.rest
            .request()
            .post(Route::CreateThread { channel_id })
            .json(&body)
            .send()
            .await
    }

    /// Start thread from message.
    ///
    /// `POST /channels/{channel_id}/messages/{message_id}/threads`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#start-thread-from-message>
    pub async fn create_thread_from_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        body: RestCreateThreadFromMessageBody,
    ) -> Result<ApiChannel, RestError> {
        self.rest
            .request()
            .post(Route::CreateThreadFromMessage {
                channel_id,
                message_id,
            })
            .json(&body)
            .send()
            .await
    }

    /// Add thread member.
    ///
    /// `PUT /channels/{channel_id}/thread-members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#add-thread-member>
    pub async fn add_thread_member(
        &self,
        channel_id: ChannelId,
        user_id: UserId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .put(Route::AddThreadMember {
                channel_id,
                user_id,
            })
            .send()
            .await
    }

    /// Remove thread member.
    ///
    /// `DELETE /channels/{channel_id}/thread-members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#remove-thread-member>
    pub async fn delete_thread_member(
        &self,
        channel_id: ChannelId,
        user_id: UserId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteThreadMember {
                channel_id,
                user_id,
            })
            .send()
            .await
    }

    /// Get thread member.
    ///
    /// `GET /channels/{channel_id}/thread-members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#get-thread-member>
    pub fn get_thread_member(
        &self,
        channel_id: ChannelId,
        user_id: UserId,
    ) -> PendingRequest<'_, RestGetThreadMemberQuery, ApiThreadMember> {
        PendingRequest::new(self.rest.request().get(Route::GetThreadMember {
            channel_id,
            user_id,
        }))
    }

    /// List thread members.
    ///
    /// `GET /channels/{channel_id}/thread-members`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#list-thread-members>
    pub fn list_thread_members(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, RestListThreadMembersQuery, Vec<ApiThreadMember>> {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::ListThreadMembers { channel_id }),
        )
    }

    /// Join thread.
    ///
    /// `PUT /channels/{channel_id}/thread-members/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#join-thread>
    pub async fn join_thread(&self, channel_id: ChannelId) -> Result<(), RestError> {
        self.rest
            .request()
            .put(Route::JoinThread { channel_id })
            .send()
            .await
    }

    /// Leave thread.
    ///
    /// `DELETE /channels/{channel_id}/thread-members/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#leave-thread>
    pub async fn leave_thread(&self, channel_id: ChannelId) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::LeaveThread { channel_id })
            .send()
            .await
    }

    /// List public archived threads.
    ///
    /// `GET /channels/{channel_id}/threads/archived/public`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#list-public-archived-threads>
    pub fn list_public_archived_threads(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, RestListPublicArchivedThreadsQuery, ApiArchivedThreadList> {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::ListPublicArchivedThreads { channel_id }),
        )
    }

    /// List private archived threads.
    ///
    /// `GET /channels/{channel_id}/threads/archived/private`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#list-private-archived-threads>
    pub fn list_private_archived_threads(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, RestListPrivateArchivedThreadsQuery, ApiArchivedThreadList> {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::ListPrivateArchivedThreads { channel_id }),
        )
    }

    /// List joined private archived threads.
    ///
    /// `GET /channels/{channel_id}/users/@me/threads/archived/private`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#list-joined-private-archived-threads>
    pub fn list_my_private_archived_threads(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, RestListMyPrivateArchivedThreadsQuery, ApiArchivedThreadList> {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::ListMyPrivateArchivedThreads { channel_id }),
        )
    }

    /// Create channel invite.
    ///
    /// `POST /channels/{channel_id}/invites`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#create-channel-invite>
    pub async fn create_channel_invite(
        &self,
        channel_id: ChannelId,
        body: RestCreateChannelInviteBody,
    ) -> Result<ApiInvite, RestError> {
        self.rest
            .request()
            .post(Route::CreateChannelInvite { channel_id })
            .json(&body)
            .send()
            .await
    }

    /// Get channel invites.
    ///
    /// `GET /channels/{channel_id}/invites`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#get-channel-invites>
    pub async fn list_channel_invites(
        &self,
        channel_id: ChannelId,
    ) -> Result<Vec<ApiInviteWithMetadata>, RestError> {
        self.rest
            .request()
            .get(Route::ListChannelInvites { channel_id })
            .send()
            .await
    }

    /// Follow announcement channel.
    ///
    /// `POST /channels/{channel_id}/followers`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#follow-announcement-channel>
    pub async fn follow_channel(
        &self,
        channel_id: ChannelId,
        body: RestFollowChannelBody,
    ) -> Result<ApiFollowedChannel, RestError> {
        self.rest
            .request()
            .post(Route::FollowChannel { channel_id })
            .json(&body)
            .send()
            .await
    }

    /// Group DM add recipient.
    ///
    /// `PUT /channels/{channel_id}/recipients/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#group-dm-add-recipient>
    pub async fn add_group_dm_user(
        &self,
        channel_id: ChannelId,
        user_id: UserId,
        body: RestAddGroupDmUserBody,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .put(Route::AddGroupDmUser {
                channel_id,
                user_id,
            })
            .json(&body)
            .send()
            .await
    }

    /// Group DM remove recipient.
    ///
    /// `DELETE /channels/{channel_id}/recipients/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#group-dm-remove-recipient>
    pub async fn delete_group_dm_user(
        &self,
        channel_id: ChannelId,
        user_id: UserId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteGroupDmUser {
                channel_id,
                user_id,
            })
            .send()
            .await
    }

    /// Set voice channel status.
    ///
    /// `PUT /channels/{channel_id}/voice-status`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#set-voice-channel-status>
    pub async fn update_voice_channel_status(
        &self,
        channel_id: ChannelId,
        body: RestUpdateVoiceChannelStatusBody,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .put(Route::UpdateVoiceChannelStatus { channel_id })
            .json(&body)
            .send()
            .await
    }
}
