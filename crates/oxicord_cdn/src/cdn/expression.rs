use oxicord_snowflake::{AnyId, EmojiId, SoundboardSoundId};

use crate::{ImageUrlOptions, StickerExtension};

use super::Cdn;

impl Cdn {
    /// Generates a custom emoji URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn emoji(&self, emoji_id: EmojiId, options: ImageUrlOptions) -> String {
        self.build_cdn_url(&format!("/emojis/{emoji_id}"), options)
    }

    /// Generates a sticker URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn sticker(&self, sticker_id: &str, extension: StickerExtension) -> String {
        let base = if extension == StickerExtension::Gif {
            self.media_proxy_url()
        } else {
            self.cdn_url()
        };

        self.build_url_with_extension(
            base,
            &format!("/stickers/{sticker_id}"),
            extension.as_str(),
            None,
        )
    }

    /// Generates a sticker pack banner URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn sticker_pack_banner(&self, banner_id: AnyId, options: ImageUrlOptions) -> String {
        self.build_cdn_url(
            &format!("/app-assets/710982414301790216/store/{banner_id}"),
            options,
        )
    }

    /// Generates a soundboard sound URL.
    ///
    /// <https://docs.discord.com/developers/reference#image-formatting-cdn-endpoints>
    pub fn soundboard_sound(&self, sound_id: SoundboardSoundId) -> String {
        format!("{}/sounds/{}.ogg", self.cdn_url(), sound_id)
    }
}

#[cfg(test)]
mod tests {
    use oxicord_snowflake::{AnyId, EmojiId};

    use crate::{Cdn, ImageExtension, ImageSize, ImageUrlOptions, StickerExtension};

    #[test]
    fn emoji_uses_requested_format_and_size() {
        let cdn = Cdn::default();

        assert_eq!(
            cdn.emoji(
                EmojiId::new(123),
                ImageUrlOptions::default()
                    .extension(ImageExtension::Webp)
                    .size(ImageSize::S128),
            ),
            "https://cdn.discordapp.com/emojis/123.webp?size=128"
        );
    }

    #[test]
    fn lottie_sticker_uses_json_extension() {
        let cdn = Cdn::default();

        assert_eq!(
            cdn.sticker("456", StickerExtension::Lottie),
            "https://cdn.discordapp.com/stickers/456.json"
        );
    }

    #[test]
    fn gif_sticker_uses_media_proxy_base() {
        let cdn = Cdn::default();

        assert_eq!(
            cdn.sticker("456", StickerExtension::Gif),
            "https://media.discordapp.net/stickers/456.gif"
        );
    }

    #[test]
    fn sticker_pack_banner_uses_fixed_application_asset_route() {
        let cdn = Cdn::default();

        assert_eq!(
            cdn.sticker_pack_banner(
                AnyId::new(456),
                ImageUrlOptions::default().extension(ImageExtension::Png),
            ),
            "https://cdn.discordapp.com/app-assets/710982414301790216/store/456.png"
        );
    }
}
