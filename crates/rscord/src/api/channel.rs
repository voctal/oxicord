use super::{
    AcceptsFiles, Api, ApiError, Execute, ExecuteCached, NoQuery, PendingRequest, delete, send,
};
use rscord_api_types::v10::{
    channel::{
        ApiArchivedThreadList, ApiChannel, ApiFollowedChannel, ApiMessage, ApiThreadMember,
        RestAddGroupDmUserBody, RestBulkDeleteMessagesBody, RestCreateChannelInviteBody,
        RestCreateForumThreadBody, RestCreateForumThreadResponse, RestCreateMessageBody,
        RestCreateThreadBody, RestCreateThreadFromMessageBody, RestFollowChannelBody,
        RestGetChannelMemberPermissionsQuery, RestGetChannelMemberPermissionsResponse,
        RestGetChannelRolePermissionsQuery, RestGetChannelRolePermissionsResponse,
        RestGetThreadMemberQuery, RestListMessageReactionsByEmojiQuery, RestListMessagesQuery,
        RestListMyPrivateArchivedThreadsQuery, RestListPinsQuery, RestListPinsResponse,
        RestListPrivateArchivedThreadsQuery, RestListPublicArchivedThreadsQuery,
        RestListThreadMembersQuery, RestSetChannelPermissionOverwriteBody, RestThreadSearchQuery,
        RestThreadSearchResponse, RestUpdateChannelBody, RestUpdateMessageBody,
        RestUpdateVoiceChannelStatusBody,
    },
    emoji::ReactionEmoji,
    invite::{ApiInvite, ApiInviteWithMetadata},
    routes::Route,
    user::ApiUser,
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{AnyId, ChannelId, MessageId, RoleId, UserId};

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
    pub fn get_channel(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, impl ExecuteCached<'_, Output = ApiChannel, Error = ApiError<B::Error>>>
    {
        PendingRequest::new(
            self.rest.request().get(Route::GetChannel { channel_id }),
            move |request| async move {
                let channel: ApiChannel = request.send().await?;
                self.cache_channel(&channel).await?;
                Ok(channel)
            },
        )
    }

    /// Create message.
    ///
    /// `POST /channels/{channel_id}/messages`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#create-message>
    pub fn create_message(
        &self,
        channel_id: ChannelId,
        body: RestCreateMessageBody,
    ) -> PendingRequest<
        '_,
        impl ExecuteCached<'_, Output = ApiMessage, Error = ApiError<B::Error>>,
        NoQuery,
        AcceptsFiles,
    > {
        PendingRequest::new(
            self.rest
                .request()
                .post(Route::CreateMessage { channel_id })
                .json(&body),
            move |request| async move {
                let message: ApiMessage = request.send().await?;
                self.cache_message(&message).await?;
                Ok(message)
            },
        )
        .accept_files()
    }

    /// Get channel message.
    ///
    /// `GET /channels/{channel_id}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#get-channel-message>
    pub fn get_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> PendingRequest<'_, impl ExecuteCached<'_, Output = ApiMessage, Error = ApiError<B::Error>>>
    {
        PendingRequest::new(
            self.rest.request().get(Route::GetMessage {
                channel_id,
                message_id,
            }),
            move |request| async move {
                let message: ApiMessage = request.send().await?;
                self.cache_message(&message).await?;
                Ok(message)
            },
        )
    }

    /// Delete message.
    ///
    /// `DELETE /channels/{channel_id}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#delete-message>
    pub fn delete_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = ApiError<B::Error>>> {
        delete(
            self.rest.request().delete(Route::DeleteMessage {
                channel_id,
                message_id,
            }),
            self.uncache_message(message_id),
        )
    }

    /// Modify channel.
    ///
    /// `PATCH /channels/{channel_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#modify-channel>
    pub fn update_channel(
        &self,
        channel_id: ChannelId,
        body: RestUpdateChannelBody,
    ) -> PendingRequest<'_, impl ExecuteCached<'_, Output = ApiChannel, Error = ApiError<B::Error>>>
    {
        PendingRequest::new(
            self.rest
                .request()
                .patch(Route::UpdateChannel { channel_id })
                .json(&body),
            move |request| async move {
                let channel: ApiChannel = request.send().await?;
                self.cache_channel(&channel).await?;
                Ok(channel)
            },
        )
    }

    /// Delete/close channel.
    ///
    /// `DELETE /channels/{channel_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#deleteclose-channel>
    pub fn delete_channel(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiChannel, Error = ApiError<B::Error>>> {
        delete(
            self.rest
                .request()
                .delete(Route::DeleteChannel { channel_id }),
            self.uncache_channel(channel_id),
        )
    }

    /// Get channel messages.
    ///
    /// `GET /channels/{channel_id}/messages`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#get-channel-messages>
    pub fn list_messages(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiMessage>, Error = RestError>,
        RestListMessagesQuery,
    > {
        send(self.rest.request().get(Route::ListMessages { channel_id })).accept_query()
    }

    /// Edit message.
    ///
    /// `PATCH /channels/{channel_id}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#edit-message>
    pub fn update_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        body: RestUpdateMessageBody,
    ) -> PendingRequest<
        '_,
        impl ExecuteCached<'_, Output = ApiMessage, Error = ApiError<B::Error>>,
        NoQuery,
        AcceptsFiles,
    > {
        PendingRequest::new(
            self.rest
                .request()
                .patch(Route::UpdateMessage {
                    channel_id,
                    message_id,
                })
                .json(&body),
            move |request| async move {
                let message: ApiMessage = request.send().await?;
                self.cache_message(&message).await?;
                Ok(message)
            },
        )
        .accept_files()
    }

    /// Bulk delete messages.
    ///
    /// `POST /channels/{channel_id}/messages/bulk-delete`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#bulk-delete-messages>
    pub fn bulk_delete_messages(
        &self,
        channel_id: ChannelId,
        body: RestBulkDeleteMessagesBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::BulkDeleteMessages { channel_id })
                .json(&body),
        )
    }

    /// Crosspost message.
    ///
    /// `POST /channels/{channel_id}/messages/{message_id}/crosspost`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#crosspost-message>
    pub fn crosspost_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiMessage, Error = RestError>> {
        send(self.rest.request().post(Route::CrosspostMessage {
            channel_id,
            message_id,
        }))
    }

    /// Create reaction.
    /// The emoji can be a `&str` (unicode, or `name:id`), an emoji id or an [`ApiPartialEmoji`](rscord_api_types::v10::emoji::ApiPartialEmoji), see [`ReactionEmoji`].
    ///
    /// `PUT /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#create-reaction>
    pub fn add_my_message_reaction<'e>(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji: impl Into<ReactionEmoji<'e>>,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().put(Route::AddMyMessageReaction {
            channel_id,
            message_id,
            emoji_name: &emoji.into().as_route_param(),
        }))
    }

    /// Delete own reaction.
    /// The emoji can be a `&str` (unicode, or `name:id`), an emoji id or an [`ApiPartialEmoji`](rscord_api_types::v10::emoji::ApiPartialEmoji), see [`ReactionEmoji`].
    ///
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#delete-own-reaction>
    pub fn delete_my_message_reaction<'e>(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji: impl Into<ReactionEmoji<'e>>,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeleteMyMessageReaction {
            channel_id,
            message_id,
            emoji_name: &emoji.into().as_route_param(),
        }))
    }

    /// Delete all reactions.
    ///
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#delete-all-reactions>
    pub fn delete_all_message_reactions(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteAllMessageReactions {
                    channel_id,
                    message_id,
                }),
        )
    }

    /// Delete all reactions for emoji.
    /// The emoji can be a `&str` (unicode, or `name:id`), an emoji id or an [`ApiPartialEmoji`](rscord_api_types::v10::emoji::ApiPartialEmoji), see [`ReactionEmoji`].
    ///
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#delete-all-reactions-for-emoji>
    pub fn delete_all_message_reactions_by_emoji<'e>(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji: impl Into<ReactionEmoji<'e>>,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteAllMessageReactionsByEmoji {
                    channel_id,
                    message_id,
                    emoji_name: &emoji.into().as_route_param(),
                }),
        )
    }

    /// Delete user reaction.
    /// The emoji can be a `&str` (unicode, or `name:id`), an emoji id or an [`ApiPartialEmoji`](rscord_api_types::v10::emoji::ApiPartialEmoji), see [`ReactionEmoji`].
    ///
    /// `DELETE /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#delete-user-reaction>
    pub fn delete_user_message_reaction<'e>(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji: impl Into<ReactionEmoji<'e>>,
        user_id: UserId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteUserMessageReaction {
                    channel_id,
                    message_id,
                    emoji_name: &emoji.into().as_route_param(),
                    user_id,
                }),
        )
    }

    /// Get reactions.
    /// The emoji can be a `&str` (unicode, or `name:id`), an emoji id or an [`ApiPartialEmoji`](rscord_api_types::v10::emoji::ApiPartialEmoji), see [`ReactionEmoji`].
    ///
    /// `GET /channels/{channel_id}/messages/{message_id}/reactions/{emoji_name}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#get-reactions>
    pub fn list_message_reactions_by_emoji<'e>(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        emoji: impl Into<ReactionEmoji<'e>>,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiUser>, Error = RestError>,
        RestListMessageReactionsByEmojiQuery,
    > {
        send(self.rest.request().get(Route::ListMessageReactionsByEmoji {
            channel_id,
            message_id,
            emoji_name: &emoji.into().as_route_param(),
        }))
        .accept_query()
    }

    /// Pin message.
    ///
    /// `PUT /channels/{channel_id}/messages/pins/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#pin-message>
    pub fn create_pin(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().put(Route::CreatePin {
            channel_id,
            message_id,
        }))
    }

    /// Unpin message.
    ///
    /// `DELETE /channels/{channel_id}/messages/pins/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#unpin-message>
    pub fn delete_pin(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeletePin {
            channel_id,
            message_id,
        }))
    }

    /// Get channel pins.
    ///
    /// `GET /channels/{channel_id}/messages/pins`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#get-channel-pins>
    pub fn list_pins(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestListPinsResponse, Error = RestError>,
        RestListPinsQuery,
    > {
        send(self.rest.request().get(Route::ListPins { channel_id })).accept_query()
    }

    /// Trigger typing indicator.
    ///
    /// `POST /channels/{channel_id}/typing`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#trigger-typing-indicator>
    pub fn trigger_typing_indicator(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::TriggerTypingIndicator { channel_id }),
        )
    }

    /// Start thread without message.
    ///
    /// `POST /channels/{channel_id}/threads`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#start-thread-without-message>
    pub fn create_thread(
        &self,
        channel_id: ChannelId,
        body: RestCreateThreadBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiChannel, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateThread { channel_id })
                .json(&body),
        )
    }

    /// Start thread from message.
    ///
    /// `POST /channels/{channel_id}/messages/{message_id}/threads`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#start-thread-from-message>
    pub fn create_thread_from_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
        body: RestCreateThreadFromMessageBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiChannel, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateThreadFromMessage {
                    channel_id,
                    message_id,
                })
                .json(&body),
        )
    }

    /// Add thread member.
    ///
    /// `PUT /channels/{channel_id}/thread-members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#add-thread-member>
    pub fn add_thread_member(
        &self,
        channel_id: ChannelId,
        user_id: UserId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().put(Route::AddThreadMember {
            channel_id,
            user_id,
        }))
    }

    /// Remove thread member.
    ///
    /// `DELETE /channels/{channel_id}/thread-members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#remove-thread-member>
    pub fn delete_thread_member(
        &self,
        channel_id: ChannelId,
        user_id: UserId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeleteThreadMember {
            channel_id,
            user_id,
        }))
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
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiThreadMember, Error = RestError>,
        RestGetThreadMemberQuery,
    > {
        send(self.rest.request().get(Route::GetThreadMember {
            channel_id,
            user_id,
        }))
        .accept_query()
    }

    /// List thread members.
    ///
    /// `GET /channels/{channel_id}/thread-members`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#list-thread-members>
    pub fn list_thread_members(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiThreadMember>, Error = RestError>,
        RestListThreadMembersQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListThreadMembers { channel_id }),
        )
        .accept_query()
    }

    /// Join thread.
    ///
    /// `PUT /channels/{channel_id}/thread-members/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#join-thread>
    pub fn join_thread(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().put(Route::JoinThread { channel_id }))
    }

    /// Leave thread.
    ///
    /// `DELETE /channels/{channel_id}/thread-members/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#leave-thread>
    pub fn leave_thread(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::LeaveThread { channel_id }),
        )
    }

    /// List public archived threads.
    ///
    /// `GET /channels/{channel_id}/threads/archived/public`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#list-public-archived-threads>
    pub fn list_public_archived_threads(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiArchivedThreadList, Error = RestError>,
        RestListPublicArchivedThreadsQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListPublicArchivedThreads { channel_id }),
        )
        .accept_query()
    }

    /// List private archived threads.
    ///
    /// `GET /channels/{channel_id}/threads/archived/private`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#list-private-archived-threads>
    pub fn list_private_archived_threads(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiArchivedThreadList, Error = RestError>,
        RestListPrivateArchivedThreadsQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListPrivateArchivedThreads { channel_id }),
        )
        .accept_query()
    }

    /// List joined private archived threads.
    ///
    /// `GET /channels/{channel_id}/users/@me/threads/archived/private`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#list-joined-private-archived-threads>
    pub fn list_my_private_archived_threads(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiArchivedThreadList, Error = RestError>,
        RestListMyPrivateArchivedThreadsQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListMyPrivateArchivedThreads { channel_id }),
        )
        .accept_query()
    }

    /// Create channel invite.
    ///
    /// `POST /channels/{channel_id}/invites`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#create-channel-invite>
    pub fn create_channel_invite(
        &self,
        channel_id: ChannelId,
        body: RestCreateChannelInviteBody,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiInvite, Error = RestError>,
        NoQuery,
        AcceptsFiles,
    > {
        send(
            self.rest
                .request()
                .post(Route::CreateChannelInvite { channel_id })
                .json(&body),
        )
        .accept_files()
    }

    /// Get channel invites.
    ///
    /// `GET /channels/{channel_id}/invites`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#get-channel-invites>
    pub fn list_channel_invites(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiInviteWithMetadata>, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .get(Route::ListChannelInvites { channel_id }),
        )
    }

    /// Follow announcement channel.
    ///
    /// `POST /channels/{channel_id}/followers`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#follow-announcement-channel>
    pub fn follow_channel(
        &self,
        channel_id: ChannelId,
        body: RestFollowChannelBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiFollowedChannel, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::FollowChannel { channel_id })
                .json(&body),
        )
    }

    /// Group DM add recipient.
    ///
    /// `PUT /channels/{channel_id}/recipients/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#group-dm-add-recipient>
    pub fn add_group_dm_user(
        &self,
        channel_id: ChannelId,
        user_id: UserId,
        body: RestAddGroupDmUserBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .put(Route::AddGroupDmUser {
                    channel_id,
                    user_id,
                })
                .json(&body),
        )
    }

    /// Group DM remove recipient.
    ///
    /// `DELETE /channels/{channel_id}/recipients/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#group-dm-remove-recipient>
    pub fn delete_group_dm_user(
        &self,
        channel_id: ChannelId,
        user_id: UserId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeleteGroupDmUser {
            channel_id,
            user_id,
        }))
    }

    /// Set voice channel status.
    ///
    /// `PUT /channels/{channel_id}/voice-status`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#set-voice-channel-status>
    pub fn update_voice_channel_status(
        &self,
        channel_id: ChannelId,
        body: RestUpdateVoiceChannelStatusBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .put(Route::UpdateVoiceChannelStatus { channel_id })
                .json(&body),
        )
    }

    /// Start thread in forum or media channel. Files are sent with [`files`](PendingRequest::files).
    ///
    /// `POST /channels/{channel_id}/threads`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#start-thread-in-forum-or-media-channel>
    pub fn create_forum_thread(
        &self,
        channel_id: ChannelId,
        body: RestCreateForumThreadBody,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestCreateForumThreadResponse, Error = RestError>,
        NoQuery,
        AcceptsFiles,
    > {
        send(
            self.rest
                .request()
                .post(Route::CreateThread { channel_id })
                .json(&body),
        )
        .accept_files()
    }

    /// Search the threads of a channel.
    /// Not documented by Discord, so it may change at any time.
    ///
    /// `GET /channels/{channel_id}/threads/search`
    pub fn thread_search(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestThreadSearchResponse, Error = RestError>,
        RestThreadSearchQuery,
    > {
        send(self.rest.request().get(Route::ThreadSearch { channel_id })).accept_query()
    }

    /// Edit channel permissions.
    ///
    /// `PUT /channels/{channel_id}/permissions/{overwrite_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#edit-channel-permissions>
    pub fn set_channel_permission_overwrite(
        &self,
        channel_id: ChannelId,
        overwrite_id: AnyId,
        body: RestSetChannelPermissionOverwriteBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .put(Route::SetChannelPermissionOverwrite {
                    channel_id,
                    overwrite_id,
                })
                .json(&body),
        )
    }

    /// Delete channel permission.
    ///
    /// `DELETE /channels/{channel_id}/permissions/{overwrite_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#delete-channel-permission>
    pub fn delete_channel_permission_overwrite(
        &self,
        channel_id: ChannelId,
        overwrite_id: AnyId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteChannelPermissionOverwrite {
                    channel_id,
                    overwrite_id,
                }),
        )
    }

    /// Get channel member permissions.
    ///
    /// `GET /channels/{channel_id}/permissions/member/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#get-channel-member-permissions>
    pub fn get_channel_member_permissions(
        &self,
        channel_id: ChannelId,
        user_id: UserId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestGetChannelMemberPermissionsResponse, Error = RestError>,
        RestGetChannelMemberPermissionsQuery,
    > {
        send(self.rest.request().get(Route::GetChannelMemberPermissions {
            channel_id,
            user_id,
        }))
        .accept_query()
    }

    /// Get channel role permissions.
    ///
    /// `GET /channels/{channel_id}/permissions/role/{role_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/channel#get-channel-role-permissions>
    pub fn get_channel_role_permissions(
        &self,
        channel_id: ChannelId,
        role_id: RoleId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestGetChannelRolePermissionsResponse, Error = RestError>,
        RestGetChannelRolePermissionsQuery,
    > {
        send(self.rest.request().get(Route::GetChannelRolePermissions {
            channel_id,
            role_id,
        }))
        .accept_query()
    }
}
