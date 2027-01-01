use super::{Api, ApiError, Execute, ExecuteCached, PendingRequest, delete, send, send_raw};
use bytes::Bytes;
use rscord_api_types::v10::{
    channel::{ApiChannel, ApiThreadList, RestGuildSearchQuery, RestGuildSearchResponse},
    emoji::{ApiEmoji, RestCreateGuildEmojiBody, RestUpdateGuildEmojiBody},
    guild::*,
    invite::ApiInviteWithMetadata,
    role::{ApiRole, RestGuildRoleMemberCountsResponse},
    routes::Route,
    sticker::{ApiSticker, RestUpdateGuildStickerBody},
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{EmojiId, GuildId, IntegrationId, JoinRequestId, RoleId, StickerId, UserId};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Searches messages in a guild.
    ///
    /// `GET /guilds/{guild_id}/messages/search`
    ///
    /// See: <https://docs.discord.com/developers/resources/message#search-guild-messages>
    pub fn guild_search(
        &self,
        guild_id: GuildId,
        query: RestGuildSearchQuery,
    ) -> PendingRequest<'_, impl Execute<'_, Output = RestGuildSearchResponse, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .get(Route::GuildSearch { guild_id })
                .query_params(&query),
        )
    }

    /// Get guild.
    ///
    /// `GET /guilds/{guild_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild>
    pub fn get_guild(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl ExecuteCached<'_, Output = ApiGuild, Error = ApiError<B::Error>>,
        RestGetGuildQuery,
    > {
        PendingRequest::new(
            self.rest.request().get(Route::GetGuild { guild_id }),
            move |request| async move {
                let guild: ApiGuild = request.send().await?;
                self.cache_guild(&guild).await?;
                Ok(guild)
            },
        )
        .accept_query()
    }

    /// Get guild preview.
    ///
    /// `GET /guilds/{guild_id}/preview`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-preview>
    pub fn get_guild_preview(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildPreview, Error = RestError>> {
        send(self.rest.request().get(Route::GetGuildPreview { guild_id }))
    }

    /// Modify guild.
    ///
    /// `PATCH /guilds/{guild_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild>
    pub fn update_guild(
        &self,
        guild_id: GuildId,
        body: RestUpdateGuildBody,
    ) -> PendingRequest<'_, impl ExecuteCached<'_, Output = ApiGuild, Error = ApiError<B::Error>>>
    {
        PendingRequest::new(
            self.rest
                .request()
                .patch(Route::UpdateGuild { guild_id })
                .json(&body),
            move |request| async move {
                let guild: ApiGuild = request.send().await?;
                self.cache_guild(&guild).await?;
                Ok(guild)
            },
        )
    }

    /// Get guild channels.
    ///
    /// `GET /guilds/{guild_id}/channels`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-channels>
    pub fn list_guild_channels(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiChannel>, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::ListGuildChannels { guild_id }),
        )
    }

    /// Create guild channel.
    ///
    /// `POST /guilds/{guild_id}/channels`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#create-guild-channel>
    pub fn create_guild_channel(
        &self,
        guild_id: GuildId,
        body: RestCreateGuildChannelBody,
    ) -> PendingRequest<'_, impl ExecuteCached<'_, Output = ApiChannel, Error = ApiError<B::Error>>>
    {
        PendingRequest::new(
            self.rest
                .request()
                .post(Route::CreateGuildChannel { guild_id })
                .json(&body),
            move |request| async move {
                let channel: ApiChannel = request.send().await?;
                self.cache_channel(&channel).await?;
                Ok(channel)
            },
        )
    }

    /// Modify guild channel positions.
    ///
    /// `PATCH /guilds/{guild_id}/channels`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-channel-positions>
    pub fn bulk_update_guild_channels(
        &self,
        guild_id: GuildId,
        body: Vec<RestBulkUpdateGuildChannelsItem>,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiChannel>, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::BulkUpdateGuildChannels { guild_id })
                .json(&body),
        )
    }

    /// Get guild member.
    ///
    /// `GET /guilds/{guild_id}/members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-member>
    pub fn get_guild_member(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> PendingRequest<
        '_,
        impl ExecuteCached<'_, Output = ApiGuildMember, Error = ApiError<B::Error>>,
    > {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::GetGuildMember { guild_id, user_id }),
            move |request| async move {
                let member: ApiGuildMember = request.send().await?;
                self.cache_member(guild_id, user_id, &member).await?;
                Ok(member)
            },
        )
    }

    /// List guild members.
    ///
    /// `GET /guilds/{guild_id}/members`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#list-guild-members>
    pub fn list_guild_members(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiGuildMember>, Error = RestError>,
        RestListGuildMembersQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListGuildMembers { guild_id }),
        )
        .accept_query()
    }

    /// Search guild members.
    ///
    /// `GET /guilds/{guild_id}/members/search`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#search-guild-members>
    pub fn search_guild_members(
        &self,
        guild_id: GuildId,
        query: RestSearchGuildMembersQuery,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiGuildMember>, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::SearchGuildMembers { guild_id })
                .query_params(&query),
        )
    }

    /// Modify guild member.
    ///
    /// `PATCH /guilds/{guild_id}/members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-member>
    pub fn update_guild_member(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        body: RestUpdateGuildMemberBody,
    ) -> PendingRequest<
        '_,
        impl ExecuteCached<'_, Output = ApiGuildMember, Error = ApiError<B::Error>>,
    > {
        PendingRequest::new(
            self.rest
                .request()
                .patch(Route::UpdateGuildMember { guild_id, user_id })
                .json(&body),
            move |request| async move {
                let member: ApiGuildMember = request.send().await?;
                self.cache_member(guild_id, user_id, &member).await?;
                Ok(member)
            },
        )
    }

    /// Get current user guild member.
    ///
    /// `GET /users/@me/guilds/{guild_id}/member`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#get-current-user-guild-member>
    pub fn get_my_guild_member(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildMember, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetMyGuildMember { guild_id }),
        )
    }

    /// Modify current member.
    ///
    /// `PATCH /guilds/{guild_id}/members/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-current-member>
    pub fn update_my_guild_member(
        &self,
        guild_id: GuildId,
        body: RestUpdateMyGuildMemberBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildMember, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateMyGuildMember { guild_id })
                .json(&body),
        )
    }

    /// Get guild roles.
    ///
    /// `GET /guilds/{guild_id}/roles`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-roles>
    pub fn list_guild_roles(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiRole>, Error = RestError>> {
        send(self.rest.request().get(Route::ListGuildRoles { guild_id }))
    }

    /// Get guild role.
    ///
    /// `GET /guilds/{guild_id}/roles/{role_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-role>
    pub fn get_guild_role(
        &self,
        guild_id: GuildId,
        role_id: RoleId,
    ) -> PendingRequest<'_, impl ExecuteCached<'_, Output = ApiRole, Error = ApiError<B::Error>>>
    {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::GetGuildRole { guild_id, role_id }),
            move |request| async move {
                let role: ApiRole = request.send().await?;
                self.cache_role(guild_id, &role).await?;
                Ok(role)
            },
        )
    }

    /// Create guild role.
    ///
    /// `POST /guilds/{guild_id}/roles`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#create-guild-role>
    pub fn create_guild_role(
        &self,
        guild_id: GuildId,
        body: RestCreateGuildRoleBody,
    ) -> PendingRequest<'_, impl ExecuteCached<'_, Output = ApiRole, Error = ApiError<B::Error>>>
    {
        PendingRequest::new(
            self.rest
                .request()
                .post(Route::CreateGuildRole { guild_id })
                .json(&body),
            move |request| async move {
                let role: ApiRole = request.send().await?;
                self.cache_role(guild_id, &role).await?;
                Ok(role)
            },
        )
    }

    /// Modify guild role.
    ///
    /// `PATCH /guilds/{guild_id}/roles/{role_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-role>
    pub fn update_guild_role(
        &self,
        guild_id: GuildId,
        role_id: RoleId,
        body: RestUpdateGuildRoleBody,
    ) -> PendingRequest<'_, impl ExecuteCached<'_, Output = ApiRole, Error = ApiError<B::Error>>>
    {
        PendingRequest::new(
            self.rest
                .request()
                .patch(Route::UpdateGuildRole { guild_id, role_id })
                .json(&body),
            move |request| async move {
                let role: ApiRole = request.send().await?;
                self.cache_role(guild_id, &role).await?;
                Ok(role)
            },
        )
    }

    /// Delete guild role.
    ///
    /// `DELETE /guilds/{guild_id}/roles/{role_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#delete-guild-role>
    pub fn delete_guild_role(
        &self,
        guild_id: GuildId,
        role_id: RoleId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = ApiError<B::Error>>> {
        delete(
            self.rest
                .request()
                .delete(Route::DeleteGuildRole { guild_id, role_id }),
            self.uncache_role(role_id),
        )
    }

    /// Modify guild role positions.
    ///
    /// `PATCH /guilds/{guild_id}/roles`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-role-positions>
    pub fn bulk_update_guild_roles(
        &self,
        guild_id: GuildId,
        body: Vec<RestBulkUpdateGuildRolesItem>,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiRole>, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::BulkUpdateGuildRoles { guild_id })
                .json(&body),
        )
    }

    /// List guild emojis.
    ///
    /// `GET /guilds/{guild_id}/emojis`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#list-guild-emojis>
    pub fn list_guild_emojis(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiEmoji>, Error = RestError>> {
        send(self.rest.request().get(Route::ListGuildEmojis { guild_id }))
    }

    /// Get guild emoji.
    ///
    /// `GET /guilds/{guild_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#get-guild-emoji>
    pub fn get_guild_emoji(
        &self,
        guild_id: GuildId,
        emoji_id: EmojiId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiEmoji, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetGuildEmoji { guild_id, emoji_id }),
        )
    }

    /// Create guild emoji.
    ///
    /// `POST /guilds/{guild_id}/emojis`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#create-guild-emoji>
    pub fn create_guild_emoji(
        &self,
        guild_id: GuildId,
        body: RestCreateGuildEmojiBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiEmoji, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateGuildEmoji { guild_id })
                .json(&body),
        )
    }

    /// Modify guild emoji.
    ///
    /// `PATCH /guilds/{guild_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#modify-guild-emoji>
    pub fn update_guild_emoji(
        &self,
        guild_id: GuildId,
        emoji_id: EmojiId,
        body: RestUpdateGuildEmojiBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiEmoji, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateGuildEmoji { guild_id, emoji_id })
                .json(&body),
        )
    }

    /// Delete guild emoji.
    ///
    /// `DELETE /guilds/{guild_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#delete-guild-emoji>
    pub fn delete_guild_emoji(
        &self,
        guild_id: GuildId,
        emoji_id: EmojiId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteGuildEmoji { guild_id, emoji_id }),
        )
    }

    /// List guild stickers.
    ///
    /// `GET /guilds/{guild_id}/stickers`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#list-guild-stickers>
    pub fn list_guild_stickers(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiSticker>, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::ListGuildStickers { guild_id }),
        )
    }

    /// Get guild sticker.
    ///
    /// `GET /guilds/{guild_id}/stickers/{sticker_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#get-guild-sticker>
    pub fn get_guild_sticker(
        &self,
        guild_id: GuildId,
        sticker_id: StickerId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiSticker, Error = RestError>> {
        send(self.rest.request().get(Route::GetGuildSticker {
            guild_id,
            sticker_id,
        }))
    }

    /// Modify guild sticker.
    ///
    /// `PATCH /guilds/{guild_id}/stickers/{sticker_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#modify-guild-sticker>
    pub fn update_guild_sticker(
        &self,
        guild_id: GuildId,
        sticker_id: StickerId,
        body: RestUpdateGuildStickerBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiSticker, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateGuildSticker {
                    guild_id,
                    sticker_id,
                })
                .json(&body),
        )
    }

    /// Delete guild sticker.
    ///
    /// `DELETE /guilds/{guild_id}/stickers/{sticker_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#delete-guild-sticker>
    pub fn delete_guild_sticker(
        &self,
        guild_id: GuildId,
        sticker_id: StickerId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeleteGuildSticker {
            guild_id,
            sticker_id,
        }))
    }

    /// Get guild widget settings.
    ///
    /// `GET /guilds/{guild_id}/widget`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-widget-settings>
    pub fn get_guild_widget_settings(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildWidgetSettings, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .get(Route::GetGuildWidgetSettings { guild_id }),
        )
    }

    /// Modify guild widget.
    ///
    /// `PATCH /guilds/{guild_id}/widget`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-widget>
    pub fn update_guild_widget_settings(
        &self,
        guild_id: GuildId,
        body: RestUpdateGuildWidgetSettingsBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildWidgetSettings, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .patch(Route::UpdateGuildWidgetSettings { guild_id })
                .json(&body),
        )
    }

    /// Get guild welcome screen.
    ///
    /// `GET /guilds/{guild_id}/welcome-screen`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-welcome-screen>
    pub fn get_guild_welcome_screen(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildWelcomeScreen, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .get(Route::GetGuildWelcomeScreen { guild_id }),
        )
    }

    /// Modify guild welcome screen.
    ///
    /// `PATCH /guilds/{guild_id}/welcome-screen`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-welcome-screen>
    pub fn update_guild_welcome_screen(
        &self,
        guild_id: GuildId,
        body: RestUpdateGuildWelcomeScreenBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildWelcomeScreen, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .patch(Route::UpdateGuildWelcomeScreen { guild_id })
                .json(&body),
        )
    }

    /// Get guild onboarding.
    ///
    /// `GET /guilds/{guild_id}/onboarding`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-onboarding>
    pub fn get_guild_onboarding(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildOnboarding, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetGuildsOnboarding { guild_id }),
        )
    }

    /// Get guild widget image.
    ///
    /// `GET /guilds/{guild_id}/widget.png`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-widget-image>
    pub fn get_guild_widget_png(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Bytes, Error = RestError>,
        RestGetGuildWidgetPngQuery,
    > {
        send_raw(
            self.rest
                .request()
                .get(Route::GetGuildWidgetPng { guild_id }),
        )
        .accept_query()
    }

    /// Get guild widget.
    ///
    /// `GET /guilds/{guild_id}/widget.json`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-widget>
    pub fn get_guild_widget(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildWidget, Error = RestError>> {
        send(self.rest.request().get(Route::GetGuildWidget { guild_id }))
    }

    /// Get guild vanity URL.
    ///
    /// `GET /guilds/{guild_id}/vanity-url`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-vanity-url>
    pub fn get_guild_vanity_url(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestGetGuildVanityUrlResponse, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetGuildVanityUrl { guild_id }),
        )
    }

    /// Get guild invites.
    ///
    /// `GET /guilds/{guild_id}/invites`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-invites>
    pub fn list_guild_invites(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiInviteWithMetadata>, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .get(Route::ListGuildInvites { guild_id }),
        )
    }

    /// Add guild member.
    ///
    /// `PUT /guilds/{guild_id}/members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#add-guild-member>
    pub fn add_guild_member(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        body: RestAddGuildMemberBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Option<ApiGuildMember>, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .put(Route::AddGuildMember { guild_id, user_id })
                .json(&body),
        )
    }

    /// Remove guild member.
    ///
    /// `DELETE /guilds/{guild_id}/members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#remove-guild-member>
    pub fn delete_guild_member(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = ApiError<B::Error>>> {
        delete(
            self.rest
                .request()
                .delete(Route::DeleteGuildMember { guild_id, user_id }),
            self.uncache_member(guild_id, user_id),
        )
    }

    /// Get guild ban.
    ///
    /// `GET /guilds/{guild_id}/bans/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-ban>
    pub fn get_guild_ban(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiBan, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetGuildBan { guild_id, user_id }),
        )
    }

    /// Get guild bans.
    ///
    /// `GET /guilds/{guild_id}/bans`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-bans>
    pub fn list_guild_bans(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiBan>, Error = RestError>,
        RestListGuildBansQuery,
    > {
        send(self.rest.request().get(Route::ListGuildBans { guild_id })).accept_query()
    }

    /// Create guild ban.
    ///
    /// `PUT /guilds/{guild_id}/bans/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#create-guild-ban>
    pub fn ban_user_from_guild(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        body: RestBanUserFromGuildBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .put(Route::BanUserFromGuild { guild_id, user_id })
                .json(&body),
        )
    }

    /// Bulk guild ban.
    ///
    /// `POST /guilds/{guild_id}/bulk-ban`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#bulk-guild-ban>
    pub fn bulk_ban_users_from_guild(
        &self,
        guild_id: GuildId,
        body: RestBulkBanUsersFromGuildBody,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestBulkBanUsersFromGuildResponse, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .post(Route::BulkBanUsersFromGuild { guild_id })
                .json(&body),
        )
    }

    /// Remove guild ban.
    ///
    /// `DELETE /guilds/{guild_id}/bans/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#remove-guild-ban>
    pub fn unban_user_from_guild(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::UnbanUserFromGuild { guild_id, user_id }),
        )
    }

    /// Get guild prune count.
    ///
    /// `GET /guilds/{guild_id}/prune`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-prune-count>
    pub fn preview_prune_guild(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestPreviewPruneGuildResponse, Error = RestError>,
        RestPreviewPruneGuildQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::PreviewPruneGuild { guild_id }),
        )
        .accept_query()
    }

    /// Begin guild prune.
    ///
    /// `POST /guilds/{guild_id}/prune`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#begin-guild-prune>
    pub fn prune_guild(
        &self,
        guild_id: GuildId,
        body: RestPruneGuildBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = RestPruneGuildResponse, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .post(Route::PruneGuild { guild_id })
                .json(&body),
        )
    }

    /// Get guild role member counts.
    ///
    /// `GET /guilds/{guild_id}/roles/member-counts`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-role-member-counts>
    pub fn guild_role_member_counts(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestGuildRoleMemberCountsResponse, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::GuildRoleMemberCounts { guild_id }),
        )
    }

    /// Get guild integrations.
    ///
    /// `GET /guilds/{guild_id}/integrations`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-integrations>
    pub fn list_guild_integrations(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiGuildIntegration>, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .get(Route::ListGuildIntegrations { guild_id }),
        )
    }

    /// Delete guild integration.
    ///
    /// `DELETE /guilds/{guild_id}/integrations/{integration_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#delete-guild-integration>
    pub fn delete_guild_integration(
        &self,
        guild_id: GuildId,
        integration_id: IntegrationId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeleteGuildIntegration {
            guild_id,
            integration_id,
        }))
    }

    /// Modify guild onboarding.
    ///
    /// `PUT /guilds/{guild_id}/onboarding`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-onboarding>
    pub fn put_guilds_onboarding(
        &self,
        guild_id: GuildId,
        body: RestPutGuildsOnboardingBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildOnboarding, Error = RestError>> {
        send(
            self.rest
                .request()
                .put(Route::PutGuildsOnboarding { guild_id })
                .json(&body),
        )
    }

    /// List active guild threads.
    ///
    /// `GET /guilds/{guild_id}/threads/active`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#list-active-guild-threads>
    pub fn get_active_guild_threads(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiThreadList, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetActiveGuildThreads { guild_id }),
        )
    }

    /// Add guild member role.
    ///
    /// `PUT /guilds/{guild_id}/members/{user_id}/roles/{role_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#add-guild-member-role>
    pub fn add_guild_member_role(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        role_id: RoleId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().put(Route::AddGuildMemberRole {
            guild_id,
            user_id,
            role_id,
        }))
    }

    /// Remove guild member role.
    ///
    /// `DELETE /guilds/{guild_id}/members/{user_id}/roles/{role_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#remove-guild-member-role>
    pub fn delete_guild_member_role(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        role_id: RoleId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeleteGuildMemberRole {
            guild_id,
            user_id,
            role_id,
        }))
    }

    /// Get guild member permissions.
    ///
    /// `GET /guilds/{guild_id}/permissions/member/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-member-permissions>
    pub fn get_guild_member_permissions(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestGetGuildMemberPermissionsResponse, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetGuildMemberPermissions { guild_id, user_id }),
        )
    }

    /// Get guild role permissions.
    ///
    /// `GET /guilds/{guild_id}/permissions/role/{role_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-role-permissions>
    pub fn get_guild_role_permissions(
        &self,
        guild_id: GuildId,
        role_id: RoleId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestGetGuildRolePermissionsResponse, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetGuildRolePermissions { guild_id, role_id }),
        )
    }

    /// Modify guild incident actions.
    ///
    /// `PUT /guilds/{guild_id}/incident-actions`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-incident-actions>
    pub fn update_guild_incident_actions(
        &self,
        guild_id: GuildId,
        body: RestUpdateGuildIncidentActionsBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildIncidentsData, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .put(Route::UpdateGuildIncidentActions { guild_id })
                .json(&body),
        )
    }

    /// Get the Server Guide of a guild, `None` if it has none.
    /// Not documented by Discord, so it may change at any time.
    ///
    /// `GET /guilds/{guild_id}/new-member-welcome`
    pub fn get_guild_new_member_welcome(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Option<ApiGuildNewMemberWelcome>, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetGuildNewMemberWelcome { guild_id }),
        )
    }

    /// List the join requests of a guild.
    /// Not documented by Discord, so it may change at any time.
    ///
    /// `GET /guilds/{guild_id}/requests`
    pub fn get_guild_join_requests(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = RestGetGuildJoinRequestsResponse, Error = RestError>,
        RestGetGuildJoinRequestsQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetGuildJoinRequests { guild_id }),
        )
        .accept_query()
    }

    /// Approve or reject a join request.
    /// Not documented by Discord, so it may change at any time.
    ///
    /// `PATCH /guilds/{guild_id}/requests/{request_id}`
    pub fn action_guild_join_request(
        &self,
        guild_id: GuildId,
        request_id: JoinRequestId,
        body: RestActionGuildJoinRequestBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiGuildJoinRequest, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::ActionGuildJoinRequest {
                    guild_id,
                    request_id,
                })
                .json(&body),
        )
    }
}
