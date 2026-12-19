use oxicord_snowflake::{AchievementId, AnyId, ApplicationId, TeamId};

use crate::ImageUrlOptions;

use super::Cdn;

impl Cdn {
    /// Generates an app icon URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn app_icon(
        &self,
        application_id: ApplicationId,
        icon_hash: &str,
        options: ImageUrlOptions,
    ) -> String {
        self.build_cdn_url(&format!("/app-icons/{application_id}/{icon_hash}"), options)
    }

    /// Generates an app cover URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn app_cover(
        &self,
        application_id: ApplicationId,
        cover_hash: &str,
        options: ImageUrlOptions,
    ) -> String {
        self.build_cdn_url(
            &format!("/app-icons/{application_id}/{cover_hash}"),
            options,
        )
    }

    /// Generates an app asset URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn app_asset(
        &self,
        application_id: ApplicationId,
        asset_hash: &str,
        options: ImageUrlOptions,
    ) -> String {
        self.build_cdn_url(
            &format!("/app-assets/{application_id}/{asset_hash}"),
            options,
        )
    }

    /// Generates an app store page asset URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn app_store_page_asset(
        &self,
        application_id: ApplicationId,
        asset_id: AnyId,
        options: ImageUrlOptions,
    ) -> String {
        self.build_cdn_url(
            &format!("/app-assets/{application_id}/store/{asset_id}"),
            options,
        )
    }

    /// Generates an app achievement icon URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn achievement_icon(
        &self,
        application_id: ApplicationId,
        achievement_id: AchievementId,
        icon_hash: &str,
        options: ImageUrlOptions,
    ) -> String {
        self.build_cdn_url(
            &format!(
                "/app-assets/{application_id}/achievements/{achievement_id}/icons/{icon_hash}"
            ),
            options,
        )
    }

    /// Generates a team icon URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn team_icon(&self, team_id: TeamId, icon_hash: &str, options: ImageUrlOptions) -> String {
        self.build_cdn_url(&format!("/team-icons/{team_id}/{icon_hash}"), options)
    }
}

#[cfg(test)]
mod tests {
    use oxicord_snowflake::{AnyId, ApplicationId, TeamId};

    use crate::{Cdn, ImageUrlOptions};

    #[test]
    fn app_store_page_asset_uses_application_and_asset_ids() {
        let cdn = Cdn::default();

        assert_eq!(
            cdn.app_store_page_asset(
                ApplicationId::new(123),
                AnyId::new(456),
                ImageUrlOptions::default()
                    .extension(crate::ImageExtension::Png)
                    .size(crate::ImageSize::S512),
            ),
            "https://cdn.discordapp.com/app-assets/123/store/456.png?size=512"
        );
    }

    #[test]
    fn team_icon_accepts_image_url_options() {
        let cdn = Cdn::default();

        assert_eq!(
            cdn.team_icon(
                TeamId::new(123),
                "teamhash",
                ImageUrlOptions::default().size(crate::ImageSize::S64),
            ),
            "https://cdn.discordapp.com/team-icons/123/teamhash.webp?size=64"
        );
    }
}
