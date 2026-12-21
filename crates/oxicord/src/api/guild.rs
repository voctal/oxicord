use oxicord_api_types::v10::{
    channel::ApiChannel,
    emoji::{ApiEmoji, RestCreateGuildEmojiBody, RestUpdateGuildEmojiBody},
    guild::*,
    role::ApiRole,
    routes::Route,
    sticker::{ApiSticker, RestUpdateGuildStickerBody},
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;
use oxicord_snowflake::{EmojiId, GuildId, RoleId, StickerId, UserId};

use super::{Api, ApiError, PendingRequest, ResponseHandler};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Fetches a guild by ID.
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
    pub async fn get_guild_preview(&self, guild_id: GuildId) -> Result<ApiGuildPreview, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildPreview { guild_id })
            .send()
            .await
    }

    /// Update guild.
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

    /// List guild channels.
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

    /// Bulk update guild channels.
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

    /// List guild members. Use `with_query` to configure pagination.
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

    /// Update guild member.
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

    /// Get my guild member.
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

    /// Update my guild member.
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

    /// List guild roles.
    pub async fn list_guild_roles(&self, guild_id: GuildId) -> Result<Vec<ApiRole>, RestError> {
        self.rest
            .request()
            .get(Route::ListGuildRoles { guild_id })
            .send()
            .await
    }

    /// Get guild role.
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

    /// Update guild role.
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

    /// Bulk update guild roles.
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
    pub async fn list_guild_emojis(&self, guild_id: GuildId) -> Result<Vec<ApiEmoji>, RestError> {
        self.rest
            .request()
            .get(Route::ListGuildEmojis { guild_id })
            .send()
            .await
    }

    /// Get guild emoji.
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

    /// Update guild emoji.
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

    /// Update guild sticker.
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

    /// Update guild widget settings.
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

    /// Update guild welcome screen.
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
}
