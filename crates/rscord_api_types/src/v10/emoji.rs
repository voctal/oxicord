//! Emoji types.

use std::{borrow::Cow, fmt};

use rscord_macros::{DiscordBuilder, discord_type};
use rscord_snowflake::{EmojiId, RoleId};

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

/// An emoji to react with, unicode or custom.
///
/// It is made from what you have:
///
/// ```
/// use rscord_api_types::v10::emoji::ReactionEmoji;
/// use rscord_snowflake::EmojiId;
///
/// let unicode = ReactionEmoji::from("👍");
/// let custom = ReactionEmoji::custom("party", EmojiId::new(123));
///
/// // A custom emoji can also be parsed from its `name:id`, or from how it is written in a message
/// assert_eq!(ReactionEmoji::from("party:123"), custom);
/// assert_eq!(ReactionEmoji::from("<a:party:123>"), custom);
/// ```
///
/// [`ApiEmoji`] and [`ApiPartialEmoji`] can be converted too.
///
/// See <https://docs.discord.com/developers/resources/message#create-reaction>
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ReactionEmoji<'a> {
    /// The characters of a unicode emoji, e.g. `👍`.
    Unicode(Cow<'a, str>),
    /// A custom emoji, of a guild or an application.
    Custom {
        /// The name of the emoji. Discord requires one, but only uses the id.
        name: Cow<'a, str>,
        /// The id of the emoji.
        id: EmojiId,
    },
}

impl<'a> ReactionEmoji<'a> {
    /// The name used when it is not known.
    const UNKNOWN_NAME: &'static str = "_";

    /// A unicode emoji.
    pub fn unicode(emoji: impl Into<Cow<'a, str>>) -> Self {
        Self::Unicode(emoji.into())
    }

    /// A custom emoji.
    pub fn custom(name: impl Into<Cow<'a, str>>, id: EmojiId) -> Self {
        Self::Custom {
            name: name.into(),
            id,
        }
    }

    fn from_parts(id: Option<EmojiId>, name: Option<&'a str>) -> Self {
        let name = name.unwrap_or(Self::UNKNOWN_NAME);
        match id {
            Some(id) => Self::custom(name, id),
            None => Self::unicode(name),
        }
    }

    /// How the emoji is written in a route, before being percent-encoded.
    pub fn as_route_param(&self) -> Cow<'_, str> {
        match self {
            // Without an emoji, the path would be the one of all the reactions of the message.
            Self::Unicode(emoji) if emoji.is_empty() => Cow::Borrowed(Self::UNKNOWN_NAME),
            Self::Unicode(emoji) => Cow::Borrowed(emoji),
            Self::Custom { name, id } => Cow::Owned(format!("{name}:{id}")),
        }
    }
}

impl fmt::Display for ReactionEmoji<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.as_route_param())
    }
}

impl<'a> From<&'a str> for ReactionEmoji<'a> {
    /// `name:id`, `<:name:id>` and `<a:name:id>` are custom emojis.
    /// Unicode otherwise.
    fn from(value: &'a str) -> Self {
        let inner = value
            .strip_prefix('<')
            .and_then(|value| value.strip_suffix('>'))
            .and_then(|value| value.strip_prefix("a:").or(value.strip_prefix(':')))
            .unwrap_or(value);

        match inner.split_once(':') {
            Some((name, id)) if !name.is_empty() => match id.parse() {
                Ok(id) => Self::custom(name, id),
                Err(_) => Self::unicode(value),
            },
            _ => Self::unicode(value),
        }
    }
}

impl<'a> From<&'a String> for ReactionEmoji<'a> {
    fn from(value: &'a String) -> Self {
        Self::from(value.as_str())
    }
}

impl From<EmojiId> for ReactionEmoji<'_> {
    fn from(id: EmojiId) -> Self {
        Self::custom(Self::UNKNOWN_NAME, id)
    }
}

impl<'a> From<&'a ApiEmoji> for ReactionEmoji<'a> {
    fn from(emoji: &'a ApiEmoji) -> Self {
        Self::from_parts(emoji.id, emoji.name.as_deref())
    }
}

impl<'a> From<&'a ApiPartialEmoji> for ReactionEmoji<'a> {
    fn from(emoji: &'a ApiPartialEmoji) -> Self {
        Self::from_parts(emoji.id, emoji.name.as_deref())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_reaction_emojis() {
        let party = ReactionEmoji::custom("party", EmojiId::new(123));
        for value in ["party:123", "<:party:123>", "<a:party:123>"] {
            assert_eq!(ReactionEmoji::from(value), party);
        }
        for value in ["👍", "a:b", ":123", "<:party>", "1️⃣"] {
            assert_eq!(ReactionEmoji::from(value), ReactionEmoji::unicode(value));
        }
        assert_eq!(party.to_string(), "party:123");
        assert_eq!(ReactionEmoji::from("👍").to_string(), "👍");
    }

    #[test]
    fn converts_emojis_without_a_name() {
        let emoji = ApiPartialEmoji {
            id: Some(EmojiId::new(123)),
            name: None,
            animated: None,
        };
        assert_eq!(ReactionEmoji::from(&emoji).to_string(), "_:123");
        assert_eq!(ReactionEmoji::from(EmojiId::new(123)).to_string(), "_:123");
    }

    #[test]
    fn empty_emojis_never_target_every_reaction() {
        assert_eq!(ReactionEmoji::from("").to_string(), "_");
    }
}
