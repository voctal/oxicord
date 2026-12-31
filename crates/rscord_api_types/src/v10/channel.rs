//! Channel, thread and message types.

use jiff::Timestamp;
use rscord_macros::{
    DiscordBuilder, discord_bitflags, discord_enum, discord_str_enum, discord_tagged_enum,
    discord_type,
};
use rscord_snowflake::{
    AnyId, ApplicationId, AttachmentId, ChannelId, EmojiId, ForumTagId, GuildId, InteractionId,
    MessageId, RoleId, SkuId, StickerId, UserId, WebhookId,
};

use crate::v10::{
    application::ApiPartialApplication,
    components::ApiComponent,
    embeds::ApiEmbed,
    emoji::ApiPartialEmoji,
    guild::{ApiGuildMember, ApiPartialGuildMember},
    interactions::{ApiAuthorizingIntegrationOwners, ApiResolvedData, InteractionType},
    invite::InviteTargetType,
    permissions::Permissions,
    poll::{ApiPoll, RestPoll},
    sticker::ApiStickerItem,
    user::ApiUser,
};

/// A guild channel, DM channel or thread.
///
/// Which fields are set depends on the `kind` of the channel. Partial channels, like the ones sent
/// in interactions, use this type as well.
///
/// See <https://docs.discord.com/developers/resources/channel#channel-object-channel-structure>
#[discord_type]
pub struct ApiChannel {
    /// The id of this channel.
    pub id: ChannelId,
    /// The [type of channel](https://docs.discord.com/developers/resources/channel#channel-object-channel-types).
    #[serde(rename = "type")]
    pub kind: ChannelType,
    /// The id of the guild (may be missing for some channel objects received over gateway guild dispatches).
    pub guild_id: Option<GuildId>,
    /// Sorting position of the channel (channels with the same position are sorted by id).
    pub position: Option<i32>,
    /// Explicit permission overwrites for members and roles.
    pub permission_overwrites: Option<Vec<ApiOverwrite>>,
    /// The name of the channel (1-100 characters).
    pub name: Option<String>,
    /// The channel topic (0-4096 characters for `GUILD_FORUM` and `GUILD_MEDIA` channels, 0-1024 characters for all others).
    pub topic: Option<String>,
    /// Whether the channel is [age-restricted](https://support.discord.com/hc/en-us/articles/115000084051).
    pub nsfw: Option<bool>,
    /// The id of the last message sent in this channel (or thread for `GUILD_FORUM` or `GUILD_MEDIA` channels) (may not point to an existing or valid message or thread).
    pub last_message_id: Option<MessageId>,
    /// The bitrate (in bits per second) of the voice channel.
    pub bitrate: Option<u32>,
    /// The user limit of the voice channel.
    pub user_limit: Option<u32>,
    /// Amount of seconds a user has to wait before sending another message (0-21600); bots, as well as users with the permission `BYPASS_SLOWMODE`, are unaffected.
    ///
    /// `rate_limit_per_user` also applies to thread creation. Users can send one message and create one thread during each `rate_limit_per_user` interval.
    pub rate_limit_per_user: Option<u32>,
    /// The recipients of the DM.
    pub recipients: Option<Vec<ApiUser>>,
    /// Icon hash of the group DM.
    pub icon: Option<String>,
    /// Id of the creator of the group DM or thread.
    pub owner_id: Option<UserId>,
    /// Application id associated with the channel. for group DMs, this is the application that created the group.
    pub application_id: Option<ApplicationId>,
    /// For group DM channels: whether the channel is managed by an application via the `gdm.join` OAuth2 scope.
    pub managed: Option<bool>,
    /// For guild channels: id of the parent category for a channel (each parent category can contain up to 50 channels), for threads: id of the text channel this thread was created.
    pub parent_id: Option<ChannelId>,
    /// When the last pinned message was pinned. This may be `null` in events such as `GUILD_CREATE` when a message is not pinned.
    pub last_pin_timestamp: Option<Timestamp>,
    /// [Voice region](https://docs.discord.com/developers/resources/voice#voice-region-object) id for the voice channel, automatic when set to null.
    pub rtc_region: Option<String>,
    /// The camera [video quality mode](https://docs.discord.com/developers/resources/channel#channel-object-video-quality-modes) of the voice channel, 1 when not present.
    pub video_quality_mode: Option<VideoQualityMode>,
    /// Number of messages (not including the initial message or deleted messages) in a thread.
    ///
    /// For threads created before July 1, 2022, the message count is inaccurate when it's greater than 50.
    pub message_count: Option<u32>,
    /// An approximate count of users in a thread, stops counting at 50.
    pub member_count: Option<u32>,
    /// Thread-specific fields not needed by other channels.
    pub thread_metadata: Option<ApiThreadMetadata>,
    /// Thread member object for the current user, if they have joined the thread, only included on certain API endpoints.
    pub member: Option<ApiThreadMember>,
    /// Default duration, copied onto newly created threads, in minutes, threads will stop showing in the channel list after the specified period of inactivity, can be set to: 60, 1440, 4320, 10080.
    pub default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
    /// Computed permissions for the invoking user in the channel, including overwrites, only included when part of the `resolved` data received on an interaction. This does not include [implicit permissions](https://docs.discord.com/developers/topics/permissions#implicit-permissions), which may need to be checked separately.
    pub permissions: Option<Permissions>,
    /// Computed permissions for the bot user in the channel, including overwrites, only included when part of the `resolved` data received on an interaction. This does not include [implicit permissions](https://docs.discord.com/developers/topics/permissions#implicit-permissions), which may need to be checked separately.
    pub app_permissions: Option<Permissions>,
    /// [Channel flags](https://docs.discord.com/developers/resources/channel#channel-object-channel-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field).
    pub flags: Option<ChannelFlags>,
    /// Number of messages ever sent in a thread, it's similar to `message_count` on message creation, but will not decrement the number when a message is deleted.
    pub total_message_sent: Option<u32>,
    /// The set of tags that can be used in a `GUILD_FORUM` or a `GUILD_MEDIA` channel.
    pub available_tags: Option<Vec<ApiForumTag>>,
    /// The IDs of the set of tags that have been applied to a thread in a `GUILD_FORUM` or a `GUILD_MEDIA` channel.
    pub applied_tags: Option<Vec<ForumTagId>>,
    /// The emoji to show in the add reaction button on a thread in a `GUILD_FORUM` or a `GUILD_MEDIA` channel.
    pub default_reaction_emoji: Option<ApiDefaultReaction>,
    /// The initial `rate_limit_per_user` to set on newly created threads in a channel. this field is copied to the thread at creation time and does not live update.
    pub default_thread_rate_limit_per_user: Option<u32>,
    /// The [default sort order type](https://docs.discord.com/developers/resources/channel#channel-object-sort-order-types) used to order posts in `GUILD_FORUM` and `GUILD_MEDIA` channels. Defaults to `null`, which indicates a preferred sort order hasn't been set by a channel admin.
    pub default_sort_order: Option<SortOrderType>,
    /// The [default forum layout view](https://docs.discord.com/developers/resources/channel#channel-object-forum-layout-types) used to display posts in `GUILD_FORUM` channels. Defaults to `0`, which indicates a layout view has not been set by a channel admin.
    pub default_forum_layout: Option<ForumLayoutType>,
}

/// A channel with only its id, type and name.
///
/// See <https://docs.discord.com/developers/resources/channel#channel-object>
#[discord_type]
pub struct ApiPartialChannel {
    /// The id of the channel.
    pub id: ChannelId,
    /// The type of the channel.
    #[serde(rename = "type")]
    pub kind: ChannelType,
    /// The name of the channel.
    pub name: Option<String>,
}

/// The type of a channel.
///
/// See <https://docs.discord.com/developers/resources/channel#channel-object-channel-types>
#[discord_enum(u8)]
pub enum ChannelType {
    /// A text channel within a server.
    GuildText = 0,
    /// A direct message between users.
    Dm = 1,
    /// A voice channel within a server.
    GuildVoice = 2,
    /// A direct message between multiple users.
    GroupDm = 3,
    /// An [organizational category](https://support.discord.com/hc/en-us/articles/115001580171-Channel-Categories-101) that contains up to 50 channels.
    GuildCategory = 4,
    /// A channel that [users can follow and crosspost into their own server](https://support.discord.com/hc/en-us/articles/360032008192) (formerly news channels).
    GuildAnnouncement = 5,
    /// A temporary sub-channel within a GUILD_ANNOUNCEMENT channel.
    AnnouncementThread = 10,
    /// A temporary sub-channel within a GUILD_TEXT or GUILD_FORUM channel.
    PublicThread = 11,
    /// A temporary sub-channel within a GUILD_TEXT channel that is only viewable by those invited and those with the MANAGE_THREADS permission.
    PrivateThread = 12,
    /// A voice channel for [hosting events with an audience](https://support.discord.com/hc/en-us/articles/1500005513722).
    GuildStageVoice = 13,
    /// The channel in a [hub](https://support.discord.com/hc/en-us/articles/4406046651927-Discord-Student-Hubs-FAQ) containing the listed servers.
    GuildDirectory = 14,
    /// Channel that can only contain threads.
    GuildForum = 15,
    /// Channel that can only contain threads, similar to `GUILD_FORUM` channels.
    GuildMedia = 16,
}

/// The camera video quality mode of a voice channel.
///
/// See <https://docs.discord.com/developers/resources/channel#channel-object-video-quality-modes>
#[discord_enum(u8)]
pub enum VideoQualityMode {
    /// Discord chooses the quality for optimal performance.
    Auto = 1,
    /// 720p.
    Full = 2,
}

discord_bitflags! {
    /// Flags of a channel.
    ///
    /// See <https://docs.discord.com/developers/resources/channel#channel-object-channel-flags>
    pub struct ChannelFlags: u64 {
        /// Undocumented.
        const GUILD_FEED_REMOVED = 1 << 0;
        /// This thread is pinned to the top of its parent `GUILD_FORUM` or `GUILD_MEDIA` channel.
        const PINNED = 1 << 1;
        /// Undocumented.
        const ACTIVE_CHANNELS_REMOVED = 1 << 2;
        /// Whether a tag is required to be specified when creating a thread in a `GUILD_FORUM` or a `GUILD_MEDIA` channel. Tags are specified in the `applied_tags` field.
        const REQUIRE_TAG = 1 << 4;
        /// Undocumented.
        const IS_SPAM = 1 << 5;
        /// Undocumented.
        const IS_GUILD_RESOURCE_CHANNEL = 1 << 7;
        /// Undocumented.
        const CLYDE_AI = 1 << 8;
        /// Undocumented.
        const IS_SCHEDULED_FOR_DELETION = 1 << 9;
        /// When set hides the embedded media download options. Available only for media channels.
        const HIDE_MEDIA_DOWNLOAD_OPTIONS = 1 << 15;
        /// This channel's metadata has been obfuscated because the current user cannot view it. Only ever set on channels received over the [Gateway](https://docs.discord.com/developers/events/gateway); the HTTP API never sets this flag. See [Obfuscated Channels](https://docs.discord.com/developers/resources/channel#channel-object-obfuscated-channels).
        const CHANNEL_OBFUSCATED = 1 << 17;
        /// This channel is a Spoiler Channel i.e. users must opt in to view its contents. Can be set on all textual guild channels and voice channels (not `GUILD_STAGE`). Can only be set if channel's `nsfw` is false.
        const IS_SPOILER_CHANNEL = 1 << 21;
    }
}

/// How the posts of a forum or media channel are sorted.
///
/// See <https://docs.discord.com/developers/resources/channel#channel-object-sort-order-types>
#[discord_enum(u8)]
pub enum SortOrderType {
    /// Sort forum posts by activity.
    LatestActivity = 0,
    /// Sort forum posts by creation time (from most recent to oldest).
    CreationDate = 1,
}

/// How the posts of a forum channel are displayed.
///
/// See <https://docs.discord.com/developers/resources/channel#channel-object-forum-layout-types>
#[discord_enum(u8)]
pub enum ForumLayoutType {
    /// No default has been set for forum channel.
    NotSet = 0,
    /// Display posts as a list.
    ListView = 1,
    /// Display posts as a collection of tiles.
    GalleryView = 2,
}

/// Minutes of inactivity before a thread stops showing in the channel list.
///
/// See <https://docs.discord.com/developers/resources/channel#thread-metadata-object-thread-metadata-structure>
#[discord_enum(u16)]
pub enum ThreadAutoArchiveDuration {
    OneHour = 60,
    OneDay = 1_440,
    ThreeDays = 4_320,
    OneWeek = 10_080,
}

/// The result of following an announcement channel.
///
/// See <https://docs.discord.com/developers/resources/channel#followed-channel-object-followed-channel-structure>
#[discord_type]
pub struct ApiFollowedChannel {
    /// Source channel id.
    pub channel_id: ChannelId,
    /// Created target webhook id.
    pub webhook_id: WebhookId,
}

/// Explicit permissions of a role or member in a channel.
///
/// See <https://docs.discord.com/developers/resources/channel#overwrite-object-overwrite-structure>
#[discord_type]
pub struct ApiOverwrite {
    /// Role or user id.
    pub id: AnyId,
    /// Either 0 (role) or 1 (member).
    #[serde(rename = "type")]
    pub kind: OverwriteType,
    /// Permission bit set.
    pub allow: Permissions,
    /// Permission bit set.
    pub deny: Permissions,
}

/// What an [`ApiOverwrite`] applies to.
///
/// See <https://docs.discord.com/developers/resources/channel#overwrite-object-overwrite-structure>
#[discord_enum(u8)]
pub enum OverwriteType {
    Role = 0,
    Member = 1,
}

/// Fields of a thread that are not needed by other channel types.
///
/// See <https://docs.discord.com/developers/resources/channel#thread-metadata-object-thread-metadata-structure>
#[discord_type]
pub struct ApiThreadMetadata {
    /// Whether the thread is archived.
    pub archived: bool,
    /// The thread will stop showing in the channel list after `auto_archive_duration` minutes of inactivity, can be set to: 60, 1440, 4320, 10080.
    pub auto_archive_duration: ThreadAutoArchiveDuration,
    /// Timestamp when the thread's archive status was last changed, used for calculating recent activity.
    pub archive_timestamp: Timestamp,
    /// Whether the thread is locked; when a thread is locked, only users with MANAGE_THREADS can unarchive it.
    pub locked: bool,
    /// Whether non-moderators can add other non-moderators to a thread; only available on private threads.
    pub invitable: Option<bool>,
    /// Timestamp when the thread was created; only populated for threads created after 2022-01-09.
    pub create_timestamp: Option<Timestamp>,
}

/// Information about a user that has joined a thread.
///
/// See <https://docs.discord.com/developers/resources/channel#thread-member-object-thread-member-structure>
#[discord_type]
pub struct ApiThreadMember {
    /// ID of the thread.
    ///
    /// These fields are omitted on the member sent within each thread in the [GUILD_CREATE](https://docs.discord.com/developers/events/gateway-events#guild-create) event.
    pub id: Option<ChannelId>,
    /// ID of the user.
    ///
    /// These fields are omitted on the member sent within each thread in the [GUILD_CREATE](https://docs.discord.com/developers/events/gateway-events#guild-create) event.
    pub user_id: Option<UserId>,
    /// Time the user last joined the thread.
    pub join_timestamp: Timestamp,
    /// Any user-thread settings, currently only used for notifications.
    pub flags: ThreadMemberFlags,
    /// Additional information about the user.
    ///
    /// These fields are omitted on the member sent within each thread in the [GUILD_CREATE](https://docs.discord.com/developers/events/gateway-events#guild-create) event.
    ///
    /// The `member` field is only present when `with_member` is set to `true` when calling [List Thread Members](https://docs.discord.com/developers/resources/channel#list-thread-members) or [Get Thread Member](https://docs.discord.com/developers/resources/channel#get-thread-member).
    pub member: Option<ApiGuildMember>,
}

discord_bitflags! {
    /// Settings of a thread member, currently only used for notifications.
    ///
    /// The values are undocumented.
    ///
    /// See <https://docs.discord.com/developers/resources/channel#thread-member-object-thread-member-structure>
    pub struct ThreadMemberFlags: u64 {
        /// Undocumented.
        const HAS_INTERACTED = 1 << 0;
        /// Undocumented.
        const ALL_MESSAGES = 1 << 1;
        /// Undocumented.
        const ONLY_MENTIONS = 1 << 2;
        /// Undocumented.
        const NO_MESSAGES = 1 << 3;
    }
}

/// The emoji used as the default way to react to a forum post.
///
/// Exactly one of `emoji_id` and `emoji_name` must be set.
///
/// See <https://docs.discord.com/developers/resources/channel#default-reaction-object-default-reaction-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiDefaultReaction {
    /// The id of a guild's custom emoji.
    #[nullable]
    pub emoji_id: Option<EmojiId>,
    /// The unicode character of the emoji.
    #[nullable]
    pub emoji_name: Option<String>,
}

/// A tag that can be applied to a thread in a forum or media channel.
///
/// See <https://docs.discord.com/developers/resources/channel#forum-tag-object-forum-tag-structure>
#[discord_type]
pub struct ApiForumTag {
    /// The id of the tag.
    pub id: ForumTagId,
    /// The name of the tag (0-20 characters).
    pub name: String,
    /// Whether this tag can only be added to or removed from threads by a member with the `MANAGE_THREADS` permission.
    pub moderated: bool,
    /// The id of a guild's custom emoji.
    ///
    /// At most one of `emoji_id` and `emoji_name` may be set to a non-null value.
    #[nullable]
    pub emoji_id: Option<EmojiId>,
    /// The unicode character of the emoji.
    ///
    /// At most one of `emoji_id` and `emoji_name` may be set to a non-null value.
    #[nullable]
    pub emoji_name: Option<String>,
}

/// A list of threads.
///
/// See <https://docs.discord.com/developers/resources/guild#list-active-guild-threads-response-body>
#[discord_type]
pub struct ApiThreadList {
    /// The threads.
    pub threads: Vec<ApiChannel>,
    /// A thread member object for each returned thread the current user has joined.
    pub members: Vec<ApiThreadMember>,
}

/// A page of archived threads.
///
/// See <https://docs.discord.com/developers/resources/channel#list-public-archived-threads-response-body>
#[discord_type]
pub struct ApiArchivedThreadList {
    /// The archived threads.
    pub threads: Vec<ApiChannel>,
    /// A thread member object for each returned thread the current user has joined.
    pub members: Vec<ApiThreadMember>,
    /// Whether there are potentially additional threads that could be returned on a subsequent call.
    pub has_more: bool,
}

/// A message sent in a channel.
///
/// Without the `MESSAGE_CONTENT` privileged intent, `content`, `embeds`, `attachments` and
/// `components` are empty, and `poll` is omitted.
///
/// See <https://docs.discord.com/developers/resources/message#message-object-message-structure>
#[discord_type]
pub struct ApiMessage {
    /// Id of the message.
    pub id: MessageId,
    /// Id of the channel the message was sent in.
    pub channel_id: ChannelId,
    /// The author of this message (not guaranteed to be a valid user, see below).
    ///
    /// The author object follows the structure of the user object, but is only a valid user in the case where the message is generated by a user or bot user. If the message is generated by a webhook, the author object corresponds to the webhook's id, username, and avatar. You can tell if a message is generated by a webhook by checking for the `webhook_id` on the message object.
    pub author: ApiUser,
    /// Contents of the message.
    ///
    /// An app will receive empty values in the `content`, `embeds`, `attachments`, and `components` fields while `poll` will be omitted if they have not configured (or been approved for) the [`MESSAGE_CONTENT` privileged intent (`1 << 15`)](https://docs.discord.com/developers/events/gateway#message-content-intent).
    pub content: String,
    /// When this message was sent.
    pub timestamp: Timestamp,
    /// When this message was edited (or null if never).
    #[nullable]
    pub edited_timestamp: Option<Timestamp>,
    /// Whether this was a TTS message.
    pub tts: bool,
    /// Whether this message mentions everyone.
    pub mention_everyone: bool,
    /// Users specifically mentioned in the message.
    #[serde(default)]
    pub mentions: Vec<ApiMessageMention>,
    /// Roles specifically mentioned in this message.
    #[serde(default)]
    pub mention_roles: Vec<RoleId>,
    /// Channels specifically mentioned in this message.
    ///
    /// Not all channel mentions in a message will appear in `mention_channels`. Only textual channels that are visible to everyone in a public guild will ever be included. Only crossposted messages (via Channel Following) currently include `mention_channels` at all. If no mentions in the message meet these requirements, this field will not be sent.
    pub mention_channels: Option<Vec<ApiChannelMention>>,
    /// Any attached files that are not referenced in embeds or components.
    ///
    /// An app will receive empty values in the `content`, `embeds`, `attachments`, and `components` fields while `poll` will be omitted if they have not configured (or been approved for) the [`MESSAGE_CONTENT` privileged intent (`1 << 15`)](https://docs.discord.com/developers/events/gateway#message-content-intent).
    #[serde(default)]
    pub attachments: Vec<ApiAttachment>,
    /// Any embedded content.
    ///
    /// An app will receive empty values in the `content`, `embeds`, `attachments`, and `components` fields while `poll` will be omitted if they have not configured (or been approved for) the [`MESSAGE_CONTENT` privileged intent (`1 << 15`)](https://docs.discord.com/developers/events/gateway#message-content-intent).
    #[serde(default)]
    pub embeds: Vec<ApiEmbed>,
    /// Reactions to the message.
    pub reactions: Option<Vec<ApiReaction>>,
    /// Used for validating a message was sent.
    pub nonce: Option<MessageNonce>,
    /// Whether this message is pinned.
    pub pinned: bool,
    /// If the message is generated by a webhook, this is the webhook's id.
    pub webhook_id: Option<WebhookId>,
    /// [Type of message](https://docs.discord.com/developers/resources/message#message-object-message-types).
    #[serde(rename = "type")]
    pub kind: MessageType,
    /// Sent with Rich Presence-related chat embeds.
    pub activity: Option<ApiMessageActivity>,
    /// Sent with Rich Presence-related chat embeds.
    pub application: Option<ApiPartialApplication>,
    /// If the message is an [Interaction](https://docs.discord.com/developers/interactions/receiving-and-responding) or application-owned webhook, this is the id of the application.
    pub application_id: Option<ApplicationId>,
    /// [Message flags](https://docs.discord.com/developers/resources/message#message-object-message-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field).
    pub flags: Option<MessageFlags>,
    /// Data showing the source of a crosspost, channel follow add, pin, or reply message.
    pub message_reference: Option<ApiMessageReference>,
    /// The message associated with the `message_reference`. This is a minimal subset of fields in a message (e.g. `author` is excluded.).
    ///
    /// See [message reference types](https://docs.discord.com/developers/resources/message#message-reference-types).
    pub message_snapshots: Option<Vec<ApiMessageSnapshot>>,
    /// The message associated with the message_reference.
    ///
    /// This field is only returned for messages with a `type` of `19` (REPLY), `21` (THREAD_STARTER_MESSAGE), or `23` (CONTEXT_MENU_COMMAND). If the message is one of these but the `referenced_message` field is not present, the backend did not attempt to fetch the message that was being replied to, so its state is unknown. If the field exists but is null, the referenced message was deleted or, for a `THREAD_STARTER_MESSAGE`, is unavailable to the requester.
    pub referenced_message: Option<Option<Box<ApiMessage>>>,
    /// Sent if the message is sent as a result of an [interaction](https://docs.discord.com/developers/interactions/receiving-and-responding).
    pub interaction_metadata: Option<ApiMessageInteractionMetadata>,
    /// The thread that was started from this message, includes [thread member](https://docs.discord.com/developers/resources/channel#thread-member-object) object.
    pub thread: Option<Box<ApiChannel>>,
    /// Sent if the message contains components like buttons, action rows, or other interactive components.
    ///
    /// An app will receive empty values in the `content`, `embeds`, `attachments`, and `components` fields while `poll` will be omitted if they have not configured (or been approved for) the [`MESSAGE_CONTENT` privileged intent (`1 << 15`)](https://docs.discord.com/developers/events/gateway#message-content-intent).
    pub components: Option<Vec<ApiComponent>>,
    /// Sent if the message contains stickers.
    pub sticker_items: Option<Vec<ApiStickerItem>>,
    /// A generally increasing integer (there may be gaps or duplicates) that represents the approximate position of the message in a thread, it can be used to estimate the relative position of the message in a thread in company with `total_message_sent` on parent thread.
    pub position: Option<i32>,
    /// Data of the role subscription purchase or renewal that prompted this ROLE_SUBSCRIPTION_PURCHASE message.
    pub role_subscription_data: Option<ApiRoleSubscriptionData>,
    /// Data for users, members, channels, and roles referenced in this message.
    pub resolved: Option<Box<ApiResolvedData>>,
    /// A poll!
    ///
    /// An app will receive empty values in the `content`, `embeds`, `attachments`, and `components` fields while `poll` will be omitted if they have not configured (or been approved for) the [`MESSAGE_CONTENT` privileged intent (`1 << 15`)](https://docs.discord.com/developers/events/gateway#message-content-intent).
    pub poll: Option<ApiPoll>,
    /// The call associated with the message.
    pub call: Option<ApiMessageCall>,
    /// The custom client-side theme shared via the message.
    pub shared_client_theme: Option<ApiSharedClientTheme>,
    /// The user who triggered this message if not the `author`, e.g. the user who added the bot for a bot join message.
    pub actor: Option<ApiUser>,
}

/// A user mentioned in a message, with optional guild-member data.
#[discord_type]
pub struct ApiMessageMention {
    /// The mentioned user.
    #[serde(flatten)]
    pub user: ApiUser,
    /// Guild-member data included for this mention.
    pub member: Option<ApiPartialGuildMember>,
}

impl std::ops::Deref for ApiMessageMention {
    type Target = ApiUser;

    fn deref(&self) -> &Self::Target {
        &self.user
    }
}

/// A value used to check that a message was sent.
///
/// See <https://docs.discord.com/developers/resources/message#create-message-json/form-params>
#[derive(Debug, Clone, PartialEq, Eq, Hash, ::serde::Serialize, ::serde::Deserialize)]
#[serde(untagged)]
pub enum MessageNonce {
    Integer(u64),
    String(String),
}

impl From<u64> for MessageNonce {
    fn from(nonce: u64) -> Self {
        Self::Integer(nonce)
    }
}

impl From<String> for MessageNonce {
    fn from(nonce: String) -> Self {
        Self::String(nonce)
    }
}

impl From<&str> for MessageNonce {
    fn from(nonce: &str) -> Self {
        Self::String(nonce.to_owned())
    }
}

/// The type of a message.
///
/// See <https://docs.discord.com/developers/resources/message#message-object-message-types>
#[discord_enum(u8)]
pub enum MessageType {
    /// Deletable: `true`.
    Default = 0,
    /// Deletable: `false`.
    RecipientAdd = 1,
    /// Deletable: `false`.
    RecipientRemove = 2,
    /// Deletable: `false`.
    Call = 3,
    /// Deletable: `false`.
    ChannelNameChange = 4,
    /// Deletable: `false`.
    ChannelIconChange = 5,
    /// Deletable: `true`.
    ChannelPinnedMessage = 6,
    /// Deletable: `true`.
    UserJoin = 7,
    /// Deletable: `true`.
    GuildBoost = 8,
    /// Deletable: `true`.
    GuildBoostTier1 = 9,
    /// Deletable: `true`.
    GuildBoostTier2 = 10,
    /// Deletable: `true`.
    GuildBoostTier3 = 11,
    /// Deletable: `true`.
    ChannelFollowAdd = 12,
    /// Deletable: `true`.
    GuildDiscoveryDisqualified = 14,
    /// Deletable: `true`.
    GuildDiscoveryRequalified = 15,
    /// Deletable: `true`.
    GuildDiscoveryGracePeriodInitialWarning = 16,
    /// Deletable: `true`.
    GuildDiscoveryGracePeriodFinalWarning = 17,
    /// Deletable: `true`.
    ThreadCreated = 18,
    /// Deletable: `true`.
    Reply = 19,
    /// Deletable: `true`.
    ChatInputCommand = 20,
    /// Deletable: `false`.
    ThreadStarterMessage = 21,
    /// Deletable: `true`.
    GuildInviteReminder = 22,
    /// Deletable: `true`.
    ContextMenuCommand = 23,
    /// Deletable: `true`.
    AutoModerationAction = 24,
    /// Deletable: `true`.
    RoleSubscriptionPurchase = 25,
    /// Deletable: `true`.
    InteractionPremiumUpsell = 26,
    /// Deletable: `true`.
    StageStart = 27,
    /// Deletable: `true`.
    StageEnd = 28,
    /// Deletable: `true`.
    StageSpeaker = 29,
    /// Deletable: `true`.
    StageTopic = 31,
    /// Deletable: `true`.
    GuildApplicationPremiumSubscription = 32,
    /// Deletable: `true`.
    GuildIncidentAlertModeEnabled = 36,
    /// Deletable: `true`.
    GuildIncidentAlertModeDisabled = 37,
    /// Deletable: `true`.
    GuildIncidentReportRaid = 38,
    /// Deletable: `true`.
    GuildIncidentReportFalseAlarm = 39,
    /// Deletable: `true`.
    PurchaseNotification = 44,
    /// Deletable: `true`.
    PollResult = 46,
}

/// The Rich Presence activity of a message.
///
/// See <https://docs.discord.com/developers/resources/message#message-object-message-activity-structure>
#[discord_type]
pub struct ApiMessageActivity {
    /// [Type of message activity](https://docs.discord.com/developers/resources/message#message-object-message-activity-types).
    #[serde(rename = "type")]
    pub kind: MessageActivityType,
    /// party_id from a Rich Presence event.
    pub party_id: Option<String>,
}

/// The type of an [`ApiMessageActivity`].
///
/// See <https://docs.discord.com/developers/resources/message#message-object-message-activity-types>
#[discord_enum(u8)]
pub enum MessageActivityType {
    Join = 1,
    Spectate = 2,
    Listen = 3,
    JoinRequest = 5,
    StreamRequest = 6,
}

discord_bitflags! {
    /// Flags of a message.
    ///
    /// See <https://docs.discord.com/developers/resources/message#message-object-message-flags>
    pub struct MessageFlags: u64 {
        /// This message has been published to subscribed channels (via Channel Following).
        const CROSSPOSTED = 1 << 0;
        /// This message originated from a message in another channel (via Channel Following).
        const IS_CROSSPOST = 1 << 1;
        /// Do not include any embeds when serializing this message.
        const SUPPRESS_EMBEDS = 1 << 2;
        /// The source message for this crosspost has been deleted (via Channel Following).
        const SOURCE_MESSAGE_DELETED = 1 << 3;
        /// This message came from the urgent message system.
        const URGENT = 1 << 4;
        /// This message has an associated thread, with the same id as the message.
        const HAS_THREAD = 1 << 5;
        /// This message is only visible to the user who invoked the Interaction.
        const EPHEMERAL = 1 << 6;
        /// This message is an Interaction Response and the bot is "thinking".
        const LOADING = 1 << 7;
        /// This message failed to mention some roles and add their members to the thread.
        const FAILED_TO_MENTION_SOME_ROLES_IN_THREAD = 1 << 8;
        /// This message will not trigger push and desktop notifications.
        const SUPPRESS_NOTIFICATIONS = 1 << 12;
        /// This message is a voice message.
        const IS_VOICE_MESSAGE = 1 << 13;
        /// This message has a snapshot (via Message Forwarding).
        const HAS_SNAPSHOT = 1 << 14;
        /// Allows you to create fully [component](https://docs.discord.com/developers/components/overview)-driven messages.
        ///
        /// Once a message has been sent with this flag, it can't be removed from that message.
        const IS_COMPONENTS_V2 = 1 << 15;
    }
}

/// Metadata about the interaction a message is sent as a result of.
///
/// See <https://docs.discord.com/developers/resources/message#message-interaction-metadata-object>
#[discord_tagged_enum(InteractionType)]
pub enum ApiMessageInteractionMetadata {
    ApplicationCommand(Box<ApiApplicationCommandInteractionMetadata>),
    MessageComponent(Box<ApiMessageComponentInteractionMetadata>),
    ModalSubmit(Box<ApiModalSubmitInteractionMetadata>),
}

/// Metadata about an application command interaction.
///
/// See <https://docs.discord.com/developers/resources/message#message-interaction-metadata-object-application-command-interaction-metadata-structure>
#[discord_type]
pub struct ApiApplicationCommandInteractionMetadata {
    /// ID of the interaction.
    pub id: InteractionId,
    /// Type of interaction.
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// User who triggered the interaction.
    pub user: ApiUser,
    /// IDs for installation context(s) related to an interaction. Details in [Authorizing Integration Owners Object](https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-object-authorizing-integration-owners-object).
    pub authorizing_integration_owners: ApiAuthorizingIntegrationOwners,
    /// ID of the original response message, present only on [follow-up messages](https://docs.discord.com/developers/interactions/receiving-and-responding).
    pub original_response_message_id: Option<MessageId>,
    /// The user the command was run on, present only on [user command](https://docs.discord.com/developers/interactions/application-commands#user-commands) interactions.
    pub target_user: Option<ApiUser>,
    /// The ID of the message the command was run on, present only on [message command](https://docs.discord.com/developers/interactions/application-commands#message-commands) interactions. The original response message will also have `message_reference` and `referenced_message` pointing to this message.
    pub target_message_id: Option<MessageId>,
}

/// Metadata about a message component interaction.
///
/// See <https://docs.discord.com/developers/resources/message#message-interaction-metadata-object-message-component-interaction-metadata-structure>
#[discord_type]
pub struct ApiMessageComponentInteractionMetadata {
    /// ID of the interaction.
    pub id: InteractionId,
    /// Type of interaction.
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// User who triggered the interaction.
    pub user: ApiUser,
    /// IDs for installation context(s) related to an interaction. Details in [Authorizing Integration Owners Object](https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-object-authorizing-integration-owners-object).
    pub authorizing_integration_owners: ApiAuthorizingIntegrationOwners,
    /// ID of the original response message, present only on [follow-up messages](https://docs.discord.com/developers/interactions/receiving-and-responding).
    pub original_response_message_id: Option<MessageId>,
    /// ID of the message that contained the interactive component.
    pub interacted_message_id: MessageId,
}

/// Metadata about a modal submit interaction.
///
/// See <https://docs.discord.com/developers/resources/message#message-interaction-metadata-object-modal-submit-interaction-metadata-structure>
#[discord_type]
pub struct ApiModalSubmitInteractionMetadata {
    /// ID of the interaction.
    pub id: InteractionId,
    /// Type of interaction.
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// User who triggered the interaction.
    pub user: ApiUser,
    /// IDs for installation context(s) related to an interaction. Details in [Authorizing Integration Owners Object](https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-object-authorizing-integration-owners-object).
    pub authorizing_integration_owners: ApiAuthorizingIntegrationOwners,
    /// ID of the original response message, present only on [follow-up messages](https://docs.discord.com/developers/interactions/receiving-and-responding).
    pub original_response_message_id: Option<MessageId>,
    /// Metadata for the interaction that was used to open the modal.
    pub triggering_interaction_metadata: ApiMessageInteractionMetadata,
}

/// Information about a call in a private channel.
///
/// See <https://docs.discord.com/developers/resources/message#message-call-object-message-call-object-structure>
#[discord_type]
pub struct ApiMessageCall {
    /// Array of [user](https://docs.discord.com/developers/resources/user#user-object) object ids that participated in the call.
    pub participants: Vec<UserId>,
    /// Time when call ended.
    pub ended_timestamp: Option<Timestamp>,
}

/// The source of a crosspost, channel follow add, pin, forward or reply message.
///
/// See <https://docs.discord.com/developers/resources/message#message-reference-structure>
#[discord_type]
pub struct ApiMessageReference {
    /// [Type of reference](https://docs.discord.com/developers/resources/message#message-reference-types).
    ///
    /// If `type` is unset, `DEFAULT` can be assumed in order to match the behavior before message reference had types.
    #[serde(rename = "type")]
    pub kind: Option<MessageReferenceType>,
    /// Id of the originating message.
    pub message_id: Option<MessageId>,
    /// Id of the originating message's channel.
    ///
    /// `channel_id` is optional when creating a reply, but will always be present when receiving an event/response that includes this data model. **Required for forwards.**
    pub channel_id: Option<ChannelId>,
    /// Id of the originating message's guild.
    pub guild_id: Option<GuildId>,
}

/// The type of a message reference.
///
/// See <https://docs.discord.com/developers/resources/message#message-reference-types>
#[discord_enum(u8)]
pub enum MessageReferenceType {
    /// A standard reference used by replies.
    Default = 0,
    /// Reference used to point to a message at a point in time.
    Forward = 1,
}

/// A copy of a forwarded message.
///
/// See <https://docs.discord.com/developers/resources/message#message-snapshot-structure>
#[discord_type]
pub struct ApiMessageSnapshot {
    /// Minimal subset of fields in the forwarded message.
    pub message: ApiMessageSnapshotMessage,
}

/// The fields of a message that are kept in an [`ApiMessageSnapshot`].
///
/// See <https://docs.discord.com/developers/resources/message#message-object-message-structure>
#[discord_type]
pub struct ApiMessageSnapshotMessage {
    /// [Type of message](https://docs.discord.com/developers/resources/message#message-object-message-types).
    #[serde(rename = "type")]
    pub kind: MessageType,
    /// Contents of the message.
    ///
    /// An app will receive empty values in the `content`, `embeds`, `attachments`, and `components` fields while `poll` will be omitted if they have not configured (or been approved for) the [`MESSAGE_CONTENT` privileged intent (`1 << 15`)](https://docs.discord.com/developers/events/gateway#message-content-intent).
    pub content: String,
    /// Any embedded content.
    ///
    /// An app will receive empty values in the `content`, `embeds`, `attachments`, and `components` fields while `poll` will be omitted if they have not configured (or been approved for) the [`MESSAGE_CONTENT` privileged intent (`1 << 15`)](https://docs.discord.com/developers/events/gateway#message-content-intent).
    #[serde(default)]
    pub embeds: Vec<ApiEmbed>,
    /// Any attached files that are not referenced in embeds or components.
    ///
    /// An app will receive empty values in the `content`, `embeds`, `attachments`, and `components` fields while `poll` will be omitted if they have not configured (or been approved for) the [`MESSAGE_CONTENT` privileged intent (`1 << 15`)](https://docs.discord.com/developers/events/gateway#message-content-intent).
    #[serde(default)]
    pub attachments: Vec<ApiAttachment>,
    /// When this message was sent.
    pub timestamp: Timestamp,
    /// When this message was edited (or null if never).
    #[nullable]
    pub edited_timestamp: Option<Timestamp>,
    /// [Message flags](https://docs.discord.com/developers/resources/message#message-object-message-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field).
    pub flags: Option<MessageFlags>,
    /// Users specifically mentioned in the message.
    #[serde(default)]
    pub mentions: Vec<ApiUser>,
    /// Roles specifically mentioned in this message.
    #[serde(default)]
    pub mention_roles: Vec<RoleId>,
    /// Sent if the message contains stickers.
    pub sticker_items: Option<Vec<ApiStickerItem>>,
    /// Sent if the message contains components like buttons, action rows, or other interactive components.
    ///
    /// An app will receive empty values in the `content`, `embeds`, `attachments`, and `components` fields while `poll` will be omitted if they have not configured (or been approved for) the [`MESSAGE_CONTENT` privileged intent (`1 << 15`)](https://docs.discord.com/developers/events/gateway#message-content-intent).
    pub components: Option<Vec<ApiComponent>>,
}

/// The reactions to a message with an emoji.
///
/// See <https://docs.discord.com/developers/resources/message#reaction-object-reaction-structure>
#[discord_type]
pub struct ApiReaction {
    /// Total number of times this emoji has been used to react (including super reacts).
    pub count: u32,
    /// [Reaction count details object](https://docs.discord.com/developers/resources/message#reaction-count-details-object).
    pub count_details: ApiReactionCountDetails,
    /// Whether the current user reacted using this emoji.
    pub me: bool,
    /// Whether the current user super-reacted using this emoji.
    pub me_burst: bool,
    /// Emoji information.
    pub emoji: ApiPartialEmoji,
    /// HEX colors used for super reaction.
    pub burst_colors: Vec<String>,
}

/// A breakdown of normal and super reaction counts.
///
/// See <https://docs.discord.com/developers/resources/message#reaction-count-details-object-reaction-count-details-structure>
#[discord_type]
pub struct ApiReactionCountDetails {
    /// Count of super reactions.
    pub burst: u32,
    /// Count of normal reactions.
    pub normal: u32,
}

/// The type of a reaction.
///
/// See <https://docs.discord.com/developers/resources/message#get-reactions-reaction-types>
#[discord_enum(u8)]
pub enum ReactionType {
    Normal = 0,
    /// Also called "super reaction".
    Burst = 1,
}

/// A file attached to a message.
///
/// See <https://docs.discord.com/developers/resources/message#attachment-object-attachment-structure>
#[discord_type]
pub struct ApiAttachment {
    /// Attachment id.
    pub id: AttachmentId,
    /// Name of file attached.
    pub filename: String,
    /// The title of the file.
    pub title: Option<String>,
    /// Description (alt text) for the file (max 1024 characters).
    pub description: Option<String>,
    /// The attachment's [media type](https://en.wikipedia.org/wiki/Media_type).
    pub content_type: Option<String>,
    /// Size of file in bytes.
    pub size: u64,
    /// Source url of file.
    pub url: String,
    /// A proxied url of file.
    ///
    /// The proxy url supports images and videos (which have a defined `width` and `height`) as well as audio files, which are passed through unmodified. For all other attachment types, the proxy returns a `415: Unsupported Media Type` error.
    pub proxy_url: String,
    /// Height of file (if image or video).
    pub height: Option<u32>,
    /// Width of file (if image or video).
    pub width: Option<u32>,
    /// [Thumbhash](https://evanw.github.io/thumbhash/) placeholder (if image or video).
    pub placeholder: Option<String>,
    /// Version of the placeholder (if image or video).
    pub placeholder_version: Option<u32>,
    /// Whether this attachment is ephemeral.
    ///
    /// Ephemeral attachments will automatically be removed after a set period of time. Ephemeral attachments on messages are guaranteed to be available as long as the message itself exists.
    pub ephemeral: Option<bool>,
    /// The duration of the audio or video file.
    pub duration_secs: Option<f64>,
    /// Base64 encoded bytearray representing a sampled waveform (currently for voice messages).
    pub waveform: Option<String>,
    /// [Attachment flags](https://docs.discord.com/developers/resources/message#attachment-object-attachment-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field).
    pub flags: Option<AttachmentFlags>,
    /// For Clips, array of users who were in the stream.
    pub clip_participants: Option<Vec<ApiUser>>,
    /// For Clips, when the clip was created.
    pub clip_created_at: Option<Timestamp>,
    /// For Clips, the application in the stream, if recognized.
    pub application: Option<ApiPartialApplication>,
}

discord_bitflags! {
    /// Flags of an attachment.
    ///
    /// Content scanning can run after the message is sent, so the `CONTAINS_*` flags can be added
    /// later in a `MESSAGE_UPDATE` event.
    ///
    /// See <https://docs.discord.com/developers/resources/message#attachment-object-attachment-flags>
    pub struct AttachmentFlags: u64 {
        /// This attachment is a [Clip from a stream](https://support.discord.com/hc/en-us/articles/16861982215703).
        const IS_CLIP = 1 << 0;
        /// This attachment is the thumbnail of a thread in a media channel, displayed in the grid but not on the message.
        const IS_THUMBNAIL = 1 << 1;
        /// This attachment has been edited using the remix feature on mobile (deprecated).
        const IS_REMIX = 1 << 2;
        /// This attachment was marked as a spoiler and is blurred until clicked.
        const IS_SPOILER = 1 << 3;
        /// This attachment was flagged as explicit by Discord's content scanning.
        const CONTAINS_EXPLICIT_CONTENT = 1 << 4;
        /// This attachment is an animated image.
        const IS_ANIMATED = 1 << 5;
        /// This attachment was flagged as gore by Discord's content scanning.
        const CONTAINS_GORE_CONTENT = 1 << 6;
        /// This attachment was flagged as self-harm by Discord's content scanning.
        const CONTAINS_SELF_HARM_CONTENT = 1 << 7;
    }
}

/// A channel mentioned in a message.
///
/// See <https://docs.discord.com/developers/resources/message#channel-mention-object-channel-mention-structure>
#[discord_type]
pub struct ApiChannelMention {
    /// Id of the channel.
    pub id: ChannelId,
    /// Id of the guild containing the channel.
    pub guild_id: GuildId,
    /// The [type of channel](https://docs.discord.com/developers/resources/channel#channel-object-channel-types).
    #[serde(rename = "type")]
    pub kind: ChannelType,
    /// The name of the channel.
    pub name: String,
}

/// The type of mentions to parse from the content of a message.
///
/// See <https://docs.discord.com/developers/resources/message#allowed-mentions-object-allowed-mention-types>
#[discord_str_enum]
pub enum AllowedMentionType {
    /// Controls role mentions.
    Roles,
    /// Controls user mentions.
    Users,
    /// Controls @everyone and @here mentions.
    Everyone,
}

/// The role subscription purchase or renewal that prompted a message.
///
/// See <https://docs.discord.com/developers/resources/message#role-subscription-data-object-role-subscription-data-object-structure>
#[discord_type]
pub struct ApiRoleSubscriptionData {
    /// The id of the sku and listing that the user is subscribed to.
    pub role_subscription_listing_id: SkuId,
    /// The name of the tier that the user is subscribed to.
    pub tier_name: String,
    /// The cumulative number of months that the user has been subscribed for.
    pub total_months_subscribed: u32,
    /// Whether this notification is for a renewal rather than a new purchase.
    pub is_renewal: bool,
}

/// A pinned message.
///
/// See <https://docs.discord.com/developers/resources/message#message-pin-object-message-pin-object-structure>
#[discord_type]
pub struct ApiMessagePin {
    /// The time the message was pinned.
    pub pinned_at: Timestamp,
    /// The pinned message.
    pub message: ApiMessage,
}

/// A custom client-side theme shared via a message.
///
/// See <https://docs.discord.com/developers/resources/message#shared-client-theme-object-shared-client-theme-object-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiSharedClientTheme {
    /// The hexadecimal-encoded colors of the theme (max of 5).
    pub colors: Vec<String>,
    /// The direction of the theme's colors (max of 360).
    pub gradient_angle: u16,
    /// The intensity of the theme's colors (max of 100).
    pub base_mix: u8,
    /// The mode of the theme.
    pub base_theme: Option<BaseThemeType>,
}

/// The mode of an [`ApiSharedClientTheme`].
///
/// See <https://docs.discord.com/developers/resources/message#base-theme-types>
#[discord_enum(u8)]
pub enum BaseThemeType {
    /// Equivalent to [`BaseThemeType::Dark`].
    Unset = 0,
    Dark = 1,
    Light = 2,
    Darker = 3,
    Midnight = 4,
}

/// Which mentions of a message notify.
///
/// `parse` is mutually exclusive with the other fields. An empty value suppresses all mentions.
///
/// See <https://docs.discord.com/developers/resources/message#allowed-mentions-object-default-settings-for-allowed-mentions>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestAllowedMentions {
    /// An array of [`AllowedMentionType`] to parse from the content.
    pub parse: Option<Vec<AllowedMentionType>>,
    /// Array of role ids to mention, max 100.
    pub roles: Option<Vec<RoleId>>,
    /// Array of user ids to mention, max 100.
    pub users: Option<Vec<UserId>>,
    /// For replies, whether to mention the author of the message being replied to, defaults to false.
    pub replied_user: Option<bool>,
}

impl RestAllowedMentions {
    /// No mentions allowed.
    ///
    /// Helper. Equivalents of `RestAllowedMentions::new().parse(Vec::new())`.
    pub fn none() -> Self {
        RestAllowedMentions::new().parse(Vec::<AllowedMentionType>::new())
    }
}

/// The message to reply to or to forward.
///
/// See <https://docs.discord.com/developers/resources/message#message-reference-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestMessageReference {
    /// Id of the originating message.
    pub message_id: MessageId,
    /// [Type of reference](https://docs.discord.com/developers/resources/message#message-reference-types).
    ///
    /// If `type` is unset, `DEFAULT` can be assumed in order to match the behavior before message reference had types.
    #[serde(rename = "type")]
    pub kind: Option<MessageReferenceType>,
    /// Id of the originating message's channel.
    ///
    /// `channel_id` is optional when creating a reply, but will always be present when receiving an event/response that includes this data model. **Required for forwards.**
    pub channel_id: Option<ChannelId>,
    /// Id of the originating message's guild.
    pub guild_id: Option<GuildId>,
    /// When sending, whether to error if the referenced message doesn't exist instead of sending as a normal (non-reply) message, default true.
    pub fail_if_not_exists: Option<bool>,
}

/// An attachment to add to a message, or to keep when editing it.
///
/// See <https://docs.discord.com/developers/resources/message#attachment-object-attachment-request-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestAttachment {
    /// Attachment id, for new attachments this must match the `n` in `files[n]`.
    pub id: AttachmentId,
    /// Name of file attached.
    pub filename: Option<String>,
    /// The title of the file.
    pub title: Option<String>,
    /// Description (alt text) for the file (max 1024 characters).
    pub description: Option<String>,
    /// The duration of the audio or video file (required for voice messages).
    pub duration_secs: Option<f64>,
    /// Base64 encoded bytearray representing a sampled waveform (required for voice messages).
    pub waveform: Option<String>,
    /// Whether the attachment should be marked as a spoiler and blurred until clicked, this sets the `IS_SPOILER` attachment flag.
    pub is_spoiler: Option<bool>,
}

/// Explicit permissions of a role or member, to create or update a channel.
///
/// See <https://docs.discord.com/developers/resources/channel#overwrite-object-overwrite-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestOverwrite {
    /// Role or user id.
    pub id: AnyId,
    /// Either 0 (role) or 1 (member).
    #[serde(rename = "type")]
    pub kind: OverwriteType,
    /// Permission bit set.
    pub allow: Option<Permissions>,
    /// Permission bit set.
    pub deny: Option<Permissions>,
}

/// A tag to create or update in a forum or media channel.
///
/// See <https://docs.discord.com/developers/resources/channel#forum-tag-object-forum-tag-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestForumTag {
    /// The name of the tag (0-20 characters).
    pub name: String,
    /// The id of the tag, to keep an existing one.
    pub id: Option<ForumTagId>,
    /// Whether this tag can only be added to or removed from threads by a member with the `MANAGE_THREADS` permission.
    pub moderated: Option<bool>,
    /// The id of a guild's custom emoji.
    ///
    /// At most one of `emoji_id` and `emoji_name` may be set to a non-null value.
    pub emoji_id: Option<EmojiId>,
    /// The unicode character of the emoji.
    ///
    /// At most one of `emoji_id` and `emoji_name` may be set to a non-null value.
    pub emoji_name: Option<String>,
}

/// Body of [`Route::UpdateChannel`](crate::v10::routes::Route::UpdateChannel).
///
/// Which fields can be set depends on the type of the channel:
/// - Group DM: `name` and `icon`,
///   see <https://docs.discord.com/developers/resources/channel#modify-channel-json-params-group-dm>
/// - Thread: `name`, `archived`, `auto_archive_duration`, `locked`, `invitable`,
///   `rate_limit_per_user`, `flags` and `applied_tags`,
///   see <https://docs.discord.com/developers/resources/channel#modify-channel-json-params-thread>
/// - Guild channel: the others.
///
/// See <https://docs.discord.com/developers/resources/channel#modify-channel-json-params-guild-channel>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateChannelBody {
    /// 1-100 character channel name.
    pub name: Option<String>,
    /// Base64 encoded icon. Only for group DMs.
    pub icon: Option<String>,
    /// The [type of channel](https://docs.discord.com/developers/resources/channel#channel-object-channel-types); only conversion between text and announcement is supported and only in guilds with the "NEWS" feature.
    ///
    /// Channel types: Text, Announcement.
    #[serde(rename = "type")]
    pub kind: Option<ChannelType>,
    /// The position of the channel in the left-hand listing (channels with the same position are sorted by id).
    pub position: Option<Option<i32>>,
    /// 0-1024 character channel topic (0-4096 characters for `GUILD_FORUM` and `GUILD_MEDIA` channels).
    ///
    /// Channel types: Text, Announcement, Forum, Media.
    pub topic: Option<Option<String>>,
    /// Whether the channel is [age-restricted](https://support.discord.com/hc/en-us/articles/115000084051).
    ///
    /// Channel types: Text, Voice, Announcement, Stage, Forum, Media.
    pub nsfw: Option<Option<bool>>,
    /// Amount of seconds a user has to wait before sending another message (0-21600); bots, as well as users with the permission `BYPASS_SLOWMODE`, are unaffected.
    ///
    /// Channel types: Text, Voice, Stage, Forum, Media.
    pub rate_limit_per_user: Option<Option<u32>>,
    /// The bitrate (in bits per second) of the voice or stage channel; min 8000.
    ///
    /// Channel types: Voice, Stage.
    ///
    /// For voice channels, normal servers can set bitrate up to 96000, servers with Boost level 1 can set up to 128000, servers with Boost level 2 can set up to 256000, and servers with Boost level 3 or the `VIP_REGIONS` [guild feature](https://docs.discord.com/developers/resources/guild#guild-object-guild-features) can set up to 384000. For stage channels, bitrate can be set up to 64000.
    pub bitrate: Option<Option<u32>>,
    /// The user limit of the voice or stage channel, max 99 for voice channels and 10,000 for stage channels (0 refers to no limit).
    ///
    /// Channel types: Voice, Stage.
    pub user_limit: Option<Option<u32>>,
    /// Channel or category-specific permissions.
    ///
    /// In each overwrite object, the `allow` and `deny` keys can be omitted or set to `null`, which both default to `"0"`.
    pub permission_overwrites: Option<Option<Vec<RestOverwrite>>>,
    /// Id of the new parent category for a channel.
    ///
    /// Channel types: Text, Voice, Announcement, Stage, Forum, Media.
    pub parent_id: Option<Option<ChannelId>>,
    /// Channel [voice region](https://docs.discord.com/developers/resources/voice#voice-region-object) id, automatic when set to null.
    ///
    /// Channel types: Voice, Stage.
    pub rtc_region: Option<Option<String>>,
    /// The camera [video quality mode](https://docs.discord.com/developers/resources/channel#channel-object-video-quality-modes) of the voice channel.
    ///
    /// Channel types: Voice, Stage.
    pub video_quality_mode: Option<Option<VideoQualityMode>>,
    /// The default duration that the clients use (not the API) for newly created threads in the channel, in minutes, to automatically archive the thread after recent activity.
    ///
    /// Channel types: Text, Announcement, Forum, Media.
    pub default_auto_archive_duration: Option<Option<ThreadAutoArchiveDuration>>,
    /// [Channel flags](https://docs.discord.com/developers/resources/channel#channel-object-channel-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field).
    ///
    /// Channel types: Text, Voice, Announcement, Forum, Media.
    pub flags: Option<ChannelFlags>,
    /// The set of tags that can be used in a `GUILD_FORUM` or a `GUILD_MEDIA` channel; limited to 20.
    ///
    /// Channel types: Forum, Media.
    pub available_tags: Option<Vec<RestForumTag>>,
    /// The emoji to show in the add reaction button on a thread in a `GUILD_FORUM` or a `GUILD_MEDIA` channel.
    ///
    /// Channel types: Forum, Media.
    pub default_reaction_emoji: Option<Option<ApiDefaultReaction>>,
    /// The initial `rate_limit_per_user` to set on newly created threads in a channel. this field is copied to the thread at creation time and does not live update.
    ///
    /// Channel types: Text, Forum, Media.
    pub default_thread_rate_limit_per_user: Option<u32>,
    /// The [default sort order type](https://docs.discord.com/developers/resources/channel#channel-object-sort-order-types) used to order posts in `GUILD_FORUM` and `GUILD_MEDIA` channels.
    ///
    /// Channel types: Forum, Media.
    pub default_sort_order: Option<Option<SortOrderType>>,
    /// The [default forum layout type](https://docs.discord.com/developers/resources/channel#channel-object-forum-layout-types) used to display posts in `GUILD_FORUM` channels.
    ///
    /// Channel types: Forum.
    pub default_forum_layout: Option<ForumLayoutType>,
    /// Whether the thread is archived. Only for threads.
    pub archived: Option<bool>,
    /// The thread will stop showing in the channel list after this duration of inactivity. Only for threads.
    pub auto_archive_duration: Option<ThreadAutoArchiveDuration>,
    /// Whether the thread is locked; when a thread is locked, only users with `MANAGE_THREADS` can unarchive it. Only for threads.
    pub locked: Option<bool>,
    /// Whether non-moderators can add other non-moderators to a thread. Only for private threads.
    pub invitable: Option<bool>,
    /// The IDs of the set of tags that have been applied to a thread in a `GUILD_FORUM` or a `GUILD_MEDIA` channel; limited to 5. Only for threads.
    pub applied_tags: Option<Vec<ForumTagId>>,
}

/// Query string of [`Route::GetChannelMemberPermissions`](crate::v10::routes::Route::GetChannelMemberPermissions).
///
/// See <https://docs.discord.com/developers/resources/channel#get-channel-member-permissions-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetChannelMemberPermissionsQuery {
    /// Whether to apply [implicit permission masking](https://docs.discord.com/developers/topics/permissions#implicit-permissions) for missing `VIEW_CHANNEL` or voice/stage `CONNECT`. Not applied when the target member is a bot.
    ///
    /// Defaults to `true`.
    pub implicit: Option<bool>,
}

/// Query string of [`Route::GetChannelRolePermissions`](crate::v10::routes::Route::GetChannelRolePermissions).
///
/// See <https://docs.discord.com/developers/resources/channel#get-channel-role-permissions-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetChannelRolePermissionsQuery {
    /// Whether to apply [implicit permission masking](https://docs.discord.com/developers/topics/permissions#implicit-permissions) for missing `VIEW_CHANNEL` or voice/stage `CONNECT`.
    ///
    /// Defaults to `true`.
    pub implicit: Option<bool>,
}

/// Response of [`Route::GetChannelMemberPermissions`](crate::v10::routes::Route::GetChannelMemberPermissions).
///
/// See <https://docs.discord.com/developers/resources/channel#get-channel-member-permissions-permissions-response>
#[discord_type]
pub struct RestGetChannelMemberPermissionsResponse {
    /// The computed permissions.
    pub permissions: Permissions,
}

/// Response of [`Route::GetChannelRolePermissions`](crate::v10::routes::Route::GetChannelRolePermissions).
///
/// See <https://docs.discord.com/developers/resources/channel#get-channel-role-permissions-permissions-response>
#[discord_type]
pub struct RestGetChannelRolePermissionsResponse {
    /// The computed permissions.
    pub permissions: Permissions,
}

/// Body of [`Route::UpdateVoiceChannelStatus`](crate::v10::routes::Route::UpdateVoiceChannelStatus).
///
/// See <https://docs.discord.com/developers/resources/channel#set-voice-channel-status>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateVoiceChannelStatusBody {
    /// New voice channel status (up to 500 characters), `None` to remove it.
    #[nullable]
    pub status: Option<String>,
}

/// Body of [`Route::SetChannelPermissionOverwrite`](crate::v10::routes::Route::SetChannelPermissionOverwrite).
///
/// See <https://docs.discord.com/developers/resources/channel#edit-channel-permissions-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestSetChannelPermissionOverwriteBody {
    /// The bitwise value of all allowed permissions (default `"0"`).
    pub allow: Option<Permissions>,
    /// The bitwise value of all disallowed permissions (default `"0"`).
    pub deny: Option<Permissions>,
    /// 0 for a role or 1 for a member.
    #[serde(rename = "type")]
    pub kind: OverwriteType,
}

/// Body of [`Route::CreateChannelInvite`](crate::v10::routes::Route::CreateChannelInvite).
///
/// `target_users_file` is a file, so it is not part of this type.
///
/// See <https://docs.discord.com/developers/resources/channel#create-channel-invite-jsonform-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateChannelInviteBody {
    /// Duration of invite in seconds before expiry, or 0 for never. between 0 and 604800 (7 days).
    ///
    /// Defaults to 86400 (24 hours).
    pub max_age: Option<u32>,
    /// Max number of uses or 0 for unlimited. between 0 and 100.
    ///
    /// Defaults to `0`.
    pub max_uses: Option<u8>,
    /// Whether this invite only grants temporary membership.
    ///
    /// Defaults to `false`.
    pub temporary: Option<bool>,
    /// If true, don't try to reuse a similar invite (useful for creating many unique one time use invites).
    ///
    /// Defaults to `false`.
    pub unique: Option<bool>,
    /// The [type of target](https://docs.discord.com/developers/resources/invite#invite-object-invite-target-types) for this voice channel invite.
    pub target_type: Option<InviteTargetType>,
    /// The id of the user whose stream to display for this invite, required if `target_type` is 1, the user must be streaming in the channel.
    pub target_user_id: Option<UserId>,
    /// The id of the embedded application to open for this invite, required if `target_type` is 2, the application must have the `EMBEDDED` flag.
    pub target_application_id: Option<ApplicationId>,
    /// An array of IDs of all users able to see and accept this invite. Max of 1000 IDs.
    ///
    /// `target_user_ids` and `target_users_file` are mutually exclusive, only one can be sent at a time.
    pub target_user_ids: Option<Vec<UserId>>,
    /// The role ID(s) for [roles](https://docs.discord.com/developers/topics/permissions#role-object) in the guild given to the users that accept this invite.
    ///
    /// Requires the `MANAGE_ROLES` permission and cannot assign roles with higher permissions than the sender.
    pub role_ids: Option<Vec<RoleId>>,
}

/// Body of [`Route::FollowChannel`](crate::v10::routes::Route::FollowChannel).
///
/// See <https://docs.discord.com/developers/resources/channel#follow-announcement-channel-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestFollowChannelBody {
    /// Id of target channel.
    pub webhook_channel_id: ChannelId,
}

/// Body of [`Route::AddGroupDmUser`](crate::v10::routes::Route::AddGroupDmUser).
///
/// See <https://docs.discord.com/developers/resources/channel#group-dm-add-recipient-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestAddGroupDmUserBody {
    /// Access token of a user that has granted your app the `gdm.join` scope.
    pub access_token: String,
    /// Nickname of the user being added.
    pub nick: Option<String>,
}

/// Body of [`Route::CreateThreadFromMessage`](crate::v10::routes::Route::CreateThreadFromMessage).
///
/// See <https://docs.discord.com/developers/resources/channel#start-thread-from-message-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateThreadFromMessageBody {
    /// 1-100 character channel name.
    pub name: String,
    /// The thread will stop showing in the channel list after `auto_archive_duration` minutes of inactivity, can be set to: 60, 1440, 4320, 10080.
    pub auto_archive_duration: Option<ThreadAutoArchiveDuration>,
    /// Amount of seconds a user has to wait before sending another message (0-21600).
    pub rate_limit_per_user: Option<u32>,
}

/// Body of [`Route::CreateThread`](crate::v10::routes::Route::CreateThread), for a thread that is not in a forum or media channel.
///
/// See <https://docs.discord.com/developers/resources/channel#start-thread-without-message-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateThreadBody {
    /// 1-100 character channel name.
    pub name: String,
    /// The thread will stop showing in the channel list after `auto_archive_duration` minutes of inactivity, can be set to: 60, 1440, 4320, 10080.
    pub auto_archive_duration: Option<ThreadAutoArchiveDuration>,
    /// The [type of thread](https://docs.discord.com/developers/resources/channel#channel-object-channel-types) to create.
    ///
    /// `type` currently defaults to `PRIVATE_THREAD` in order to match the behavior when thread documentation was first published. In a future API version this will be changed to be a required field, with no default.
    #[serde(rename = "type")]
    pub kind: Option<ChannelType>,
    /// Whether non-moderators can add other non-moderators to a thread; only available when creating a private thread.
    pub invitable: Option<bool>,
    /// Amount of seconds a user has to wait before sending another message (0-21600).
    pub rate_limit_per_user: Option<u32>,
}

/// Body of [`Route::CreateThread`](crate::v10::routes::Route::CreateThread), for a thread in a forum or media channel.
///
/// See <https://docs.discord.com/developers/resources/channel#start-thread-in-forum-or-media-channel-jsonform-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateForumThreadBody {
    /// 1-100 character channel name.
    pub name: String,
    /// Contents of the first message in the forum/media thread.
    pub message: RestForumThreadMessage,
    /// Duration in minutes to automatically archive the thread after recent activity, can be set to: 60, 1440, 4320, 10080.
    pub auto_archive_duration: Option<ThreadAutoArchiveDuration>,
    /// Amount of seconds a user has to wait before sending another message (0-21600).
    pub rate_limit_per_user: Option<u32>,
    /// The IDs of the set of tags that have been applied to a thread in a `GUILD_FORUM` or a `GUILD_MEDIA` channel.
    pub applied_tags: Option<Vec<ForumTagId>>,
}

/// The first message of a [`RestCreateForumThreadBody`].
///
/// See <https://docs.discord.com/developers/resources/channel#start-thread-in-forum-or-media-channel-forum-and-media-thread-message-params-object>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestForumThreadMessage {
    /// Message contents (up to 2000 characters).
    ///
    /// At least one of `content`, `embeds`, `sticker_ids`, `components`, or `files[n]` is required.
    pub content: Option<String>,
    /// Up to 10 `rich` embeds (up to 6000 characters).
    ///
    /// At least one of `content`, `embeds`, `sticker_ids`, `components`, or `files[n]` is required.
    pub embeds: Option<Vec<ApiEmbed>>,
    /// Allowed mentions for the message.
    pub allowed_mentions: Option<RestAllowedMentions>,
    /// Components to include with the message.
    ///
    /// At least one of `content`, `embeds`, `sticker_ids`, `components`, or `files[n]` is required.
    pub components: Option<Vec<ApiComponent>>,
    /// IDs of up to 3 [stickers](https://docs.discord.com/developers/resources/sticker#sticker-object) in the server to send in the message.
    ///
    /// At least one of `content`, `embeds`, `sticker_ids`, `components`, or `files[n]` is required.
    pub sticker_ids: Option<Vec<StickerId>>,
    /// Metadata for the attachments. See [Uploading Files](https://docs.discord.com/developers/reference#uploading-files).
    pub attachments: Option<Vec<RestAttachment>>,
    /// [Message flags](https://docs.discord.com/developers/resources/message#message-object-message-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field) (only `SUPPRESS_EMBEDS`, `SUPPRESS_NOTIFICATIONS`, and `IS_COMPONENTS_V2` can be set).
    pub flags: Option<MessageFlags>,
}

/// Response of [`Route::CreateThread`](crate::v10::routes::Route::CreateThread), for a thread in a forum or media channel.
///
/// See <https://docs.discord.com/developers/resources/channel#start-thread-in-forum-or-media-channel>
#[discord_type]
pub struct RestCreateForumThreadResponse {
    /// The created thread.
    #[serde(flatten)]
    pub channel: ApiChannel,
    /// The first message of the thread.
    pub message: ApiMessage,
}

/// Query string of [`Route::GetThreadMember`](crate::v10::routes::Route::GetThreadMember).
///
/// See <https://docs.discord.com/developers/resources/channel#get-thread-member-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetThreadMemberQuery {
    /// Whether to include a [guild member](https://docs.discord.com/developers/resources/guild#guild-member-object) object for the thread member.
    pub with_member: Option<bool>,
}

/// Query string of [`Route::ListThreadMembers`](crate::v10::routes::Route::ListThreadMembers).
///
/// See <https://docs.discord.com/developers/resources/channel#list-thread-members-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListThreadMembersQuery {
    /// Whether to include a [guild member](https://docs.discord.com/developers/resources/guild#guild-member-object) object for each thread member.
    pub with_member: Option<bool>,
    /// Get thread members after this user ID.
    pub after: Option<UserId>,
    /// Max number of thread members to return (1-100). Defaults to 100.
    pub limit: Option<u8>,
}

/// Query string of [`Route::ListPublicArchivedThreads`](crate::v10::routes::Route::ListPublicArchivedThreads), which returns an [`ApiArchivedThreadList`].
///
/// See <https://docs.discord.com/developers/resources/channel#list-public-archived-threads-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListPublicArchivedThreadsQuery {
    /// Returns threads archived before this timestamp.
    pub before: Option<Timestamp>,
    /// Optional maximum number of threads to return.
    pub limit: Option<u8>,
}

/// Query string of [`Route::ListPrivateArchivedThreads`](crate::v10::routes::Route::ListPrivateArchivedThreads), which returns an [`ApiArchivedThreadList`].
///
/// See <https://docs.discord.com/developers/resources/channel#list-private-archived-threads-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListPrivateArchivedThreadsQuery {
    /// Returns threads archived before this timestamp.
    pub before: Option<Timestamp>,
    /// Optional maximum number of threads to return.
    pub limit: Option<u8>,
}

/// Query string of [`Route::ListMyPrivateArchivedThreads`](crate::v10::routes::Route::ListMyPrivateArchivedThreads), which returns an [`ApiArchivedThreadList`].
///
/// See <https://docs.discord.com/developers/resources/channel#list-joined-private-archived-threads-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListMyPrivateArchivedThreadsQuery {
    /// Returns threads before this id.
    pub before: Option<ChannelId>,
    /// Optional maximum number of threads to return.
    pub limit: Option<u8>,
}

/// Query string of [`Route::ListMessages`](crate::v10::routes::Route::ListMessages).
///
/// `around`, `before` and `after` are mutually exclusive.
///
/// See <https://docs.discord.com/developers/resources/message#get-channel-messages-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListMessagesQuery {
    /// Get messages around this message ID.
    pub around: Option<MessageId>,
    /// Get messages before this message ID.
    pub before: Option<MessageId>,
    /// Get messages after this message ID.
    pub after: Option<MessageId>,
    /// Max number of messages to return (1-100).
    ///
    /// Defaults to `50`.
    pub limit: Option<u8>,
}

/// Query string of [`Route::GuildSearch`](crate::v10::routes::Route::GuildSearch).
///
/// See <https://docs.discord.com/developers/resources/message#search-guild-messages-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGuildSearchQuery {
    /// Max number of messages to return (1-25, default 25).
    pub limit: Option<u8>,
    /// Number to offset the returned messages by (max 9975).
    pub offset: Option<u16>,
    /// Get messages before this message ID.
    pub max_id: Option<MessageId>,
    /// Get messages after this message ID.
    pub min_id: Option<MessageId>,
    /// Max number of words to skip between matching tokens in the search `content` (max 100, default 2).
    pub slop: Option<u8>,
    /// Filter messages by content (max 1024 characters).
    pub content: Option<String>,
    /// Filter messages by these channels (max 500).
    pub channel_id: Option<Vec<ChannelId>>,
    /// Filter messages by [author type](https://docs.discord.com/developers/resources/message#search-guild-messages-author-types).
    pub author_type: Option<Vec<MessageSearchAuthorType>>,
    /// Filter messages by these authors (max 100).
    pub author_id: Option<Vec<UserId>>,
    /// Filter messages that mention these users (max 100).
    pub mentions: Option<Vec<UserId>>,
    /// Filter messages that mention these roles (max 100).
    pub mentions_role_id: Option<Vec<RoleId>>,
    /// Filter messages that do or do not mention @everyone.
    pub mention_everyone: Option<bool>,
    /// Filter messages that reply to these users (max 100).
    pub replied_to_user_id: Option<Vec<UserId>>,
    /// Filter messages that reply to these messages (max 100).
    pub replied_to_message_id: Option<Vec<MessageId>>,
    /// Filter messages by whether they are or are not pinned.
    pub pinned: Option<bool>,
    /// Filter messages by whether or not they [have specific things](https://docs.discord.com/developers/resources/message#search-guild-messages-search-has-types).
    pub has: Option<Vec<MessageSearchHasType>>,
    /// Filter messages by [embed type](https://docs.discord.com/developers/resources/message#search-guild-messages-search-embed-types).
    pub embed_type: Option<Vec<MessageSearchEmbedType>>,
    /// Filter messages by embed provider (case-sensitive, e.g. `Tenor`) (max 256 characters, max 100).
    pub embed_provider: Option<Vec<String>>,
    /// Filter messages by link hostname (e.g. `discordapp.com`) (max 256 characters, max 100).
    pub link_hostname: Option<Vec<String>>,
    /// Filter messages by attachment filename (max 1024 characters, max 100).
    pub attachment_filename: Option<Vec<String>>,
    /// Filter messages by attachment extension (e.g. `txt`) (max 256 characters, max 100).
    pub attachment_extension: Option<Vec<String>>,
    /// The [sorting algorithm](https://docs.discord.com/developers/resources/message#search-guild-messages-search-sort-modes) to use.
    ///
    /// Sort order is not respected when sorting by relevance.
    pub sort_by: Option<MessageSearchSortMode>,
    /// The direction to sort (`asc` or `desc`, default `desc`).
    ///
    /// Sort order is not respected when sorting by relevance.
    pub sort_order: Option<MessageSearchSortOrder>,
    /// Whether to include results from age-restricted channels (default false).
    pub include_nsfw: Option<bool>,
}

/// Filters messages by the type of their author.
///
/// See <https://docs.discord.com/developers/resources/message#search-guild-messages-author-types>
#[discord_str_enum]
pub enum MessageSearchAuthorType {
    /// Return messages sent by user accounts.
    User,
    /// Don't return messages sent by user accounts.
    #[value = "-user"]
    NotUser,
    /// Return messages sent by bot accounts.
    Bot,
    /// Don't return messages sent by bot accounts.
    #[value = "-bot"]
    NotBot,
    /// Return messages sent by webhooks.
    Webhook,
    /// Don't return messages sent by webhooks.
    #[value = "-webhook"]
    NotWebhook,
}

/// Filters messages by whether or not they have specific things.
///
/// See <https://docs.discord.com/developers/resources/message#search-guild-messages-search-has-types>
#[discord_str_enum]
pub enum MessageSearchHasType {
    /// Return messages that have an image.
    Image,
    /// Don't return messages that have an image.
    #[value = "-image"]
    NotImage,
    /// Return messages that have a sound attachment.
    Sound,
    /// Don't return messages that have a sound attachment.
    #[value = "-sound"]
    NotSound,
    /// Return messages that have a video.
    Video,
    /// Don't return messages that have a video.
    #[value = "-video"]
    NotVideo,
    /// Return messages that have an attachment.
    File,
    /// Don't return messages that have an attachment.
    #[value = "-file"]
    NotFile,
    /// Return messages that have a sent sticker.
    Sticker,
    /// Don't return messages that have a sent sticker.
    #[value = "-sticker"]
    NotSticker,
    /// Return messages that have an embed.
    Embed,
    /// Don't return messages that have an embed.
    #[value = "-embed"]
    NotEmbed,
    /// Return messages that have a link.
    Link,
    /// Don't return messages that have a link.
    #[value = "-link"]
    NotLink,
    /// Return messages that have a poll.
    Poll,
    /// Don't return messages that have a poll.
    #[value = "-poll"]
    NotPoll,
    /// Return messages that have a forwarded message.
    Snapshot,
    /// Don't return messages that have a forwarded message.
    #[value = "-snapshot"]
    NotSnapshot,
}

/// Filters messages by embed type, which are not the same as [`EmbedType`](crate::v10::embeds::EmbedType).
///
/// See <https://docs.discord.com/developers/resources/message#search-guild-messages-search-embed-types>
#[discord_str_enum]
pub enum MessageSearchEmbedType {
    /// Return messages that have an image embed.
    Image,
    /// Return messages that have a video embed.
    Video,
    /// Return messages that have a gifv embed.
    ///
    /// Messages sent before February 24, 2026 may not be properly indexed under the `gif` embed type.
    Gif,
    /// Return messages that have a sound embed.
    Sound,
    /// Return messages that have an article embed.
    Article,
}

/// The sorting algorithm of a message search.
///
/// See <https://docs.discord.com/developers/resources/message#search-guild-messages-search-sort-modes>
#[discord_str_enum]
pub enum MessageSearchSortMode {
    /// Sort by the message creation time (default).
    Timestamp,
    /// Sort by the relevance of the message to the search query.
    Relevance,
}

/// The direction to sort a message search.
///
/// See <https://docs.discord.com/developers/resources/message#search-guild-messages-query-string-params>
#[discord_str_enum]
pub enum MessageSearchSortOrder {
    Asc,
    Desc,
}

/// Response of [`Route::GuildSearch`](crate::v10::routes::Route::GuildSearch).
///
/// See <https://docs.discord.com/developers/resources/message#search-guild-messages>
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
#[serde(untagged)]
pub enum RestGuildSearchResponse {
    /// The result of the search.
    Result(ApiMessageSearchResult),
    /// The guild is not indexed yet, the request must be retried later.
    IndexNotReady(ApiMessageSearchIndexNotReady),
}

/// The result of a message search.
///
/// See <https://docs.discord.com/developers/resources/message#search-guild-messages-response-body>
#[discord_type]
pub struct ApiMessageSearchResult {
    /// Whether the guild is undergoing a deep historical indexing operation.
    pub doing_deep_historical_index: bool,
    /// The number of documents that have been indexed during the current index operation, if any.
    pub documents_indexed: Option<u64>,
    /// The total number of results that match the query.
    pub total_results: u64,
    /// A nested array of messages that match the query.
    ///
    /// The nested array was used to provide surrounding context to search results. However, surrounding context is no longer returned.
    pub messages: Vec<Vec<ApiMessage>>,
    /// The threads that contain the returned messages.
    pub threads: Option<Vec<ApiChannel>>,
    /// A thread member object for each returned thread the current user has joined.
    pub members: Option<Vec<ApiThreadMember>>,
}

/// Sent instead of an [`ApiMessageSearchResult`] when the searched entity is not indexed yet.
///
/// See <https://docs.discord.com/developers/resources/message#search-guild-messages>
#[discord_type]
pub struct ApiMessageSearchIndexNotReady {
    /// Human readable description of the error.
    pub message: String,
    /// The error code.
    pub code: u32,
    /// The number of documents that have been indexed during the current index operation.
    pub documents_indexed: u64,
    /// The number of seconds to wait before retrying. If `0`, retry after a short delay.
    pub retry_after: f64,
}

/// Body of [`Route::CreateMessage`](crate::v10::routes::Route::CreateMessage).
///
/// Files are sent next to this body, which is then the `payload_json` field of the form.
///
/// See <https://docs.discord.com/developers/resources/message#create-message-json/form-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateMessageBody {
    /// Message contents (up to 2000 characters).
    ///
    /// At least one of `content`, `embeds`, `sticker_ids`, `components`, `files[n]`, `poll`, or `shared_client_theme` is required. When forwarding a message, only `message_reference` is required.
    pub content: Option<String>,
    /// Can be used to verify a message was sent (up to 25 characters). Value will appear in the [Message Create event](https://docs.discord.com/developers/events/gateway-events#message-create).
    pub nonce: Option<MessageNonce>,
    /// `true` if this is a TTS message.
    pub tts: Option<bool>,
    /// Up to 10 `rich` embeds (up to 6000 characters).
    ///
    /// At least one of `content`, `embeds`, `sticker_ids`, `components`, `files[n]`, `poll`, or `shared_client_theme` is required. When forwarding a message, only `message_reference` is required.
    pub embeds: Option<Vec<ApiEmbed>>,
    /// Allowed mentions for the message.
    pub allowed_mentions: Option<RestAllowedMentions>,
    /// Include to make your message a reply or a forward.
    ///
    /// At least one of `content`, `embeds`, `sticker_ids`, `components`, `files[n]`, `poll`, or `shared_client_theme` is required. When forwarding a message, only `message_reference` is required.
    pub message_reference: Option<RestMessageReference>,
    /// Components to include with the message.
    ///
    /// At least one of `content`, `embeds`, `sticker_ids`, `components`, `files[n]`, `poll`, or `shared_client_theme` is required. When forwarding a message, only `message_reference` is required.
    pub components: Option<Vec<ApiComponent>>,
    /// IDs of up to 3 [stickers](https://docs.discord.com/developers/resources/sticker#sticker-object) in the server to send in the message.
    ///
    /// At least one of `content`, `embeds`, `sticker_ids`, `components`, `files[n]`, `poll`, or `shared_client_theme` is required. When forwarding a message, only `message_reference` is required.
    pub sticker_ids: Option<Vec<StickerId>>,
    /// Metadata for the attachments. See [Uploading Files](https://docs.discord.com/developers/reference#uploading-files).
    pub attachments: Option<Vec<RestAttachment>>,
    /// [Message flags](https://docs.discord.com/developers/resources/message#message-object-message-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field) (only `SUPPRESS_EMBEDS`, `SUPPRESS_NOTIFICATIONS`, `IS_VOICE_MESSAGE`, and `IS_COMPONENTS_V2` can be set).
    ///
    /// When the flag `IS_COMPONENTS_V2` is set, the message can only contain `components`. Providing `content`, `embeds`, `sticker_ids`, `poll`, or `shared_client_theme` will fail with a 400 BAD REQUEST response.
    pub flags: Option<MessageFlags>,
    /// If true and nonce is present, it will be checked for uniqueness in the past few minutes. If another message was created by the same author with the same nonce, that message will be returned and no new message will be created.
    pub enforce_nonce: Option<bool>,
    /// A poll!
    pub poll: Option<RestPoll>,
    /// The custom client-side theme to share via the message.
    pub shared_client_theme: Option<ApiSharedClientTheme>,
}

impl_message_helpers!(RestCreateMessageBody);

/// Query string of [`Route::ListMessageReactionsByEmoji`](crate::v10::routes::Route::ListMessageReactionsByEmoji), which returns a list of [`ApiUser`].
///
/// See <https://docs.discord.com/developers/resources/message#get-reactions-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListMessageReactionsByEmojiQuery {
    /// The [type of reaction](https://docs.discord.com/developers/resources/message#get-reactions-reaction-types).
    ///
    /// Defaults to `0`.
    #[serde(rename = "type")]
    pub kind: Option<ReactionType>,
    /// Get users after this user ID.
    pub after: Option<UserId>,
    /// Max number of users to return (1-100).
    ///
    /// Defaults to `25`.
    pub limit: Option<u8>,
}

/// Body of [`Route::UpdateMessage`](crate::v10::routes::Route::UpdateMessage).
///
/// Files are sent next to this body, which is then the `payload_json` field of the form.
///
/// See <https://docs.discord.com/developers/resources/message#edit-message-json/form-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateMessageBody {
    /// Message contents (up to 2000 characters).
    pub content: Option<Option<String>>,
    /// Up to 10 `rich` embeds (up to 6000 characters).
    pub embeds: Option<Option<Vec<ApiEmbed>>>,
    /// Edit the [flags](https://docs.discord.com/developers/resources/message#message-object-message-flags) of a message (`SUPPRESS_EMBEDS` and `IS_COMPONENTS_V2` only).
    ///
    /// The `SUPPRESS_EMBEDS` flag can be both set and unset, while the `IS_COMPONENTS_V2` flag can only be set. When the `IS_COMPONENTS_V2` flag is set, any of the used `content`, `embeds`, `sticker_ids`, or `poll` fields must have their values reset to empty. For `content` and `poll` this is `null`. For `embeds` and `sticker_ids` this is `[]`. Failing to do this will result in a 400 BAD REQUEST response.
    pub flags: Option<Option<MessageFlags>>,
    /// Allowed mentions for the message.
    pub allowed_mentions: Option<Option<RestAllowedMentions>>,
    /// Components to include with the message.
    pub components: Option<Option<Vec<ApiComponent>>>,
    /// Attached files to keep and their metadata. See [Uploading Files](https://docs.discord.com/developers/reference#uploading-files).
    pub attachments: Option<Option<Vec<RestAttachment>>>,
}

impl_message_helpers!(nullable RestUpdateMessageBody);

/// Body of [`Route::BulkDeleteMessages`](crate::v10::routes::Route::BulkDeleteMessages).
///
/// See <https://docs.discord.com/developers/resources/message#bulk-delete-messages-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestBulkDeleteMessagesBody {
    /// An array of message ids to delete (2-100).
    pub messages: Vec<MessageId>,
}

/// Query string of [`Route::ListPins`](crate::v10::routes::Route::ListPins).
///
/// See <https://docs.discord.com/developers/resources/message#get-channel-pins-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListPinsQuery {
    /// Get messages pinned before this timestamp.
    pub before: Option<Timestamp>,
    /// Max number of pins to return (1-50).
    ///
    /// Defaults to `50`.
    pub limit: Option<u8>,
}

/// Response of [`Route::ListPins`](crate::v10::routes::Route::ListPins).
///
/// See <https://docs.discord.com/developers/resources/message#get-channel-pins-response-structure>
#[discord_type]
pub struct RestListPinsResponse {
    /// The pinned messages.
    pub items: Vec<ApiMessagePin>,
    /// Whether there are more pins to get.
    pub has_more: bool,
}

/// Query string of [`Route::ThreadSearch`](crate::v10::routes::Route::ThreadSearch). Undocumented.
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestThreadSearchQuery {
    /// Threads whose name matches (max 100 characters).
    pub name: Option<String>,
    /// Max number of words to skip between matching tokens in the search `name` (max 100).
    pub slop: Option<u8>,
    /// Threads with an id greater than this.
    pub min_id: Option<ChannelId>,
    /// Threads with an id less than this.
    pub max_id: Option<ChannelId>,
    /// Threads with these tags.
    pub tag: Option<Vec<ForumTagId>>,
    /// Whether all the tags are required.
    pub tag_setting: Option<ThreadSearchTagSetting>,
    /// Whether the threads are archived.
    pub archived: Option<bool>,
    /// How the threads are sorted.
    pub sort_by: Option<ThreadSearchSortMode>,
    /// The direction to sort.
    pub sort_order: Option<ThreadSearchSortOrder>,
    /// Max number of threads to return (1-25).
    pub limit: Option<u8>,
    /// Number of threads to skip (max 9975).
    pub offset: Option<u16>,
}

/// How the tags of a thread search are matched. Undocumented.
#[discord_str_enum]
pub enum ThreadSearchTagSetting {
    /// Threads must have every tag.
    MatchAll,
    /// Threads must have at least one of the tags.
    MatchSome,
}

/// How the results of a thread search are sorted. Undocumented.
#[discord_str_enum]
pub enum ThreadSearchSortMode {
    Relevance,
    CreationTime,
    LastMessageTime,
    ArchiveTime,
}

/// The direction to sort a thread search. Undocumented.
#[discord_str_enum]
pub enum ThreadSearchSortOrder {
    Asc,
    Desc,
}

/// Response of [`Route::ThreadSearch`](crate::v10::routes::Route::ThreadSearch). Undocumented.
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
#[serde(untagged)]
pub enum RestThreadSearchResponse {
    /// The result of the search.
    Result(ApiThreadSearchResult),
    /// The channel is not indexed yet, the request must be retried later.
    IndexNotReady(ApiMessageSearchIndexNotReady),
}

/// The result of a thread search. Undocumented.
#[discord_type]
pub struct ApiThreadSearchResult {
    /// The threads that match the query.
    pub threads: Vec<ApiChannel>,
    /// A thread member object for each returned thread the current user has joined.
    pub members: Vec<ApiThreadMember>,
    /// Whether there are more threads matching the query.
    pub has_more: bool,
    /// The first message of the threads.
    pub first_messages: Option<Vec<ApiMessage>>,
    /// The total number of results that match the query.
    pub total_results: u64,
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn user() -> Value {
        json!({
            "id": "1",
            "username": "ferris",
            "discriminator": "0",
            "global_name": null,
            "avatar": null
        })
    }

    fn message() -> Value {
        json!({
            "id": "2",
            "channel_id": "3",
            "author": user(),
            "content": "Hello!",
            "timestamp": "2026-01-01T00:00:00Z",
            "edited_timestamp": null,
            "tts": false,
            "mention_everyone": false,
            "mentions": [],
            "mention_roles": [],
            "attachments": [],
            "embeds": [],
            "pinned": false,
            "type": 0
        })
    }

    #[test]
    fn message_round_trips() {
        let value = message();
        let message: ApiMessage = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(message.referenced_message, None);
        // `edited_timestamp: null` is kept and the missing keys are not added
        assert_eq!(serde_json::to_value(message).unwrap(), value);
    }

    #[test]
    fn deleted_referenced_message_is_not_the_same_as_a_missing_one() {
        let mut value = message();
        value["referenced_message"] = Value::Null;

        let message: ApiMessage = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(message.referenced_message, Some(None));
        assert_eq!(serde_json::to_value(message).unwrap(), value);
    }

    #[test]
    fn interaction_metadata_is_nested() {
        let value = json!({
            "id": "1",
            "type": 5,
            "user": user(),
            "authorizing_integration_owners": { "1": "1" },
            "triggering_interaction_metadata": {
                "id": "2",
                "type": 2,
                "user": user(),
                "authorizing_integration_owners": { "1": "1" }
            }
        });

        let metadata: ApiMessageInteractionMetadata =
            serde_json::from_value(value.clone()).unwrap();
        let ApiMessageInteractionMetadata::ModalSubmit(modal) = &metadata else {
            panic!("expected a modal submit, got {metadata:?}");
        };
        assert!(matches!(
            modal.triggering_interaction_metadata,
            ApiMessageInteractionMetadata::ApplicationCommand(_)
        ));
        assert_eq!(serde_json::to_value(&metadata).unwrap(), value);
    }

    #[test]
    fn forum_thread_response_contains_the_channel_and_the_message() {
        let value = json!({ "id": "2", "type": 11, "name": "Post", "message": message() });
        let thread: RestCreateForumThreadResponse = serde_json::from_value(value.clone()).unwrap();

        assert_eq!(thread.channel.kind, ChannelType::PublicThread);
        assert_eq!(thread.message.content, "Hello!");
        assert_eq!(serde_json::to_value(thread).unwrap(), value);
    }

    #[test]
    fn guild_search_response_can_be_not_ready() {
        let ready: RestGuildSearchResponse = serde_json::from_value(json!({
            "doing_deep_historical_index": false,
            "total_results": 1,
            "messages": [[message()]]
        }))
        .unwrap();
        assert!(matches!(ready, RestGuildSearchResponse::Result(_)));

        let not_ready: RestGuildSearchResponse = serde_json::from_value(json!({
            "message": "Index not yet available. Try again later",
            "code": 110_000,
            "documents_indexed": 0,
            "retry_after": 2
        }))
        .unwrap();
        assert!(matches!(
            not_ready,
            RestGuildSearchResponse::IndexNotReady(_)
        ));
    }

    #[test]
    fn create_message_body_only_contains_the_set_fields() {
        let body = RestCreateMessageBody::new()
            .content("Hello!")
            .nonce(7)
            .allowed_mentions(RestAllowedMentions::new().parse([AllowedMentionType::Users]))
            .message_reference(RestMessageReference::new(MessageId::new(1)));

        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            json!({
                "content": "Hello!",
                "nonce": 7,
                "allowed_mentions": { "parse": ["users"] },
                "message_reference": { "message_id": "1" }
            })
        );
        // The builder is optional
        assert_eq!(
            RestCreateMessageBody {
                content: Some("Hello!".into()),
                ..Default::default()
            },
            RestCreateMessageBody::new().content("Hello!")
        );
    }

    #[test]
    fn update_message_body_can_set_null() {
        let body = RestUpdateMessageBody::new().content("edited").null_embeds();
        let value = json!({ "content": "edited", "embeds": null });

        assert_eq!(serde_json::to_value(&body).unwrap(), value);
        assert_eq!(
            serde_json::from_value::<RestUpdateMessageBody>(value).unwrap(),
            body
        );
    }
}
