//! Guild template types.

use jiff::Timestamp;
use rscord_macros::{DiscordBuilder, discord_type};
use rscord_snowflake::{AnyId, EmojiId, GuildId, UserId};

use crate::v10::{
    channel::{
        ApiDefaultReaction, ApiOverwrite, ChannelType, ForumLayoutType, SortOrderType,
        ThreadAutoArchiveDuration,
    },
    guild::{
        GuildDefaultMessageNotifications, GuildExplicitContentFilter, GuildSystemChannelFlags,
        GuildVerificationLevel,
    },
    permissions::Permissions,
    role::ApiRoleColors,
    user::ApiUser,
};

/// A code that, when used, creates a guild based on a snapshot of an existing guild.
///
/// See <https://docs.discord.com/developers/resources/guild-template#guild-template-object-guild-template-structure>
#[discord_type]
pub struct ApiGuildTemplate {
    /// The template code (unique ID).
    pub code: String,
    /// Template name.
    pub name: String,
    /// The description for the template.
    #[nullable]
    pub description: Option<String>,
    /// Number of times this template has been used.
    pub usage_count: u32,
    /// The ID of the user who created the template.
    pub creator_id: UserId,
    /// The user who created the template.
    #[nullable]
    pub creator: Option<ApiUser>,
    /// When this template was created.
    pub created_at: Timestamp,
    /// When this template was last synced to the source guild.
    pub updated_at: Timestamp,
    /// The ID of the guild this template is based on.
    pub source_guild_id: GuildId,
    /// The guild snapshot this template contains.
    pub serialized_source_guild: ApiGuildTemplateGuild,
    /// Whether the template has unsynced changes.
    #[nullable]
    pub is_dirty: Option<bool>,
}

/// The guild snapshot of an [`ApiGuildTemplate`].
///
/// Its ids are placeholders, only used to link the objects of the snapshot together.
///
/// See <https://docs.discord.com/developers/resources/guild-template#guild-template-object-example-guild-template-object>
#[discord_type]
pub struct ApiGuildTemplateGuild {
    /// Guild name.
    pub name: String,
    /// The description of a guild.
    pub description: Option<String>,
    /// Voice region id for the guild (deprecated).
    pub region: Option<String>,
    /// Verification level required for the guild.
    pub verification_level: GuildVerificationLevel,
    /// Default message notifications level.
    pub default_message_notifications: GuildDefaultMessageNotifications,
    /// Explicit content filter level.
    pub explicit_content_filter: GuildExplicitContentFilter,
    /// The preferred [locale](https://docs.discord.com/developers/reference#locales) of the guild.
    pub preferred_locale: String,
    /// Placeholder id of the afk channel.
    pub afk_channel_id: Option<AnyId>,
    /// Afk timeout in seconds.
    pub afk_timeout: u32,
    /// Placeholder id of the channel where guild notices such as welcome messages and boost events are posted.
    pub system_channel_id: Option<AnyId>,
    /// System channel flags.
    pub system_channel_flags: GuildSystemChannelFlags,
    /// Roles in the guild.
    pub roles: Vec<ApiGuildTemplateRole>,
    /// Channels in the guild.
    pub channels: Vec<ApiGuildTemplateChannel>,
}

/// A role of an [`ApiGuildTemplateGuild`].
///
/// See <https://docs.discord.com/developers/resources/guild-template#guild-template-object-example-guild-template-object>
#[discord_type]
pub struct ApiGuildTemplateRole {
    /// Placeholder id of the role, `0` is `@everyone`.
    pub id: AnyId,
    /// Role name.
    pub name: String,
    /// Permission bit set.
    pub permissions: Permissions,
    /// Integer representation of hexadecimal color code (deprecated, use `colors`).
    pub color: Option<u32>,
    /// The role's colors.
    pub colors: Option<ApiRoleColors>,
    /// If this role is pinned in the user listing.
    pub hoist: bool,
    /// Whether this role is mentionable.
    pub mentionable: bool,
    /// Role icon.
    pub icon: Option<String>,
    /// Role unicode emoji.
    pub unicode_emoji: Option<String>,
}

/// A channel of an [`ApiGuildTemplateGuild`].
///
/// See <https://docs.discord.com/developers/resources/guild-template#guild-template-object-example-guild-template-object>
#[discord_type]
pub struct ApiGuildTemplateChannel {
    /// Placeholder id of the channel.
    pub id: Option<AnyId>,
    /// The type of channel.
    #[serde(rename = "type")]
    pub kind: ChannelType,
    /// The name of the channel.
    pub name: Option<String>,
    /// Sorting position of the channel.
    pub position: Option<i32>,
    /// The channel topic.
    pub topic: Option<String>,
    /// The bitrate (in bits per second) of the voice channel.
    pub bitrate: Option<u32>,
    /// The user limit of the voice channel.
    pub user_limit: Option<u32>,
    /// Whether the channel is age-restricted.
    pub nsfw: Option<bool>,
    /// Amount of seconds a user has to wait before sending another message.
    pub rate_limit_per_user: Option<u32>,
    /// Placeholder id of the parent category.
    pub parent_id: Option<AnyId>,
    /// Default duration that the clients use for newly created threads.
    pub default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
    /// Explicit permission overwrites, with the placeholder ids of the roles.
    #[serde(default)]
    pub permission_overwrites: Vec<ApiOverwrite>,
    /// The set of tags that can be used in a forum or media channel.
    pub available_tags: Option<Vec<ApiGuildTemplateForumTag>>,
    /// The emoji to show in the add reaction button on a thread in a forum or media channel.
    pub default_reaction_emoji: Option<ApiDefaultReaction>,
    /// The initial `rate_limit_per_user` to set on newly created threads.
    pub default_thread_rate_limit_per_user: Option<u32>,
    /// The default sort order type used to order posts in forum and media channels.
    pub default_sort_order: Option<SortOrderType>,
    /// The default forum layout view used to display posts in forum channels.
    pub default_forum_layout: Option<ForumLayoutType>,
}

/// A forum tag of an [`ApiGuildTemplateChannel`].
///
/// See <https://docs.discord.com/developers/resources/channel#forum-tag-object-forum-tag-structure>
#[discord_type]
pub struct ApiGuildTemplateForumTag {
    /// Placeholder id of the tag.
    pub id: Option<AnyId>,
    /// The name of the tag.
    pub name: String,
    /// The id of a guild's custom emoji.
    pub emoji_id: Option<EmojiId>,
    /// The unicode character of the emoji.
    pub emoji_name: Option<String>,
    /// Whether this tag can only be used by a member with the `MANAGE_THREADS` permission.
    pub moderated: Option<bool>,
}

/// Body of [`Route::CreateGuildTemplate`](crate::v10::routes::Route::CreateGuildTemplate).
///
/// See <https://docs.discord.com/developers/resources/guild-template#create-guild-template-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateGuildTemplateBody {
    /// Name of the template (1-100 characters).
    pub name: String,
    /// Description for the template (0-120 characters).
    pub description: Option<String>,
}

/// Body of [`Route::UpdateGuildTemplate`](crate::v10::routes::Route::UpdateGuildTemplate).
///
/// See <https://docs.discord.com/developers/resources/guild-template#modify-guild-template-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildTemplateBody {
    /// Name of the template (1-100 characters).
    pub name: Option<String>,
    /// Description for the template (0-120 characters).
    pub description: Option<Option<String>>,
}
