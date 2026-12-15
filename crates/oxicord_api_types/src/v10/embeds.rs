//! Embed types.

use jiff::Timestamp;
use oxicord_macros::{DiscordBuilder, discord_str_enum, discord_type};

/// The type of an embed.
///
/// See <https://docs.discord.com/developers/resources/message#embed-object-embed-types>
#[discord_str_enum]
pub enum EmbedType {
    /// Generic embed rendered from embed attributes.
    Rich,
    /// Image embed.
    Image,
    /// Video embed.
    Video,
    /// Animated gif image embed rendered as a video embed.
    Gifv,
    /// Article embed.
    Article,
    /// Link embed.
    Link,
    /// [Poll result embed](https://docs.discord.com/developers/resources/message#embed-fields-by-embed-type-poll-result-embed-fields).
    PollResult,
}

/// The footer of an [`ApiEmbed`].
///
/// See <https://docs.discord.com/developers/resources/message#embed-object-embed-footer-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiEmbedFooter {
    /// Footer text.
    pub text: String,
    /// Url of footer icon (only supports http(s) and attachments).
    pub icon_url: Option<String>,
    /// A proxied url of footer icon.
    pub proxy_icon_url: Option<String>,
}

/// The image of an [`ApiEmbed`].
///
/// See <https://docs.discord.com/developers/resources/message#embed-object-embed-image-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiEmbedImage {
    /// Source url of image (only supports http(s) and attachments).
    pub url: String,
    /// A proxied url of the image.
    pub proxy_url: Option<String>,
    /// Height of image.
    pub height: Option<u32>,
    /// Width of image.
    pub width: Option<u32>,
}

/// The thumbnail of an [`ApiEmbed`].
///
/// See <https://docs.discord.com/developers/resources/message#embed-object-embed-image-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiEmbedThumbnail {
    /// Source url of image (only supports http(s) and attachments).
    pub url: String,
    /// A proxied url of the image.
    pub proxy_url: Option<String>,
    /// Height of image.
    pub height: Option<u32>,
    /// Width of image.
    pub width: Option<u32>,
}

/// The video of an [`ApiEmbed`]. Only sent by Discord.
///
/// See <https://docs.discord.com/developers/resources/message#embed-object-embed-video-structure>
#[discord_type]
pub struct ApiEmbedVideo {
    /// Source url of video.
    pub url: Option<String>,
    /// A proxied url of the video.
    pub proxy_url: Option<String>,
    /// Height of video.
    pub height: Option<u32>,
    /// Width of video.
    pub width: Option<u32>,
}

/// The provider of an [`ApiEmbed`]. Only sent by Discord.
///
/// See <https://docs.discord.com/developers/resources/message#embed-object-embed-provider-structure>
#[discord_type]
pub struct ApiEmbedProvider {
    /// Name of provider.
    pub name: Option<String>,
    /// Url of provider.
    pub url: Option<String>,
}

/// The author of an [`ApiEmbed`].
///
/// See <https://docs.discord.com/developers/resources/message#embed-object-embed-author-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiEmbedAuthor {
    /// Name of author.
    pub name: String,
    /// Url of author (only supports http(s)).
    pub url: Option<String>,
    /// Url of author icon (only supports http(s) and attachments).
    pub icon_url: Option<String>,
    /// A proxied url of author icon.
    pub proxy_icon_url: Option<String>,
}

/// A field of an [`ApiEmbed`].
///
/// See <https://docs.discord.com/developers/resources/message#embed-object-embed-field-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiEmbedField {
    /// Name of the field.
    pub name: String,
    /// Value of the field.
    pub value: String,
    /// Whether or not this field should display inline.
    pub inline: Option<bool>,
}

/// An embed of a message.
///
/// See <https://docs.discord.com/developers/resources/message#embed-object-embed-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiEmbed {
    /// Title of embed.
    pub title: Option<String>,
    /// [Type of embed](https://docs.discord.com/developers/resources/message#embed-object-embed-types) (always "rich" for webhook embeds).
    #[serde(rename = "type")]
    pub kind: Option<EmbedType>,
    /// Description of embed.
    pub description: Option<String>,
    /// Url of embed.
    pub url: Option<String>,
    /// Timestamp of embed content.
    pub timestamp: Option<Timestamp>,
    /// Color code of the embed.
    pub color: Option<u32>,
    /// Footer information.
    pub footer: Option<ApiEmbedFooter>,
    /// Image information.
    pub image: Option<ApiEmbedImage>,
    /// Thumbnail information.
    pub thumbnail: Option<ApiEmbedThumbnail>,
    /// Video information.
    pub video: Option<ApiEmbedVideo>,
    /// Provider information.
    pub provider: Option<ApiEmbedProvider>,
    /// Author information.
    pub author: Option<ApiEmbedAuthor>,
    /// Fields information, max of 25.
    pub fields: Option<Vec<ApiEmbedField>>,
}
