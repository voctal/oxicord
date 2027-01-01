use super::{Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    lobby::{
        ApiLobby, ApiLobbyMember, ApiLobbyMessage, RestAddLobbyMemberBody,
        RestBulkUpdateLobbyMembersItem, RestCreateLinkedLobbyGuildInviteResponse,
        RestCreateLobbyBody, RestCreateLobbyMessageBody, RestCreateOrJoinLobbyBody,
        RestEditLobbyBody, RestEditLobbyChannelLinkBody, RestGetLobbyMessagesQuery,
        RestUpdateLobbyMessageExternalModerationMetadataBody,
    },
    routes::Route,
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{LobbyId, MessageId, UserId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Create lobby.
    ///
    /// `POST /lobbies`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#create-lobby>
    pub fn create_lobby(
        &self,
        body: RestCreateLobbyBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiLobby, Error = RestError>> {
        send(self.rest.request().post(Route::CreateLobby).json(&body))
    }

    /// Create or join lobby.
    ///
    /// `PUT /lobbies`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#create-or-join-lobby>
    pub fn create_or_join_lobby(
        &self,
        body: RestCreateOrJoinLobbyBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiLobby, Error = RestError>> {
        send(
            self.rest
                .request()
                .put(Route::CreateOrJoinLobby)
                .json(&body),
        )
    }

    /// Get lobby.
    ///
    /// `GET /lobbies/{lobby_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#get-lobby>
    pub fn get_lobby(
        &self,
        lobby_id: LobbyId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiLobby, Error = RestError>> {
        send(self.rest.request().get(Route::GetLobby { lobby_id }))
    }

    /// Modify lobby.
    ///
    /// `PATCH /lobbies/{lobby_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#modify-lobby>
    pub fn edit_lobby(
        &self,
        lobby_id: LobbyId,
        body: RestEditLobbyBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiLobby, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::EditLobby { lobby_id })
                .json(&body),
        )
    }

    /// Delete lobby.
    ///
    /// `DELETE /lobbies/{lobby_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#delete-lobby>
    pub fn delete_lobby(
        &self,
        lobby_id: LobbyId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeleteLobby { lobby_id }))
    }

    /// Add a member to a lobby.
    ///
    /// `PUT /lobbies/{lobby_id}/members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#add-a-member-to-a-lobby>
    pub fn add_lobby_member(
        &self,
        lobby_id: LobbyId,
        user_id: UserId,
        body: RestAddLobbyMemberBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiLobbyMember, Error = RestError>> {
        send(
            self.rest
                .request()
                .put(Route::AddLobbyMember { lobby_id, user_id })
                .json(&body),
        )
    }

    /// Bulk update lobby members.
    ///
    /// `POST /lobbies/{lobby_id}/members/bulk`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#bulk-update-lobby-members>
    pub fn bulk_update_lobby_members(
        &self,
        lobby_id: LobbyId,
        body: Vec<RestBulkUpdateLobbyMembersItem>,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiLobbyMember>, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::BulkUpdateLobbyMembers { lobby_id })
                .json(&body),
        )
    }

    /// Remove a member from a lobby.
    ///
    /// `DELETE /lobbies/{lobby_id}/members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#remove-a-member-from-a-lobby>
    pub fn delete_lobby_member(
        &self,
        lobby_id: LobbyId,
        user_id: UserId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteLobbyMember { lobby_id, user_id }),
        )
    }

    /// Leave lobby.
    ///
    /// `DELETE /lobbies/{lobby_id}/members/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#leave-lobby>
    pub fn leave_lobby(
        &self,
        lobby_id: LobbyId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::LeaveLobby { lobby_id }))
    }

    /// Link or unlink a channel to a lobby.
    ///
    /// `PATCH /lobbies/{lobby_id}/channel-linking`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#link-channel-to-lobby>
    pub fn edit_lobby_channel_link(
        &self,
        lobby_id: LobbyId,
        body: RestEditLobbyChannelLinkBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiLobby, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::EditLobbyChannelLink { lobby_id })
                .json(&body),
        )
    }

    /// Send lobby message.
    ///
    /// `POST /lobbies/{lobby_id}/messages`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#send-lobby-message>
    pub fn create_lobby_message(
        &self,
        lobby_id: LobbyId,
        body: RestCreateLobbyMessageBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiLobbyMessage, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateLobbyMessage { lobby_id })
                .json(&body),
        )
    }

    /// Get lobby messages.
    ///
    /// `GET /lobbies/{lobby_id}/messages`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#get-lobby-messages>
    pub fn get_lobby_messages(
        &self,
        lobby_id: LobbyId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiLobbyMessage>, Error = RestError>,
        RestGetLobbyMessagesQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetLobbyMessages { lobby_id }),
        )
        .accept_query()
    }

    /// Update lobby message moderation metadata.
    ///
    /// `PUT /lobbies/{lobby_id}/messages/{message_id}/moderation-metadata`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby#update-lobby-message-moderation-metadata>
    pub fn update_lobby_message_external_moderation_metadata(
        &self,
        lobby_id: LobbyId,
        message_id: MessageId,
        body: RestUpdateLobbyMessageExternalModerationMetadataBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .put(Route::UpdateLobbyMessageExternalModerationMetadata {
                    lobby_id,
                    message_id,
                })
                .json(&body),
        )
    }

    /// Create an invite to the guild linked to a lobby, for the current user.
    ///
    /// `POST /lobbies/{lobby_id}/members/@me/invites`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby>
    pub fn create_linked_lobby_guild_invite_for_self(
        &self,
        lobby_id: LobbyId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestCreateLinkedLobbyGuildInviteResponse, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .post(Route::CreateLinkedLobbyGuildInviteForSelf { lobby_id }),
        )
    }

    /// Create an invite to the guild linked to a lobby, for a user.
    ///
    /// `POST /lobbies/{lobby_id}/members/{user_id}/invites`
    ///
    /// See: <https://docs.discord.com/developers/resources/lobby>
    pub fn create_linked_lobby_guild_invite_for_user(
        &self,
        lobby_id: LobbyId,
        user_id: UserId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestCreateLinkedLobbyGuildInviteResponse, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .post(Route::CreateLinkedLobbyGuildInviteForUser { lobby_id, user_id }),
        )
    }
}
