//! Emoji types.

use oxicord_macros::discord_type;
use oxicord_snowflake::EmojiId;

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
