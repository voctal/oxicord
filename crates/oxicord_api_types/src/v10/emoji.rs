//! Emoji types.

use oxicord_macros::{DiscordBuilder, discord_type};
use oxicord_snowflake::{EmojiId, RoleId};

use crate::v10::user::ApiUser;

/// An emoji, custom or unicode.
///
/// `id` and `name` are `None` for reaction emojis that are no longer available (`name` is then
/// `None` too), and `id` is `None` for unicode emojis.
///
/// See <https://docs.discord.com/developers/resources/emoji#emoji-object-emoji-structure>
#[discord_type]
pub struct ApiEmoji {
    /// [Emoji id](https://docs.discord.com/developers/reference#image-formatting).
    #[nullable]
    pub id: Option<EmojiId>,
    /// Emoji name.
    ///
    /// Can be `None` only in reaction emoji objects.
    #[nullable]
    pub name: Option<String>,
    /// Roles allowed to use this emoji.
    pub roles: Option<Vec<RoleId>>,
    /// User that created this emoji.
    ///
    /// Only included for guild emojis when the current user has the `CREATE_GUILD_EXPRESSIONS` or `MANAGE_GUILD_EXPRESSIONS` permission, and for application emojis.
    pub user: Option<ApiUser>,
    /// Whether this emoji must be wrapped in colons.
    pub require_colons: Option<bool>,
    /// Whether this emoji is managed.
    pub managed: Option<bool>,
    /// Whether this emoji is animated.
    pub animated: Option<bool>,
    /// Whether this emoji can be used, may be false due to loss of Server Boosts.
    pub available: Option<bool>,
}

/// A partial emoji, used in components, reactions and onboarding prompts.
///
/// `id` is `None` for unicode emojis, and
/// `name` can be `None` for custom emojis.
///
/// See <https://docs.discord.com/developers/resources/emoji#emoji-object>
#[discord_type]
pub struct ApiPartialEmoji {
    /// Emoji id.
    pub id: Option<EmojiId>,
    /// Emoji name.
    pub name: Option<String>,
    /// Whether this emoji is animated.
    pub animated: Option<bool>,
}

impl From<ApiEmoji> for ApiPartialEmoji {
    fn from(emoji: ApiEmoji) -> Self {
        Self {
            id: emoji.id,
            name: emoji.name,
            animated: emoji.animated,
        }
    }
}

/// Body of [`Route::CreateGuildEmoji`](crate::v10::routes::Route::CreateGuildEmoji).
///
/// Emojis and animated emojis have a maximum file size of 256 KiB.
///
/// See <https://docs.discord.com/developers/resources/emoji#create-guild-emoji-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateGuildEmojiBody {
    /// Name of the emoji.
    pub name: String,
    /// The 128x128 emoji image, as a [data URI](https://docs.discord.com/developers/reference#image-data).
    pub image: String,
    /// Roles allowed to use this emoji.
    pub roles: Option<Vec<RoleId>>,
}

/// Body of [`Route::UpdateGuildEmoji`](crate::v10::routes::Route::UpdateGuildEmoji).
///
/// See <https://docs.discord.com/developers/resources/emoji#modify-guild-emoji-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildEmojiBody {
    /// Name of the emoji.
    pub name: Option<String>,
    /// Roles allowed to use this emoji.
    pub roles: Option<Option<Vec<RoleId>>>,
}

/// Response of [`Route::ListApplicationEmojis`](crate::v10::routes::Route::ListApplicationEmojis).
///
/// See <https://docs.discord.com/developers/resources/emoji#list-application-emojis>
#[discord_type]
pub struct RestListApplicationEmojisResponse {
    /// The emojis of the application.
    pub items: Vec<ApiEmoji>,
}

/// Body of [`Route::CreateApplicationEmoji`](crate::v10::routes::Route::CreateApplicationEmoji).
///
/// Emojis and animated emojis have a maximum file size of 256 KiB.
///
/// See <https://docs.discord.com/developers/resources/emoji#create-application-emoji-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateApplicationEmojiBody {
    /// Name of the emoji.
    pub name: String,
    /// The 128x128 emoji image, as a [data URI](https://docs.discord.com/developers/reference#image-data).
    pub image: String,
}

/// Body of [`Route::UpdateApplicationEmoji`](crate::v10::routes::Route::UpdateApplicationEmoji).
///
/// See <https://docs.discord.com/developers/resources/emoji#modify-application-emoji-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateApplicationEmojiBody {
    /// Name of the emoji.
    pub name: String,
}
