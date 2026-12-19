use oxicord_snowflake::{GuildId, UserId};

use crate::ImageUrlOptions;

use super::Cdn;

impl Cdn {
    /// Generates a guild member avatar URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn guild_member_avatar(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        avatar_hash: &str,
        options: ImageUrlOptions,
    ) -> String {
        self.build_dynamic_url(
            &format!("/guilds/{guild_id}/users/{user_id}/avatars/{avatar_hash}"),
            avatar_hash,
            options,
        )
    }

    /// Generates a guild member banner URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn guild_member_banner(
        &self,
        guild_id: GuildId,
        user_id: UserId,
        banner_hash: &str,
        options: ImageUrlOptions,
    ) -> String {
        self.build_dynamic_url(
            &format!("/guilds/{guild_id}/users/{user_id}/banners/{banner_hash}"),
            banner_hash,
            options,
        )
    }
}
