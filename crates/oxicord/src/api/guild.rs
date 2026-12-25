use super::{Api, ApiError, PendingRequest, ResponseHandler};
use bytes::Bytes;
use oxicord_api_types::v10::{
    channel::{ApiChannel, ApiThreadList, RestGuildSearchQuery, RestGuildSearchResponse},
    emoji::{ApiEmoji, RestCreateGuildEmojiBody, RestUpdateGuildEmojiBody},
    guild::*,
    invite::ApiInviteWithMetadata,
    role::{ApiRole, RestGuildRoleMemberCountsResponse},
    routes::Route,
    sticker::{ApiSticker, RestUpdateGuildStickerBody},
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;
use oxicord_snowflake::{EmojiId, GuildId, IntegrationId, RoleId, StickerId, UserId};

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
    ) -> PendingRequest<'_, RestGuildSearchQuery, RestGuildSearchResponse> {
        PendingRequest::new(self.rest.request().get(Route::GuildSearch { guild_id }))
            .require_query()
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
        RestGetGuildQuery,
        ApiGuild,
        ApiError<B::Error>,
        impl ResponseHandler<ApiGuild, ApiError<B::Error>> + '_,
    > {
        PendingRequest::new(self.rest.request().get(Route::GetGuild { guild_id })).after_response(
            move |guild: ApiGuild| async move {
                self.cache
                    .guilds()
                    .insert(guild.clone())
                    .await
                    .map_err(ApiError::Cache)?;
                Ok(guild)
            },
        )
    }

    /// Get guild preview.
    ///
    /// `GET /guilds/{guild_id}/preview`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-preview>
    pub async fn get_guild_preview(&self, guild_id: GuildId) -> Result<ApiGuildPreview, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildPreview { guild_id })
            .send()
            .await
    }

    /// Modify guild.
    ///
    /// `PATCH /guilds/{guild_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild>
    pub async fn update_guild(
        &self,
        guild_id: GuildId,
        body: RestUpdateGuildBody,
    ) -> Result<ApiGuild, ApiError<B::Error>> {
        let guild: ApiGuild = self
            .rest
            .request()
            .patch(Route::UpdateGuild { guild_id })
            .json(&body)
            .send()
            .await?;
        self.cache
            .guilds()
            .insert(guild.clone())
            .await
            .map_err(ApiError::Cache)?;
        Ok(guild)
    }

    /// Get guild channels.
    ///
    /// `GET /guilds/{guild_id}/channels`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-channels>
    pub async fn list_guild_channels(
        &self,
        guild_id: GuildId,
    ) -> Result<Vec<ApiChannel>, RestError> {
        self.rest
            .request()
            .get(Route::ListGuildChannels { guild_id })
            .send()
            .await
    }

    /// Create guild channel.
    ///
    /// `POST /guilds/{guild_id}/channels`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#create-guild-channel>
    pub async fn create_guild_channel(
        &self,
        guild_id: GuildId,
        body: RestCreateGuildChannelBody,
    ) -> Result<ApiChannel, ApiError<B::Error>> {
        let channel: ApiChannel = self
            .rest
            .request()
            .post(Route::CreateGuildChannel { guild_id })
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

    /// Modify guild channel positions.
    ///
    /// `PATCH /guilds/{guild_id}/channels`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-channel-positions>
    pub async fn bulk_update_guild_channels(
        &self,
        guild_id: GuildId,
        body: Vec<RestBulkUpdateGuildChannelsItem>,
    ) -> Result<Vec<ApiChannel>, RestError> {
        self.rest
            .request()
            .patch(Route::BulkUpdateGuildChannels { guild_id })
            .json(&body)
            .send()
            .await
    }

    /// Get guild member.
    ///
    /// `GET /guilds/{guild_id}/members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-member>
    pub async fn get_guild_member(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> Result<ApiGuildMember, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildMember { guild_id, user_id })
            .send()
            .await
    }

    /// List guild members.
    ///
    /// `GET /guilds/{guild_id}/members`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#list-guild-members>
    pub fn list_guild_members(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, RestListGuildMembersQuery, Vec<ApiGuildMember>> {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::ListGuildMembers { guild_id }),
        )
    }

    /// Search guild members.
    ///
    /// `GET /guilds/{guild_id}/members/search`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#search-guild-members>
    pub fn search_guild_members(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, RestSearchGuildMembersQuery, Vec<ApiGuildMember>> {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::SearchGuildMembers { guild_id }),
        )
        .require_query()
    }

    /// Modify guild member.
    ///
    /// `PATCH /guilds/{guild_id}/members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-member>
    pub async fn update_guild_member(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        body: RestUpdateGuildMemberBody,
    ) -> Result<ApiGuildMember, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateGuildMember { guild_id, user_id })
            .json(&body)
            .send()
            .await
    }

    /// Get current user guild member.
    ///
    /// `GET /users/@me/guilds/{guild_id}/member`
    ///
    /// See: <https://docs.discord.com/developers/resources/user#get-current-user-guild-member>
    pub async fn get_my_guild_member(
        &self,
        guild_id: GuildId,
    ) -> Result<ApiGuildMember, RestError> {
        self.rest
            .request()
            .get(Route::GetMyGuildMember { guild_id })
            .send()
            .await
    }

    /// Modify current member.
    ///
    /// `PATCH /guilds/{guild_id}/members/@me`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-current-member>
    pub async fn update_my_guild_member(
        &self,
        guild_id: GuildId,
        body: RestUpdateMyGuildMemberBody,
    ) -> Result<ApiGuildMember, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateMyGuildMember { guild_id })
            .json(&body)
            .send()
            .await
    }

    /// Get guild roles.
    ///
    /// `GET /guilds/{guild_id}/roles`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-roles>
    pub async fn list_guild_roles(&self, guild_id: GuildId) -> Result<Vec<ApiRole>, RestError> {
        self.rest
            .request()
            .get(Route::ListGuildRoles { guild_id })
            .send()
            .await
    }

    /// Get guild role.
    ///
    /// `GET /guilds/{guild_id}/roles/{role_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-role>
    pub async fn get_guild_role(
        &self,
        guild_id: GuildId,
        role_id: RoleId,
    ) -> Result<ApiRole, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildRole { guild_id, role_id })
            .send()
            .await
    }

    /// Create guild role.
    ///
    /// `POST /guilds/{guild_id}/roles`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#create-guild-role>
    pub async fn create_guild_role(
        &self,
        guild_id: GuildId,
        body: RestCreateGuildRoleBody,
    ) -> Result<ApiRole, RestError> {
        self.rest
            .request()
            .post(Route::CreateGuildRole { guild_id })
            .json(&body)
            .send()
            .await
    }

    /// Modify guild role.
    ///
    /// `PATCH /guilds/{guild_id}/roles/{role_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-role>
    pub async fn update_guild_role(
        &self,
        guild_id: GuildId,
        role_id: RoleId,
        body: RestUpdateGuildRoleBody,
    ) -> Result<ApiRole, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateGuildRole { guild_id, role_id })
            .json(&body)
            .send()
            .await
    }

    /// Delete guild role.
    ///
    /// `DELETE /guilds/{guild_id}/roles/{role_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#delete-guild-role>
    pub async fn delete_guild_role(
        &self,
        guild_id: GuildId,
        role_id: RoleId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteGuildRole { guild_id, role_id })
            .send()
            .await
    }

    /// Modify guild role positions.
    ///
    /// `PATCH /guilds/{guild_id}/roles`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-role-positions>
    pub async fn bulk_update_guild_roles(
        &self,
        guild_id: GuildId,
        body: Vec<RestBulkUpdateGuildRolesItem>,
    ) -> Result<Vec<ApiRole>, RestError> {
        self.rest
            .request()
            .patch(Route::BulkUpdateGuildRoles { guild_id })
            .json(&body)
            .send()
            .await
    }

    /// List guild emojis.
    ///
    /// `GET /guilds/{guild_id}/emojis`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#list-guild-emojis>
    pub async fn list_guild_emojis(&self, guild_id: GuildId) -> Result<Vec<ApiEmoji>, RestError> {
        self.rest
            .request()
            .get(Route::ListGuildEmojis { guild_id })
            .send()
            .await
    }

    /// Get guild emoji.
    ///
    /// `GET /guilds/{guild_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#get-guild-emoji>
    pub async fn get_guild_emoji(
        &self,
        guild_id: GuildId,
        emoji_id: EmojiId,
    ) -> Result<ApiEmoji, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildEmoji { guild_id, emoji_id })
            .send()
            .await
    }

    /// Create guild emoji.
    ///
    /// `POST /guilds/{guild_id}/emojis`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#create-guild-emoji>
    pub async fn create_guild_emoji(
        &self,
        guild_id: GuildId,
        body: RestCreateGuildEmojiBody,
    ) -> Result<ApiEmoji, RestError> {
        self.rest
            .request()
            .post(Route::CreateGuildEmoji { guild_id })
            .json(&body)
            .send()
            .await
    }

    /// Modify guild emoji.
    ///
    /// `PATCH /guilds/{guild_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#modify-guild-emoji>
    pub async fn update_guild_emoji(
        &self,
        guild_id: GuildId,
        emoji_id: EmojiId,
        body: RestUpdateGuildEmojiBody,
    ) -> Result<ApiEmoji, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateGuildEmoji { guild_id, emoji_id })
            .json(&body)
            .send()
            .await
    }

    /// Delete guild emoji.
    ///
    /// `DELETE /guilds/{guild_id}/emojis/{emoji_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/emoji#delete-guild-emoji>
    pub async fn delete_guild_emoji(
        &self,
        guild_id: GuildId,
        emoji_id: EmojiId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteGuildEmoji { guild_id, emoji_id })
            .send()
            .await
    }

    /// List guild stickers.
    ///
    /// `GET /guilds/{guild_id}/stickers`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#list-guild-stickers>
    pub async fn list_guild_stickers(
        &self,
        guild_id: GuildId,
    ) -> Result<Vec<ApiSticker>, RestError> {
        self.rest
            .request()
            .get(Route::ListGuildStickers { guild_id })
            .send()
            .await
    }

    /// Get guild sticker.
    ///
    /// `GET /guilds/{guild_id}/stickers/{sticker_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#get-guild-sticker>
    pub async fn get_guild_sticker(
        &self,
        guild_id: GuildId,
        sticker_id: StickerId,
    ) -> Result<ApiSticker, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildSticker {
                guild_id,
                sticker_id,
            })
            .send()
            .await
    }

    /// Modify guild sticker.
    ///
    /// `PATCH /guilds/{guild_id}/stickers/{sticker_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#modify-guild-sticker>
    pub async fn update_guild_sticker(
        &self,
        guild_id: GuildId,
        sticker_id: StickerId,
        body: RestUpdateGuildStickerBody,
    ) -> Result<ApiSticker, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateGuildSticker {
                guild_id,
                sticker_id,
            })
            .json(&body)
            .send()
            .await
    }

    /// Delete guild sticker.
    ///
    /// `DELETE /guilds/{guild_id}/stickers/{sticker_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/sticker#delete-guild-sticker>
    pub async fn delete_guild_sticker(
        &self,
        guild_id: GuildId,
        sticker_id: StickerId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteGuildSticker {
                guild_id,
                sticker_id,
            })
            .send()
            .await
    }

    /// Get guild widget settings.
    ///
    /// `GET /guilds/{guild_id}/widget`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-widget-settings>
    pub async fn get_guild_widget_settings(
        &self,
        guild_id: GuildId,
    ) -> Result<ApiGuildWidgetSettings, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildWidgetSettings { guild_id })
            .send()
            .await
    }

    /// Modify guild widget.
    ///
    /// `PATCH /guilds/{guild_id}/widget`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-widget>
    pub async fn update_guild_widget_settings(
        &self,
        guild_id: GuildId,
        body: RestUpdateGuildWidgetSettingsBody,
    ) -> Result<ApiGuildWidgetSettings, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateGuildWidgetSettings { guild_id })
            .json(&body)
            .send()
            .await
    }

    /// Get guild welcome screen.
    ///
    /// `GET /guilds/{guild_id}/welcome-screen`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-welcome-screen>
    pub async fn get_guild_welcome_screen(
        &self,
        guild_id: GuildId,
    ) -> Result<ApiGuildWelcomeScreen, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildWelcomeScreen { guild_id })
            .send()
            .await
    }

    /// Modify guild welcome screen.
    ///
    /// `PATCH /guilds/{guild_id}/welcome-screen`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-welcome-screen>
    pub async fn update_guild_welcome_screen(
        &self,
        guild_id: GuildId,
        body: RestUpdateGuildWelcomeScreenBody,
    ) -> Result<ApiGuildWelcomeScreen, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateGuildWelcomeScreen { guild_id })
            .json(&body)
            .send()
            .await
    }

    /// Get guild onboarding.
    ///
    /// `GET /guilds/{guild_id}/onboarding`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-onboarding>
    pub async fn get_guild_onboarding(
        &self,
        guild_id: GuildId,
    ) -> Result<ApiGuildOnboarding, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildsOnboarding { guild_id })
            .send()
            .await
    }

    /// Get guild widget image.
    ///
    /// `GET /guilds/{guild_id}/widget.png`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-widget-image>
    pub async fn get_guild_widget_png(
        &self,
        guild_id: GuildId,
        query: Option<RestGetGuildWidgetPngQuery>,
    ) -> Result<Bytes, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildWidgetPng { guild_id })
            .query_params_opt(query.as_ref())
            .send_raw()
            .await
    }

    /// Get guild widget.
    ///
    /// `GET /guilds/{guild_id}/widget.json`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-widget>
    pub async fn get_guild_widget(&self, guild_id: GuildId) -> Result<ApiGuildWidget, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildWidget { guild_id })
            .send()
            .await
    }

    /// Get guild vanity URL.
    ///
    /// `GET /guilds/{guild_id}/vanity-url`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-vanity-url>
    pub async fn get_guild_vanity_url(
        &self,
        guild_id: GuildId,
    ) -> Result<RestGetGuildVanityUrlResponse, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildVanityUrl { guild_id })
            .send()
            .await
    }

    /// Get guild invites.
    ///
    /// `GET /guilds/{guild_id}/invites`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-invites>
    pub async fn list_guild_invites(
        &self,
        guild_id: GuildId,
    ) -> Result<Vec<ApiInviteWithMetadata>, RestError> {
        self.rest
            .request()
            .get(Route::ListGuildInvites { guild_id })
            .send()
            .await
    }

    /// Add guild member.
    ///
    /// `PUT /guilds/{guild_id}/members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#add-guild-member>
    pub async fn add_guild_member(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        body: RestAddGuildMemberBody,
    ) -> Result<Option<ApiGuildMember>, RestError> {
        self.rest
            .request()
            .put(Route::AddGuildMember { guild_id, user_id })
            .json(&body)
            .send()
            .await
    }

    /// Remove guild member.
    ///
    /// `DELETE /guilds/{guild_id}/members/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#remove-guild-member>
    pub async fn delete_guild_member(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteGuildMember { guild_id, user_id })
            .send()
            .await
    }

    /// Get guild ban.
    ///
    /// `GET /guilds/{guild_id}/bans/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-ban>
    pub async fn get_guild_ban(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> Result<ApiBan, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildBan { guild_id, user_id })
            .send()
            .await
    }

    /// Get guild bans.
    ///
    /// `GET /guilds/{guild_id}/bans`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-bans>
    pub fn list_guild_bans(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, RestListGuildBansQuery, Vec<ApiBan>> {
        PendingRequest::new(self.rest.request().get(Route::ListGuildBans { guild_id }))
    }

    /// Create guild ban.
    ///
    /// `PUT /guilds/{guild_id}/bans/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#create-guild-ban>
    pub async fn ban_user_from_guild(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        body: RestBanUserFromGuildBody,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .put(Route::BanUserFromGuild { guild_id, user_id })
            .json(&body)
            .send()
            .await
    }

    /// Bulk guild ban.
    ///
    /// `POST /guilds/{guild_id}/bulk-ban`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#bulk-guild-ban>
    pub async fn bulk_ban_users_from_guild(
        &self,
        guild_id: GuildId,
        body: RestBulkBanUsersFromGuildBody,
    ) -> Result<RestBulkBanUsersFromGuildResponse, RestError> {
        self.rest
            .request()
            .post(Route::BulkBanUsersFromGuild { guild_id })
            .json(&body)
            .send()
            .await
    }

    /// Remove guild ban.
    ///
    /// `DELETE /guilds/{guild_id}/bans/{user_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#remove-guild-ban>
    pub async fn unban_user_from_guild(
        &self,
        guild_id: GuildId,
        user_id: UserId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::UnbanUserFromGuild { guild_id, user_id })
            .send()
            .await
    }

    /// Get guild prune count.
    ///
    /// `GET /guilds/{guild_id}/prune`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-prune-count>
    pub fn preview_prune_guild(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, RestPreviewPruneGuildQuery, RestPreviewPruneGuildResponse> {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::PreviewPruneGuild { guild_id }),
        )
    }

    /// Begin guild prune.
    ///
    /// `POST /guilds/{guild_id}/prune`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#begin-guild-prune>
    pub async fn prune_guild(
        &self,
        guild_id: GuildId,
        body: RestPruneGuildBody,
    ) -> Result<RestPruneGuildResponse, RestError> {
        self.rest
            .request()
            .post(Route::PruneGuild { guild_id })
            .json(&body)
            .send()
            .await
    }

    /// Get guild role member counts.
    ///
    /// `GET /guilds/{guild_id}/roles/member-counts`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-role-member-counts>
    pub async fn guild_role_member_counts(
        &self,
        guild_id: GuildId,
    ) -> Result<RestGuildRoleMemberCountsResponse, RestError> {
        self.rest
            .request()
            .get(Route::GuildRoleMemberCounts { guild_id })
            .send()
            .await
    }

    /// Get guild integrations.
    ///
    /// `GET /guilds/{guild_id}/integrations`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#get-guild-integrations>
    pub async fn list_guild_integrations(
        &self,
        guild_id: GuildId,
    ) -> Result<Vec<ApiGuildIntegration>, RestError> {
        self.rest
            .request()
            .get(Route::ListGuildIntegrations { guild_id })
            .send()
            .await
    }

    /// Delete guild integration.
    ///
    /// `DELETE /guilds/{guild_id}/integrations/{integration_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#delete-guild-integration>
    pub async fn delete_guild_integration(
        &self,
        guild_id: GuildId,
        integration_id: IntegrationId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteGuildIntegration {
                guild_id,
                integration_id,
            })
            .send()
            .await
    }

    /// Modify guild onboarding.
    ///
    /// `PUT /guilds/{guild_id}/onboarding`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#modify-guild-onboarding>
    pub async fn put_guilds_onboarding(
        &self,
        guild_id: GuildId,
        body: RestPutGuildsOnboardingBody,
    ) -> Result<ApiGuildOnboarding, RestError> {
        self.rest
            .request()
            .put(Route::PutGuildsOnboarding { guild_id })
            .json(&body)
            .send()
            .await
    }

    /// List active guild threads.
    ///
    /// `GET /guilds/{guild_id}/threads/active`
    ///
    /// See: <https://docs.discord.com/developers/resources/guild#list-active-guild-threads>
    pub async fn get_active_guild_threads(
        &self,
        guild_id: GuildId,
    ) -> Result<ApiThreadList, RestError> {
        self.rest
            .request()
            .get(Route::GetActiveGuildThreads { guild_id })
            .send()
            .await
    }
}
