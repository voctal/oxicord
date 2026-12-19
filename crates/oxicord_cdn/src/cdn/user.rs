use oxicord_snowflake::UserId;

use crate::{ImageExtension, ImageUrlOptions};

use super::Cdn;

impl Cdn {
    /// Generates a user avatar URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn user_avatar(
        &self,
        user_id: UserId,
        avatar_hash: &str,
        options: ImageUrlOptions,
    ) -> String {
        self.build_dynamic_url(
            &format!("/avatars/{user_id}/{avatar_hash}"),
            avatar_hash,
            options,
        )
    }

    /// Generates a default avatar URL.
    /// Only a png url exists, with no size parameter available.
    ///
    /// Use [`crate::calculate_user_default_avatar_index`] to get the index from the user ID.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn default_user_avatar(&self, index: u32) -> String {
        self.build_cdn_url(
            &format!("/embed/avatars/{index}"),
            ImageUrlOptions {
                extension: Some(ImageExtension::Png),
                size: None,
                ..Default::default()
            },
        )
    }

    /// Generates a user avatar decoration preset URL.
    /// Only a png url exists, with no size parameter available.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn avatar_decoration(&self, asset: &str) -> String {
        self.build_cdn_url(
            &format!("/avatar-decoration-presets/{asset}"),
            ImageUrlOptions {
                extension: Some(ImageExtension::Png),
                size: None,
                ..Default::default()
            },
        )
    }

    /// Generates a banner URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn user_banner(
        &self,
        user_id: UserId,
        banner_hash: &str,
        options: ImageUrlOptions,
    ) -> String {
        self.build_dynamic_url(
            &format!("/banners/{user_id}/{banner_hash}"),
            banner_hash,
            options,
        )
    }
}

#[cfg(test)]
mod tests {
    use oxicord_snowflake::UserId;

    use crate::{Cdn, ImageExtension, ImageSize, ImageUrlOptions};

    #[test]
    fn user_avatar_can_force_static_for_animated_hash() {
        let cdn = Cdn::default();
        let options = ImageUrlOptions::default()
            .extension(ImageExtension::Webp)
            .size(ImageSize::S128)
            .force_static(true);

        assert_eq!(
            cdn.user_avatar(UserId::new(123), "a_avatarhash", options),
            "https://cdn.discordapp.com/avatars/123/a_avatarhash.webp?size=128"
        );
    }

    #[test]
    fn user_avatar_requests_animation_by_default_for_animated_hash() {
        let cdn = Cdn::default();

        assert_eq!(
            cdn.user_avatar(UserId::new(123), "a_avatarhash", ImageUrlOptions::default()),
            "https://cdn.discordapp.com/avatars/123/a_avatarhash.webp?animated=true"
        );
    }
}
