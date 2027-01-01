//! Guild types.

use jiff::Timestamp;
use rscord_macros::{
    DiscordBuilder, discord_bitflags, discord_enum, discord_str_enum, discord_type,
};
use rscord_snowflake::{
    ApplicationId, ChannelId, EmojiId, GuildId, IntegrationId, JoinRequestId, OnboardingPromptId,
    OnboardingPromptOptionId, RoleId, UserId,
};

use crate::v10::{
    channel::{
        ApiDefaultReaction, ChannelFlags, ChannelType, ForumLayoutType, RestForumTag,
        RestOverwrite, SortOrderType, ThreadAutoArchiveDuration, VideoQualityMode,
    },
    emoji::{ApiEmoji, ApiPartialEmoji},
    oauth2::OAuth2Scope,
    permissions::Permissions,
    role::{ApiRole, ApiRoleColors},
    sticker::ApiSticker,
    user::{ApiAvatarDecorationData, ApiCollectibles, ApiUser, PresenceStatus},
};

/// A Discord guild, often referred to as a "server".
///
/// See <https://docs.discord.com/developers/resources/guild#guild-object-guild-structure>
#[discord_type]
pub struct ApiGuild {
    /// Guild id.
    pub id: GuildId,
    /// Guild name (2-100 characters, excluding trailing and leading whitespace).
    pub name: String,
    /// [Icon hash](https://docs.discord.com/developers/reference#image-formatting).
    #[nullable]
    pub icon: Option<String>,
    /// [Icon hash](https://docs.discord.com/developers/reference#image-formatting), returned when in the template object.
    pub icon_hash: Option<String>,
    /// [Splash hash](https://docs.discord.com/developers/reference#image-formatting).
    #[nullable]
    pub splash: Option<String>,
    /// [Discovery splash hash](https://docs.discord.com/developers/reference#image-formatting); only present for guilds with the "DISCOVERABLE" feature.
    #[nullable]
    pub discovery_splash: Option<String>,
    /// True if [the user](https://docs.discord.com/developers/resources/user#get-current-user-guilds) is the owner of the guild.
    ///
    /// These fields are only sent when using the [GET Current User Guilds](https://docs.discord.com/developers/resources/user#get-current-user-guilds) endpoint and are relative to the requested user.
    pub owner: Option<bool>,
    /// Id of owner.
    pub owner_id: UserId,
    /// Total permissions for [the user](https://docs.discord.com/developers/resources/user#get-current-user-guilds) in the guild (excludes overwrites and [implicit permissions](https://docs.discord.com/developers/topics/permissions#implicit-permissions)).
    ///
    /// These fields are only sent when using the [GET Current User Guilds](https://docs.discord.com/developers/resources/user#get-current-user-guilds) endpoint and are relative to the requested user.
    pub permissions: Option<Permissions>,
    /// Id of afk channel.
    #[nullable]
    pub afk_channel_id: Option<ChannelId>,
    /// Afk timeout in seconds.
    pub afk_timeout: u32,
    /// True if the server widget is enabled.
    pub widget_enabled: Option<bool>,
    /// The channel id that the widget will generate an invite to, or `null` if set to no invite.
    pub widget_channel_id: Option<ChannelId>,
    /// [Verification level](https://docs.discord.com/developers/resources/guild#guild-object-verification-level) required for the guild.
    pub verification_level: GuildVerificationLevel,
    /// Default [message notifications level](https://docs.discord.com/developers/resources/guild#guild-object-default-message-notification-level).
    pub default_message_notifications: GuildDefaultMessageNotifications,
    /// [Explicit content filter level](https://docs.discord.com/developers/resources/guild#guild-object-explicit-content-filter-level).
    pub explicit_content_filter: GuildExplicitContentFilter,
    /// Roles in the guild.
    pub roles: Vec<ApiRole>,
    /// Custom guild emojis.
    pub emojis: Vec<ApiEmoji>,
    /// Enabled guild features.
    pub features: Vec<GuildFeature>,
    /// Required [MFA level](https://docs.discord.com/developers/resources/guild#guild-object-mfa-level) for the guild.
    pub mfa_level: GuildMfaLevel,
    /// Application id of the guild creator if it is bot-created.
    #[nullable]
    pub application_id: Option<ApplicationId>,
    /// The id of the channel where guild notices such as welcome messages and boost events are posted.
    #[nullable]
    pub system_channel_id: Option<ChannelId>,
    /// [System channel flags](https://docs.discord.com/developers/resources/guild#guild-object-system-channel-flags).
    pub system_channel_flags: GuildSystemChannelFlags,
    /// The id of the channel where Community guilds can display rules and/or guidelines.
    #[nullable]
    pub rules_channel_id: Option<ChannelId>,
    /// The maximum number of presences for the guild (`null` is always returned, apart from the largest of guilds).
    pub max_presences: Option<u32>,
    /// The maximum number of members for the guild.
    pub max_members: Option<u32>,
    /// The vanity url code for the guild.
    #[nullable]
    pub vanity_url_code: Option<String>,
    /// The description of a guild.
    #[nullable]
    pub description: Option<String>,
    /// [Banner hash](https://docs.discord.com/developers/reference#image-formatting).
    #[nullable]
    pub banner: Option<String>,
    /// [Premium tier](https://docs.discord.com/developers/resources/guild#guild-object-premium-tier) (Server Boost level).
    pub premium_tier: GuildPremiumTier,
    /// The number of boosts this guild currently has.
    pub premium_subscription_count: Option<u32>,
    /// The preferred [locale](https://docs.discord.com/developers/reference#locales) of a Community guild; used in server discovery and notices from Discord, and sent in interactions; defaults to "en-US".
    pub preferred_locale: String,
    /// The id of the channel where admins and moderators of Community guilds receive notices from Discord.
    #[nullable]
    pub public_updates_channel_id: Option<ChannelId>,
    /// The maximum amount of users in a video channel.
    pub max_video_channel_users: Option<u32>,
    /// The maximum amount of users in a stage video channel.
    pub max_stage_video_channel_users: Option<u32>,
    /// Approximate number of members in this guild, returned from the `GET /guilds/<id>` and `/users/@me/guilds` endpoints when `with_counts` is `true`.
    pub approximate_member_count: Option<u32>,
    /// Approximate number of non-offline members in this guild, returned from the `GET /guilds/<id>` and `/users/@me/guilds`  endpoints when `with_counts` is `true`.
    pub approximate_presence_count: Option<u32>,
    /// The welcome screen of a Community guild, shown to new members, returned in an [Invite](https://docs.discord.com/developers/resources/invite#invite-object)'s guild object.
    pub welcome_screen: Option<ApiGuildWelcomeScreen>,
    /// [Guild age-restriction level](https://docs.discord.com/developers/resources/guild#guild-object-guild-nsfw-level).
    pub nsfw_level: GuildNsfwLevel,
    /// Custom guild stickers.
    pub stickers: Option<Vec<ApiSticker>>,
    /// Whether the guild has the boost progress bar enabled.
    pub premium_progress_bar_enabled: bool,
    /// The id of the channel where admins and moderators of Community guilds receive safety alerts from Discord.
    #[nullable]
    pub safety_alerts_channel_id: Option<ChannelId>,
    /// The incidents data for this guild.
    #[nullable]
    pub incidents_data: Option<ApiGuildIncidentsData>,
}

/// A guild with only some of its fields, like the guild of an invite, an application or a webhook.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-object-guild-structure>
#[discord_type]
pub struct ApiPartialGuild {
    /// Guild id.
    pub id: GuildId,
    /// Guild name (2-100 characters, excluding trailing and leading whitespace).
    pub name: Option<String>,
    /// [Icon hash](https://docs.discord.com/developers/reference#image-formatting).
    pub icon: Option<String>,
    /// [Splash hash](https://docs.discord.com/developers/reference#image-formatting).
    pub splash: Option<String>,
    /// [Banner hash](https://docs.discord.com/developers/reference#image-formatting).
    pub banner: Option<String>,
    /// The description of the guild.
    pub description: Option<String>,
    /// Enabled guild features.
    pub features: Option<Vec<GuildFeature>>,
    /// [Verification level](https://docs.discord.com/developers/resources/guild#guild-object-verification-level) required for the guild.
    pub verification_level: Option<GuildVerificationLevel>,
    /// The vanity url code for the guild.
    pub vanity_url_code: Option<String>,
    /// Guild [NSFW level](https://docs.discord.com/developers/resources/guild#guild-object-guild-nsfw-level).
    pub nsfw_level: Option<GuildNsfwLevel>,
    /// The number of boosts this guild currently has.
    pub premium_subscription_count: Option<u32>,
}

/// A guild that is not available to the client, or that the client left.
///
/// See <https://docs.discord.com/developers/resources/guild#unavailable-guild-object>
#[discord_type]
pub struct ApiUnavailableGuild {
    /// Guild id.
    pub id: GuildId,
    /// Whether the guild is unavailable due to an outage. If not set, the user left the guild.
    pub unavailable: Option<bool>,
}

/// Default notifications level of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-object-default-message-notification-level>
#[discord_enum(u8)]
pub enum GuildDefaultMessageNotifications {
    /// Members will receive notifications for all messages by default.
    AllMessages = 0,
    /// Members will receive notifications only for messages that @mention them by default.
    OnlyMentions = 1,
}

/// Which members of a guild have their media content scanned.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-object-explicit-content-filter-level>
#[discord_enum(u8)]
pub enum GuildExplicitContentFilter {
    /// Media content will not be scanned.
    Disabled = 0,
    /// Media content sent by members without roles will be scanned.
    MembersWithoutRoles = 1,
    /// Media content sent by all members will be scanned.
    AllMembers = 2,
}

/// MFA level required for moderation actions in a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-object-mfa-level>
#[discord_enum(u8)]
pub enum GuildMfaLevel {
    /// Guild has no MFA/2FA requirement for moderation actions.
    None = 0,
    /// Guild has a 2FA requirement for moderation actions.
    Elevated = 1,
}

/// Verification level required to talk in a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-object-verification-level>
#[discord_enum(u8)]
pub enum GuildVerificationLevel {
    /// Unrestricted.
    None = 0,
    /// Must have verified email on account.
    Low = 1,
    /// Must be registered on Discord for longer than 5 minutes.
    Medium = 2,
    /// Must be a member of the server for longer than 10 minutes.
    High = 3,
    /// Must have a verified phone number.
    VeryHigh = 4,
}

/// Age-restriction level of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-object-guild-nsfw-level>
#[discord_enum(u8)]
pub enum GuildNsfwLevel {
    Default = 0,
    Explicit = 1,
    Safe = 2,
    AgeRestricted = 3,
}

/// Server Boost level of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-object-premium-tier>
#[discord_enum(u8)]
pub enum GuildPremiumTier {
    /// Guild has not unlocked any Server Boost perks.
    None = 0,
    /// Guild has unlocked Server Boost level 1 perks.
    Tier1 = 1,
    /// Guild has unlocked Server Boost level 2 perks.
    Tier2 = 2,
    /// Guild has unlocked Server Boost level 3 perks.
    Tier3 = 3,
}

discord_bitflags! {
    /// Flags of the system channel of a guild.
    ///
    /// See <https://docs.discord.com/developers/resources/guild#guild-object-system-channel-flags>
    pub struct GuildSystemChannelFlags: u64 {
        /// Suppress member join notifications.
        const SUPPRESS_JOIN_NOTIFICATIONS = 1 << 0;
        /// Suppress server boost notifications.
        const SUPPRESS_PREMIUM_SUBSCRIPTIONS = 1 << 1;
        /// Suppress server setup tips.
        const SUPPRESS_GUILD_REMINDER_NOTIFICATIONS = 1 << 2;
        /// Hide member join sticker reply buttons.
        const SUPPRESS_JOIN_NOTIFICATION_REPLIES = 1 << 3;
        /// Suppress role subscription purchase and renewal notifications.
        const SUPPRESS_ROLE_SUBSCRIPTION_PURCHASE_NOTIFICATIONS = 1 << 4;
        /// Hide role subscription sticker reply buttons.
        const SUPPRESS_ROLE_SUBSCRIPTION_PURCHASE_NOTIFICATION_REPLIES = 1 << 5;
    }
}

/// A feature of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-object-guild-features>
#[discord_str_enum(SCREAMING_SNAKE_CASE)]
pub enum GuildFeature {
    /// Guild has access to set an animated guild banner image.
    AnimatedBanner,
    /// Guild has access to set an animated guild icon.
    AnimatedIcon,
    /// Guild is using the [old permissions configuration behavior](https://docs.discord.com/developers/change-log#upcoming-application-command-permission-changes).
    ApplicationCommandPermissionsV2,
    /// Guild has set up auto moderation rules.
    AutoModeration,
    /// Guild has access to set a guild banner image.
    Banner,
    /// Guild can enable welcome screen, Membership Screening, stage channels and discovery, and receives community updates.
    Community,
    /// Guild has enabled monetization.
    CreatorMonetizableProvisional,
    /// Guild has enabled the role subscription promo page.
    CreatorStorePage,
    /// Guild has been set as a support server on the App Directory.
    DeveloperSupportServer,
    /// Guild is able to be discovered in the directory.
    Discoverable,
    /// Guild is able to set gradient colors to roles.
    EnhancedRoleColors,
    /// Guild is able to be featured in the directory.
    Featurable,
    /// Guild has access to set guild tags.
    GuildTags,
    /// Guild has access to guest invites.
    GuestsEnabled,
    /// Undocumented; Guild is listed in a directory channel.
    HasDirectoryEntry,
    /// Undocumented; Guild is a Student Hub.
    Hub,
    /// Guild has paused invites, preventing new users from joining.
    InvitesDisabled,
    /// Guild has access to set an invite splash background.
    InviteSplash,
    /// Undocumented; Guild is in a Student Hub.
    LinkedToHub,
    /// Guild has enabled [Membership Screening](https://docs.discord.com/developers/resources/guild#membership-screening-object).
    MemberVerificationGateEnabled,
    /// Undocumented; Guild has enabled monetization.
    MonetizationEnabled,
    /// Guild has increased custom soundboard sound slots.
    MoreSoundboard,
    /// Guild has increased custom sticker slots.
    MoreStickers,
    /// Guild has access to create announcement channels.
    News,
    /// Guild is partnered.
    Partnered,
    /// Undocumented.
    PinPermissionMigrationComplete,
    /// Guild can be previewed before joining via Membership Screening or the directory.
    PreviewEnabled,
    /// Undocumented; Guild has access to create private threads.
    PrivateThreads,
    /// Guild has enabled requiring admin to prune members.
    PruneRequiresAdmin,
    /// Guild has disabled alerts for join raids in the configured safety alerts channel.
    RaidAlertsDisabled,
    /// Undocumented.
    RelayEnabled,
    /// Guild is able to set role icons.
    RoleIcons,
    /// Guild has role subscriptions that can be purchased.
    RoleSubscriptionsAvailableForPurchase,
    /// Guild has enabled role subscriptions.
    RoleSubscriptionsEnabled,
    /// Guild has created soundboard sounds.
    Soundboard,
    /// Guild has enabled ticketed events.
    TicketedEventsEnabled,
    /// Guild has access to set a vanity URL.
    VanityUrl,
    /// Guild is verified.
    Verified,
    /// Guild has access to set 384kbps bitrate in voice (previously VIP voice servers).
    VipRegions,
    /// Guild has enabled the welcome screen.
    WelcomeScreenEnabled,
}

/// The preview of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-preview-object-guild-preview-structure>
#[discord_type]
pub struct ApiGuildPreview {
    /// Guild id.
    pub id: GuildId,
    /// Guild name (2-100 characters).
    pub name: String,
    /// [Icon hash](https://docs.discord.com/developers/reference#image-formatting).
    #[nullable]
    pub icon: Option<String>,
    /// [Splash hash](https://docs.discord.com/developers/reference#image-formatting).
    #[nullable]
    pub splash: Option<String>,
    /// [Discovery splash hash](https://docs.discord.com/developers/reference#image-formatting).
    #[nullable]
    pub discovery_splash: Option<String>,
    /// Custom guild emojis.
    pub emojis: Vec<ApiEmoji>,
    /// Enabled guild features.
    pub features: Vec<GuildFeature>,
    /// Approximate number of members in this guild.
    pub approximate_member_count: u32,
    /// Approximate number of online members in this guild.
    pub approximate_presence_count: u32,
    /// The description for the guild.
    #[nullable]
    pub description: Option<String>,
    /// Custom guild stickers.
    pub stickers: Vec<ApiSticker>,
}

/// The settings of the widget of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-widget-settings-object-guild-widget-settings-structure>
#[discord_type]
pub struct ApiGuildWidgetSettings {
    /// Whether the widget is enabled.
    pub enabled: bool,
    /// The widget channel id.
    #[nullable]
    pub channel_id: Option<ChannelId>,
}

/// The widget of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-widget-object-guild-widget-structure>
#[discord_type]
pub struct ApiGuildWidget {
    /// Guild id.
    pub id: GuildId,
    /// Guild name (2-100 characters).
    pub name: String,
    /// Instant invite for the guilds specified widget invite channel.
    #[nullable]
    pub instant_invite: Option<String>,
    /// Voice and stage channels which are accessible by @everyone.
    pub channels: Vec<ApiGuildWidgetChannel>,
    /// Special widget user objects that includes users presence (Limit 100).
    pub members: Vec<ApiGuildWidgetMember>,
    /// Number of online members in this guild.
    pub presence_count: u32,
}

/// A voice or stage channel of an [`ApiGuildWidget`].
///
/// See <https://docs.discord.com/developers/resources/guild#guild-widget-object-example-guild-widget>
#[discord_type]
pub struct ApiGuildWidgetChannel {
    /// The id of the channel.
    pub id: ChannelId,
    /// The name of the channel.
    pub name: String,
    /// Sorting position of the channel.
    pub position: i32,
}

/// An online member of an [`ApiGuildWidget`], some fields are anonymized to prevent abuse.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-widget-object-example-guild-widget>
#[discord_type]
pub struct ApiGuildWidgetMember {
    /// Anonymized id, this is not a user id.
    pub id: String,
    /// The name of the member.
    pub username: String,
    /// Anonymized discriminator.
    pub discriminator: String,
    /// Anonymized avatar.
    #[nullable]
    pub avatar: Option<String>,
    /// The status of the member.
    pub status: PresenceStatus,
    /// The activity of the member.
    pub activity: Option<ApiGuildWidgetMemberActivity>,
    /// The URL of the avatar shown in the widget.
    pub avatar_url: String,
}

/// The activity of an [`ApiGuildWidgetMember`].
#[discord_type]
pub struct ApiGuildWidgetMemberActivity {
    /// The name of the activity.
    pub name: String,
}

/// The style of a widget image.
///
/// See <https://docs.discord.com/developers/resources/guild#get-guild-widget-image-widget-style-options>
#[discord_str_enum]
pub enum GuildWidgetStyle {
    /// Shield style widget with Discord icon and guild members online count.
    Shield,
    /// Large image with guild icon, name and online count. "POWERED BY DISCORD" as the footer of the widget.
    Banner1,
    /// Smaller widget style with guild icon, name and online count. Split on the right with Discord logo.
    Banner2,
    /// Large image with guild icon, name and online count. In the footer, Discord logo on the left and "Chat Now" on the right.
    Banner3,
    /// Large Discord logo at the top of the widget. Guild icon, name and online count in the middle portion of the widget and a "JOIN MY SERVER" button at the bottom.
    Banner4,
}

/// A member of a guild.
///
/// `user` is not included in the members sent in `MESSAGE_CREATE` and `MESSAGE_UPDATE` gateway events.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-member-object-guild-member-structure>
#[discord_type]
pub struct ApiGuildMember {
    /// The user this guild member represents.
    pub user: Option<ApiUser>,
    /// This user's guild nickname.
    pub nick: Option<String>,
    /// The member's [guild avatar hash](https://docs.discord.com/developers/reference#image-formatting).
    pub avatar: Option<String>,
    /// The member's [guild banner hash](https://docs.discord.com/developers/reference#image-formatting).
    pub banner: Option<String>,
    /// Array of [role](https://docs.discord.com/developers/topics/permissions#role-object) object ids.
    pub roles: Vec<RoleId>,
    /// When the user joined the guild.
    ///
    /// Member objects retrieved from `VOICE_STATE_UPDATE` events will have `joined_at` set as `null` if the member was invited as a guest.
    #[nullable]
    pub joined_at: Option<Timestamp>,
    /// When the user started [boosting](https://support.discord.com/hc/en-us/articles/360028038352-Server-Boosting-) the guild.
    pub premium_since: Option<Timestamp>,
    /// Whether the user is deafened in voice channels.
    pub deaf: bool,
    /// Whether the user is muted in voice channels.
    pub mute: bool,
    /// [Guild member flags](https://docs.discord.com/developers/resources/guild#guild-member-object-guild-member-flags) represented as a bit set, defaults to `0`.
    pub flags: GuildMemberFlags,
    /// Whether the user has not yet passed the guild's [Membership Screening](https://docs.discord.com/developers/resources/guild#membership-screening-object) requirements.
    pub pending: Option<bool>,
    /// Total permissions of the member in the channel, including overwrites, returned when in the interaction object.
    pub permissions: Option<Permissions>,
    /// When the user's [timeout](https://support.discord.com/hc/en-us/articles/4413305239191-Time-Out-FAQ) will expire and the user will be able to communicate in the guild again, null or a time in the past if the user is not timed out.
    pub communication_disabled_until: Option<Timestamp>,
    /// Data for the member's guild avatar decoration.
    pub avatar_decoration_data: Option<ApiAvatarDecorationData>,
    /// Data for the member's collectibles.
    pub collectibles: Option<ApiCollectibles>,
}

impl ApiGuildMember {
    /// If the member is currently timed out.
    ///
    /// `communication_disabled_until` can be in the past once a timeout has expired, so checking
    /// that it is set is not enough.
    pub fn is_communication_disabled(&self) -> bool {
        is_in_future(self.communication_disabled_until)
    }
}

/// A member of a guild sent without its user, and possibly without its voice state.
///
/// Used by the resolved data of interactions.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-member-object-guild-member-structure>
#[discord_type]
pub struct ApiPartialGuildMember {
    /// This user's guild nickname.
    pub nick: Option<String>,
    /// The member's [guild avatar hash](https://docs.discord.com/developers/reference#image-formatting).
    pub avatar: Option<String>,
    /// The member's [guild banner hash](https://docs.discord.com/developers/reference#image-formatting).
    pub banner: Option<String>,
    /// Array of [role](https://docs.discord.com/developers/topics/permissions#role-object) object ids.
    pub roles: Vec<RoleId>,
    /// When the user joined the guild.
    ///
    /// Member objects retrieved from `VOICE_STATE_UPDATE` events will have `joined_at` set as `null` if the member was invited as a guest.
    #[nullable]
    pub joined_at: Option<Timestamp>,
    /// When the user started [boosting](https://support.discord.com/hc/en-us/articles/360028038352-Server-Boosting-) the guild.
    pub premium_since: Option<Timestamp>,
    /// Whether the user is deafened in voice channels.
    pub deaf: Option<bool>,
    /// Whether the user is muted in voice channels.
    pub mute: Option<bool>,
    /// [Guild member flags](https://docs.discord.com/developers/resources/guild#guild-member-object-guild-member-flags) represented as a bit set, defaults to `0`.
    pub flags: Option<GuildMemberFlags>,
    /// Whether the user has not yet passed the guild's [Membership Screening](https://docs.discord.com/developers/resources/guild#membership-screening-object) requirements.
    pub pending: Option<bool>,
    /// Total permissions of the member in the channel, including overwrites, returned when in the interaction object.
    pub permissions: Option<Permissions>,
    /// When the user's [timeout](https://support.discord.com/hc/en-us/articles/4413305239191-Time-Out-FAQ) will expire and the user will be able to communicate in the guild again, null or a time in the past if the user is not timed out.
    pub communication_disabled_until: Option<Timestamp>,
    /// Data for the member's guild avatar decoration.
    pub avatar_decoration_data: Option<ApiAvatarDecorationData>,
    /// Data for the member's collectibles.
    pub collectibles: Option<ApiCollectibles>,
}

impl ApiPartialGuildMember {
    /// If the member is currently timed out.
    ///
    /// Note that this is a partial guild member, so if `communication_disabled_until` is missing,
    /// the result will be false and could be wrong.
    ///
    /// `communication_disabled_until` can be in the past once a timeout has expired, so checking
    /// that it is set is not enough.
    pub fn is_communication_disabled(&self) -> bool {
        is_in_future(self.communication_disabled_until)
    }
}

fn is_in_future(timestamp: Option<Timestamp>) -> bool {
    timestamp.is_some_and(|timestamp| timestamp > Timestamp::now())
}

discord_bitflags! {
    /// Flags of a guild member.
    ///
    /// See <https://docs.discord.com/developers/resources/guild#guild-member-object-guild-member-flags>
    pub struct GuildMemberFlags: u64 {
        /// Member has left and rejoined the guild.
        ///
        /// Editable: `false`.
        const DID_REJOIN = 1 << 0;
        /// Member has completed onboarding.
        ///
        /// Editable: `false`.
        const COMPLETED_ONBOARDING = 1 << 1;
        /// Member is exempt from guild verification requirements.
        ///
        /// Editable: `true`.
        const BYPASSES_VERIFICATION = 1 << 2;
        /// Member has started onboarding.
        ///
        /// Editable: `false`.
        const STARTED_ONBOARDING = 1 << 3;
        /// Member is a guest and can only access the voice channel they were invited to.
        ///
        /// Editable: `false`.
        const IS_GUEST = 1 << 4;
        /// Member has started Server Guide new member actions.
        ///
        /// Editable: `false`.
        const STARTED_HOME_ACTIONS = 1 << 5;
        /// Member has completed Server Guide new member actions.
        ///
        /// Editable: `false`.
        const COMPLETED_HOME_ACTIONS = 1 << 6;
        /// Member's username, display name, or nickname is blocked by AutoMod.
        ///
        /// Editable: `false`.
        const AUTOMOD_QUARANTINED_USERNAME = 1 << 7;
        /// Undocumented; Member's bio is blocked by AutoMod.
        const AUTOMOD_QUARANTINED_BIO = 1 << 8;
        /// Member has dismissed the DM settings upsell.
        ///
        /// Editable: `false`.
        const DM_SETTINGS_UPSELL_ACKNOWLEDGED = 1 << 9;
        /// Member's guild tag is blocked by AutoMod.
        ///
        /// Editable: `false`.
        const AUTOMOD_QUARANTINED_GUILD_TAG = 1 << 10;
    }
}

/// An integration of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#integration-object-integration-structure>
#[discord_type]
pub struct ApiGuildIntegration {
    /// Integration id.
    pub id: IntegrationId,
    /// Integration name.
    pub name: String,
    /// Integration type (twitch, youtube, discord, or guild_subscription).
    #[serde(rename = "type")]
    pub kind: GuildIntegrationType,
    /// Is this integration enabled.
    pub enabled: bool,
    /// Is this integration syncing.
    ///
    /// These fields are not provided for discord bot integrations.
    pub syncing: Option<bool>,
    /// Id that this integration uses for "subscribers".
    ///
    /// These fields are not provided for discord bot integrations.
    pub role_id: Option<RoleId>,
    /// Whether emoticons should be synced for this integration (twitch only currently).
    ///
    /// These fields are not provided for discord bot integrations.
    pub enable_emoticons: Option<bool>,
    /// The behavior of expiring subscribers.
    ///
    /// These fields are not provided for discord bot integrations.
    pub expire_behavior: Option<GuildIntegrationExpireBehavior>,
    /// The grace period (in days) before expiring subscribers.
    ///
    /// These fields are not provided for discord bot integrations.
    pub expire_grace_period: Option<u32>,
    /// User for this integration.
    pub user: Option<ApiUser>,
    /// Integration account information.
    pub account: ApiGuildIntegrationAccount,
    /// When this integration was last synced.
    ///
    /// These fields are not provided for discord bot integrations.
    pub synced_at: Option<Timestamp>,
    /// How many subscribers this integration has.
    ///
    /// These fields are not provided for discord bot integrations.
    pub subscriber_count: Option<u32>,
    /// Has this integration been revoked.
    ///
    /// These fields are not provided for discord bot integrations.
    pub revoked: Option<bool>,
    /// The bot/OAuth2 application for discord integrations.
    pub application: Option<ApiGuildIntegrationApplication>,
    /// The scopes the application has been authorized for.
    pub scopes: Option<Vec<OAuth2Scope>>,
}

/// The type of an [`ApiGuildIntegration`].
///
/// See <https://docs.discord.com/developers/resources/guild#integration-object-integration-structure>
#[discord_str_enum]
pub enum GuildIntegrationType {
    Twitch,
    #[value = "youtube"]
    YouTube,
    Discord,
    GuildSubscription,
}

/// What an [`ApiGuildIntegration`] does with expiring subscribers.
///
/// See <https://docs.discord.com/developers/resources/guild#integration-object-integration-expire-behaviors>
#[discord_enum(u8)]
pub enum GuildIntegrationExpireBehavior {
    RemoveRole = 0,
    Kick = 1,
}

/// The account of an [`ApiGuildIntegration`].
///
/// See <https://docs.discord.com/developers/resources/guild#integration-account-object-integration-account-structure>
#[discord_type]
pub struct ApiGuildIntegrationAccount {
    /// Id of the account.
    pub id: String,
    /// Name of the account.
    pub name: String,
}

/// The application of an [`ApiGuildIntegration`].
///
/// See <https://docs.discord.com/developers/resources/guild#integration-application-object-integration-application-structure>
#[discord_type]
pub struct ApiGuildIntegrationApplication {
    /// The id of the app.
    pub id: ApplicationId,
    /// The name of the app.
    pub name: String,
    /// The [icon hash](https://docs.discord.com/developers/reference#image-formatting) of the app.
    #[nullable]
    pub icon: Option<String>,
    /// The description of the app.
    pub description: String,
    /// The bot associated with this application.
    pub bot: Option<ApiUser>,
}

/// A ban of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#ban-object-ban-structure>
#[discord_type]
pub struct ApiBan {
    /// The reason for the ban.
    #[nullable]
    pub reason: Option<String>,
    /// The banned user.
    pub user: ApiUser,
}

/// The welcome screen of a Community guild.
///
/// See <https://docs.discord.com/developers/resources/guild#welcome-screen-object-welcome-screen-structure>
#[discord_type]
pub struct ApiGuildWelcomeScreen {
    /// The server description shown in the welcome screen.
    #[nullable]
    pub description: Option<String>,
    /// The channels shown in the welcome screen, up to 5.
    pub welcome_channels: Vec<ApiGuildWelcomeScreenChannel>,
}

/// A channel shown in an [`ApiGuildWelcomeScreen`].
///
/// See <https://docs.discord.com/developers/resources/guild#welcome-screen-object-welcome-screen-channel-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiGuildWelcomeScreenChannel {
    /// The channel's id.
    pub channel_id: ChannelId,
    /// The description shown for the channel.
    pub description: String,
    /// The [emoji id](https://docs.discord.com/developers/reference#image-formatting), if the emoji is custom.
    #[nullable]
    pub emoji_id: Option<EmojiId>,
    /// The emoji name if custom, the unicode character if standard, or `null` if no emoji is set.
    #[nullable]
    pub emoji_name: Option<String>,
}

/// The onboarding flow of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-onboarding-object-guild-onboarding-structure>
#[discord_type]
pub struct ApiGuildOnboarding {
    /// ID of the guild this onboarding is part of.
    pub guild_id: GuildId,
    /// Prompts shown during onboarding and in customize community.
    pub prompts: Vec<ApiGuildOnboardingPrompt>,
    /// Channel IDs that members get opted into automatically.
    pub default_channel_ids: Vec<ChannelId>,
    /// Whether onboarding is enabled in the guild.
    pub enabled: bool,
    /// Current mode of onboarding.
    pub mode: GuildOnboardingMode,
}

/// A prompt of an [`ApiGuildOnboarding`].
///
/// See <https://docs.discord.com/developers/resources/guild#guild-onboarding-object-onboarding-prompt-structure>
#[discord_type]
pub struct ApiGuildOnboardingPrompt {
    /// ID of the prompt.
    pub id: OnboardingPromptId,
    /// Type of prompt.
    #[serde(rename = "type")]
    pub kind: GuildOnboardingPromptType,
    /// Options available within the prompt.
    pub options: Vec<ApiGuildOnboardingPromptOption>,
    /// Title of the prompt.
    pub title: String,
    /// Indicates whether users are limited to selecting one option for the prompt.
    pub single_select: bool,
    /// Indicates whether the prompt is required before a user completes the onboarding flow.
    pub required: bool,
    /// Indicates whether the prompt is present in the onboarding flow. If `false`, the prompt will only appear in the Channels & Roles tab.
    pub in_onboarding: bool,
}

/// An option of an [`ApiGuildOnboardingPrompt`].
///
/// See <https://docs.discord.com/developers/resources/guild#guild-onboarding-object-prompt-option-structure>
#[discord_type]
pub struct ApiGuildOnboardingPromptOption {
    /// ID of the prompt option.
    pub id: OnboardingPromptOptionId,
    /// IDs for channels a member is added to when the option is selected.
    pub channel_ids: Vec<ChannelId>,
    /// IDs for [roles](https://docs.discord.com/developers/topics/permissions#role-object) assigned to a member when the option is selected.
    pub role_ids: Vec<RoleId>,
    /// Emoji of the option.
    pub emoji: Option<ApiPartialEmoji>,
    /// Title of the option.
    pub title: String,
    /// Description of the option.
    #[nullable]
    pub description: Option<String>,
}

/// The criteria used to satisfy the constraints that are required to enable the onboarding.
///
/// See <https://docs.discord.com/developers/resources/guild#guild-onboarding-object-onboarding-mode>
#[discord_enum(u8)]
pub enum GuildOnboardingMode {
    /// Counts only Default Channels towards constraints.
    OnboardingDefault = 0,
    /// Counts Default Channels and Questions towards constraints.
    OnboardingAdvanced = 1,
}

/// The type of an [`ApiGuildOnboardingPrompt`].
///
/// See <https://docs.discord.com/developers/resources/guild#guild-onboarding-object-prompt-types>
#[discord_enum(u8)]
pub enum GuildOnboardingPromptType {
    MultipleChoice = 0,
    Dropdown = 1,
}

/// The incidents data of a guild.
///
/// See <https://docs.discord.com/developers/resources/guild#incidents-data-object-incidents-data-structure>
#[discord_type]
pub struct ApiGuildIncidentsData {
    /// When invites get enabled again.
    #[nullable]
    pub invites_disabled_until: Option<Timestamp>,
    /// When direct messages get enabled again.
    #[nullable]
    pub dms_disabled_until: Option<Timestamp>,
    /// When the dm spam was detected.
    pub dm_spam_detected_at: Option<Timestamp>,
    /// When the raid was detected.
    pub raid_detected_at: Option<Timestamp>,
}

/// Query string of [`Route::GetGuild`](crate::v10::routes::Route::GetGuild).
///
/// See <https://docs.discord.com/developers/resources/guild#get-guild-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetGuildQuery {
    /// When `true`, will return approximate member and presence counts for the guild.
    ///
    /// Defaults to `false`.
    pub with_counts: Option<bool>,
}

/// Body of [`Route::UpdateGuild`](crate::v10::routes::Route::UpdateGuild).
///
/// See <https://docs.discord.com/developers/resources/guild#modify-guild-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildBody {
    /// Guild name.
    pub name: Option<String>,
    /// [Verification level](https://docs.discord.com/developers/resources/guild#guild-object-verification-level).
    pub verification_level: Option<Option<GuildVerificationLevel>>,
    /// Default [message notification level](https://docs.discord.com/developers/resources/guild#guild-object-default-message-notification-level).
    pub default_message_notifications: Option<Option<GuildDefaultMessageNotifications>>,
    /// [Explicit content filter level](https://docs.discord.com/developers/resources/guild#guild-object-explicit-content-filter-level).
    pub explicit_content_filter: Option<Option<GuildExplicitContentFilter>>,
    /// Id for afk channel.
    pub afk_channel_id: Option<Option<ChannelId>>,
    /// Afk timeout in seconds, can be set to: 60, 300, 900, 1800, 3600.
    pub afk_timeout: Option<u32>,
    /// Base64 1024x1024 png/jpeg/gif image for the guild icon (can be animated gif when the server has the `ANIMATED_ICON` feature).
    pub icon: Option<Option<String>>,
    /// Base64 16:9 png/jpeg image for the guild splash (when the server has the `INVITE_SPLASH` feature).
    pub splash: Option<Option<String>>,
    /// Base64 16:9 png/jpeg image for the guild discovery splash (when the server has the `DISCOVERABLE` feature).
    pub discovery_splash: Option<Option<String>>,
    /// Base64 16:9 png/jpeg image for the guild banner (when the server has the `BANNER` feature; can be animated gif when the server has the `ANIMATED_BANNER` feature).
    pub banner: Option<Option<String>>,
    /// The id of the channel where guild notices such as welcome messages and boost events are posted.
    pub system_channel_id: Option<Option<ChannelId>>,
    /// [System channel flags](https://docs.discord.com/developers/resources/guild#guild-object-system-channel-flags).
    pub system_channel_flags: Option<GuildSystemChannelFlags>,
    /// The id of the channel where Community guilds display rules and/or guidelines.
    pub rules_channel_id: Option<Option<ChannelId>>,
    /// The id of the channel where admins and moderators of Community guilds receive notices from Discord.
    pub public_updates_channel_id: Option<Option<ChannelId>>,
    /// The preferred [locale](https://docs.discord.com/developers/reference#locales) of a Community guild used in server discovery and notices from Discord; defaults to "en-US".
    pub preferred_locale: Option<Option<String>>,
    /// Enabled guild features.
    pub features: Option<Vec<GuildFeature>>,
    /// The description for the guild.
    pub description: Option<Option<String>>,
    /// Whether the guild's boost progress bar should be enabled.
    pub premium_progress_bar_enabled: Option<bool>,
    /// The id of the channel where admins and moderators of Community guilds receive safety alerts from Discord.
    pub safety_alerts_channel_id: Option<Option<ChannelId>>,
}

/// Body of [`Route::CreateGuildChannel`](crate::v10::routes::Route::CreateGuildChannel).
///
/// See <https://docs.discord.com/developers/resources/guild#create-guild-channel-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateGuildChannelBody {
    /// Channel name (1-100 characters).
    pub name: String,
    /// The [type of channel](https://docs.discord.com/developers/resources/channel#channel-object-channel-types).
    #[serde(rename = "type")]
    pub kind: Option<ChannelType>,
    /// Channel topic (0-1024 characters).
    ///
    /// Channel types: Text, Announcement, Forum, Media.
    pub topic: Option<String>,
    /// The bitrate (in bits per second) of the voice or stage channel; min 8000.
    ///
    /// Channel types: Voice, Stage.
    ///
    /// For voice channels, normal servers can set bitrate up to 96000, servers with Boost level 1 can set up to 128000, servers with Boost level 2 can set up to 256000, and servers with Boost level 3 or the `VIP_REGIONS` [guild feature](https://docs.discord.com/developers/resources/guild#guild-object-guild-features) can set up to 384000. For stage channels, bitrate can be set up to 64000.
    pub bitrate: Option<u32>,
    /// The user limit of the voice channel.
    ///
    /// Channel types: Voice, Stage.
    pub user_limit: Option<u32>,
    /// Amount of seconds a user has to wait before sending another message (0-21600); bots, as well as users with the permission `BYPASS_SLOWMODE`, are unaffected.
    ///
    /// Channel types: Text, Voice, Stage, Forum, Media.
    pub rate_limit_per_user: Option<u32>,
    /// Sorting position of the channel (channels with the same position are sorted by id).
    pub position: Option<i32>,
    /// The channel's permission overwrites.
    ///
    /// In each overwrite object, the `allow` and `deny` keys can be omitted or set to `null`, which both default to `"0"`.
    pub permission_overwrites: Option<Vec<RestOverwrite>>,
    /// Id of the parent category for a channel.
    ///
    /// Channel types: Text, Voice, Announcement, Stage, Forum, Media.
    pub parent_id: Option<ChannelId>,
    /// Whether the channel is [age-restricted](https://support.discord.com/hc/en-us/articles/115000084051).
    ///
    /// Channel types: Text, Voice, Announcement, Stage, Forum.
    pub nsfw: Option<bool>,
    /// Channel [voice region](https://docs.discord.com/developers/resources/voice#voice-region-object) id of the voice or stage channel, automatic when set to null.
    ///
    /// Channel types: Voice, Stage.
    pub rtc_region: Option<String>,
    /// The camera [video quality mode](https://docs.discord.com/developers/resources/channel#channel-object-video-quality-modes) of the voice channel.
    ///
    /// Channel types: Voice, Stage.
    pub video_quality_mode: Option<VideoQualityMode>,
    /// The default duration that the clients use (not the API) for newly created threads in the channel, in minutes, to automatically archive the thread after recent activity.
    ///
    /// Channel types: Text, Announcement, Forum, Media.
    pub default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
    /// Emoji to show in the add reaction button on a thread in a `GUILD_FORUM` or a `GUILD_MEDIA` channel.
    ///
    /// Channel types: Forum, Media.
    pub default_reaction_emoji: Option<ApiDefaultReaction>,
    /// Set of tags that can be used in a `GUILD_FORUM` or a `GUILD_MEDIA` channel.
    ///
    /// Channel types: Forum, Media.
    pub available_tags: Option<Vec<RestForumTag>>,
    /// The [default sort order type](https://docs.discord.com/developers/resources/channel#channel-object-sort-order-types) used to order posts in `GUILD_FORUM` and `GUILD_MEDIA` channels.
    ///
    /// Channel types: Forum, Media.
    pub default_sort_order: Option<SortOrderType>,
    /// The [default forum layout view](https://docs.discord.com/developers/resources/channel#channel-object-forum-layout-types) used to display posts in `GUILD_FORUM` channels.
    ///
    /// Channel types: Forum.
    pub default_forum_layout: Option<ForumLayoutType>,
    /// The initial `rate_limit_per_user` to set on newly created threads in a channel. this field is copied to the thread at creation time and does not live update.
    ///
    /// Channel types: Text, Announcement, Forum, Media.
    pub default_thread_rate_limit_per_user: Option<u32>,
    /// [Channel flags](https://docs.discord.com/developers/resources/channel#channel-object-channel-flags) combined as a [bitfield](https://en.wikipedia.org/wiki/Bit_field).
    ///
    /// Channel types: Text, Voice, Announcement, Forum, Media.
    pub flags: Option<ChannelFlags>,
}

/// Entry of the list sent as body of [`Route::BulkUpdateGuildChannels`](crate::v10::routes::Route::BulkUpdateGuildChannels).
///
/// See <https://docs.discord.com/developers/resources/guild#modify-guild-channel-positions-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestBulkUpdateGuildChannelsItem {
    /// Channel id.
    pub id: ChannelId,
    /// Sorting position of the channel (channels with the same position are sorted by id).
    pub position: Option<Option<i32>>,
    /// Syncs the permission overwrites with the new parent, if moving to a new category.
    pub lock_permissions: Option<Option<bool>>,
    /// The new parent ID for the channel that is moved.
    pub parent_id: Option<Option<ChannelId>>,
}

/// Query string of [`Route::ListGuildMembers`](crate::v10::routes::Route::ListGuildMembers).
///
/// See <https://docs.discord.com/developers/resources/guild#list-guild-members-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListGuildMembersQuery {
    /// Max number of members to return (1-1000).
    ///
    /// Defaults to `1`.
    pub limit: Option<u16>,
    /// The highest user id in the previous page.
    ///
    /// Defaults to `0`.
    pub after: Option<UserId>,
}

/// Query string of [`Route::SearchGuildMembers`](crate::v10::routes::Route::SearchGuildMembers).
///
/// See <https://docs.discord.com/developers/resources/guild#search-guild-members-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestSearchGuildMembersQuery {
    /// Query string to match username(s) and nickname(s) against.
    pub query: String,
    /// Max number of members to return (1-1000).
    ///
    /// Defaults to `1`.
    pub limit: Option<u16>,
}

/// Response of [`Route::GetGuildMemberPermissions`](crate::v10::routes::Route::GetGuildMemberPermissions).
///
/// See <https://docs.discord.com/developers/resources/guild#get-guild-member-permissions-permissions-response>
#[discord_type]
pub struct RestGetGuildMemberPermissionsResponse {
    /// The computed permissions.
    pub permissions: Permissions,
}

/// Body of [`Route::AddGuildMember`](crate::v10::routes::Route::AddGuildMember).
///
/// See <https://docs.discord.com/developers/resources/guild#add-guild-member-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestAddGuildMemberBody {
    /// An oauth2 access token granted with the `guilds.join` to the bot's application for the user you want to add to the guild.
    pub access_token: String,
    /// Value to set user's nickname to.
    ///
    /// Required permission: MANAGE_NICKNAMES.
    pub nick: Option<String>,
    /// Array of role ids the member is assigned.
    ///
    /// Required permission: MANAGE_ROLES.
    pub roles: Option<Vec<RoleId>>,
    /// Whether the user is muted in voice channels.
    ///
    /// Required permission: MUTE_MEMBERS.
    pub mute: Option<bool>,
    /// Whether the user is deafened in voice channels.
    ///
    /// Required permission: DEAFEN_MEMBERS.
    pub deaf: Option<bool>,
}

/// Body of [`Route::UpdateGuildMember`](crate::v10::routes::Route::UpdateGuildMember).
///
/// See <https://docs.discord.com/developers/resources/guild#modify-guild-member-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildMemberBody {
    /// Value to set user's nickname to.
    ///
    /// Required permission: MANAGE_NICKNAMES.
    pub nick: Option<Option<String>>,
    /// Array of role ids the member is assigned.
    ///
    /// Required permission: MANAGE_ROLES.
    pub roles: Option<Option<Vec<RoleId>>>,
    /// Whether the user is muted in voice channels. Will throw a 400 error if the user is not in a voice channel.
    ///
    /// Required permission: MUTE_MEMBERS.
    pub mute: Option<Option<bool>>,
    /// Whether the user is deafened in voice channels. Will throw a 400 error if the user is not in a voice channel.
    ///
    /// Required permission: DEAFEN_MEMBERS.
    pub deaf: Option<Option<bool>>,
    /// Id of channel to move user to (if they are connected to voice).
    ///
    /// Required permission: MOVE_MEMBERS.
    pub channel_id: Option<Option<ChannelId>>,
    /// When the user's [timeout](https://support.discord.com/hc/en-us/articles/4413305239191-Time-Out-FAQ) will expire and the user will be able to communicate in the guild again (up to 28 days in the future), set to null to remove timeout. Will throw a 403 error if the user has the ADMINISTRATOR permission or is the owner of the guild.
    ///
    /// Required permission: MODERATE_MEMBERS.
    pub communication_disabled_until: Option<Option<Timestamp>>,
    /// [Guild member flags](https://docs.discord.com/developers/resources/guild#guild-member-object-guild-member-flags).
    ///
    /// Required permission: MANAGE_GUILD or MANAGE_ROLES or (MODERATE_MEMBERS and KICK_MEMBERS and BAN_MEMBERS).
    pub flags: Option<Option<GuildMemberFlags>>,
}

/// Body of [`Route::UpdateMyGuildMember`](crate::v10::routes::Route::UpdateMyGuildMember).
///
/// See <https://docs.discord.com/developers/resources/guild#modify-current-member-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateMyGuildMemberBody {
    /// Value to set user's nickname to.
    ///
    /// Required permission: CHANGE_NICKNAME.
    pub nick: Option<Option<String>>,
    /// [Data URI base64 encoded](https://docs.discord.com/developers/reference#image-data) banner image.
    pub banner: Option<Option<String>>,
    /// [Data URI base64 encoded](https://docs.discord.com/developers/reference#image-data) avatar image.
    pub avatar: Option<Option<String>>,
    /// Guild member bio.
    pub bio: Option<Option<String>>,
}

/// Query string of [`Route::ListGuildBans`](crate::v10::routes::Route::ListGuildBans).
///
/// See <https://docs.discord.com/developers/resources/guild#get-guild-bans-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListGuildBansQuery {
    /// Number of users to return (up to maximum 1000).
    ///
    /// Defaults to `1000`.
    pub limit: Option<u16>,
    /// Consider only users before given user id.
    ///
    /// Provide a user id to `before` and `after` for pagination. Users will always be returned in ascending order by `user.id`. If both `before` and `after` are provided, only `before` is respected.
    pub before: Option<UserId>,
    /// Consider only users after given user id.
    ///
    /// Provide a user id to `before` and `after` for pagination. Users will always be returned in ascending order by `user.id`. If both `before` and `after` are provided, only `before` is respected.
    pub after: Option<UserId>,
}

/// Body of [`Route::BanUserFromGuild`](crate::v10::routes::Route::BanUserFromGuild).
///
/// See <https://docs.discord.com/developers/resources/guild#create-guild-ban-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestBanUserFromGuildBody {
    /// Number of seconds to delete messages for, between 0 and 604800 (7 days).
    ///
    /// Defaults to `0`.
    pub delete_message_seconds: Option<u32>,
}

/// Body of [`Route::BulkBanUsersFromGuild`](crate::v10::routes::Route::BulkBanUsersFromGuild).
///
/// See <https://docs.discord.com/developers/resources/guild#bulk-guild-ban-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestBulkBanUsersFromGuildBody {
    /// List of user ids to ban (max 200).
    pub user_ids: Vec<UserId>,
    /// Number of seconds to delete messages for, between 0 and 604800 (7 days).
    ///
    /// Defaults to `0`.
    pub delete_message_seconds: Option<u32>,
}

/// Response of [`Route::BulkBanUsersFromGuild`](crate::v10::routes::Route::BulkBanUsersFromGuild).
///
/// See <https://docs.discord.com/developers/resources/guild#bulk-guild-ban-bulk-ban-response>
#[discord_type]
pub struct RestBulkBanUsersFromGuildResponse {
    /// List of user ids, that were successfully banned.
    pub banned_users: Vec<UserId>,
    /// List of user ids, that were not banned.
    pub failed_users: Vec<UserId>,
}

/// Response of [`Route::GetGuildRolePermissions`](crate::v10::routes::Route::GetGuildRolePermissions).
///
/// See <https://docs.discord.com/developers/resources/guild#get-guild-role-permissions-permissions-response>
#[discord_type]
pub struct RestGetGuildRolePermissionsResponse {
    /// The computed permissions.
    pub permissions: Permissions,
}

/// Body of [`Route::CreateGuildRole`](crate::v10::routes::Route::CreateGuildRole).
///
/// See <https://docs.discord.com/developers/resources/guild#create-guild-role-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateGuildRoleBody {
    /// Name of the role, max 100 characters.
    ///
    /// Defaults to "new role".
    pub name: Option<String>,
    /// Bitwise value of the enabled/disabled permissions.
    ///
    /// Defaults to @everyone permissions in guild.
    pub permissions: Option<Permissions>,
    /// The role's colors.
    ///
    /// Defaults to [default role colors object](https://docs.discord.com/developers/topics/permissions#role-object-default-role-colors-object).
    pub colors: Option<ApiRoleColors>,
    /// Whether the role should be displayed separately in the sidebar.
    ///
    /// Defaults to `false`.
    pub hoist: Option<bool>,
    /// The role's icon image (if the guild has the `ROLE_ICONS` feature).
    pub icon: Option<String>,
    /// The role's unicode emoji as a [standard emoji](https://docs.discord.com/developers/reference#message-formatting) (if the guild has the `ROLE_ICONS` feature).
    pub unicode_emoji: Option<String>,
    /// Whether the role should be mentionable.
    ///
    /// Defaults to `false`.
    pub mentionable: Option<bool>,
}

/// Entry of the list sent as body of [`Route::BulkUpdateGuildRoles`](crate::v10::routes::Route::BulkUpdateGuildRoles).
///
/// See <https://docs.discord.com/developers/resources/guild#modify-guild-role-positions-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestBulkUpdateGuildRolesItem {
    /// Role id.
    pub id: RoleId,
    /// Sorting position of the role (roles with the same position are sorted by id).
    pub position: Option<Option<i32>>,
}

/// Body of [`Route::UpdateGuildRole`](crate::v10::routes::Route::UpdateGuildRole).
///
/// See <https://docs.discord.com/developers/resources/guild#modify-guild-role-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildRoleBody {
    /// Name of the role, max 100 characters.
    pub name: Option<Option<String>>,
    /// Bitwise value of the enabled/disabled permissions.
    pub permissions: Option<Option<Permissions>>,
    /// The role's colors.
    pub colors: Option<Option<ApiRoleColors>>,
    /// Whether the role should be displayed separately in the sidebar.
    pub hoist: Option<Option<bool>>,
    /// The role's icon image (if the guild has the `ROLE_ICONS` feature).
    pub icon: Option<Option<String>>,
    /// The role's unicode emoji as a [standard emoji](https://docs.discord.com/developers/reference#message-formatting) (if the guild has the `ROLE_ICONS` feature).
    pub unicode_emoji: Option<Option<String>>,
    /// Whether the role should be mentionable.
    pub mentionable: Option<Option<bool>>,
}

/// Query string of [`Route::PreviewPruneGuild`](crate::v10::routes::Route::PreviewPruneGuild).
///
/// See <https://docs.discord.com/developers/resources/guild#get-guild-prune-count-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestPreviewPruneGuildQuery {
    /// Number of days to count prune for (1-30).
    ///
    /// Defaults to `7`.
    pub days: Option<u8>,
    /// Role(s) to include, as a comma-delimited list of ids.
    pub include_roles: Option<String>,
}

/// Response of [`Route::PreviewPruneGuild`](crate::v10::routes::Route::PreviewPruneGuild).
///
/// See <https://docs.discord.com/developers/resources/guild#get-guild-prune-count>
#[discord_type]
pub struct RestPreviewPruneGuildResponse {
    /// The number of members that would be removed in a prune operation.
    pub pruned: u32,
}

/// Body of [`Route::PruneGuild`](crate::v10::routes::Route::PruneGuild).
///
/// See <https://docs.discord.com/developers/resources/guild#begin-guild-prune-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestPruneGuildBody {
    /// Number of days to prune (1-30).
    ///
    /// Defaults to `7`.
    pub days: Option<u8>,
    /// Whether `pruned` is returned, discouraged for large guilds.
    ///
    /// Defaults to `true`.
    pub compute_prune_count: Option<bool>,
    /// Role(s) to include.
    pub include_roles: Option<Vec<RoleId>>,
}

/// Response of [`Route::PruneGuild`](crate::v10::routes::Route::PruneGuild).
///
/// See <https://docs.discord.com/developers/resources/guild#begin-guild-prune>
#[discord_type]
pub struct RestPruneGuildResponse {
    /// The number of members that were removed, `None` if `compute_prune_count` was `false`.
    #[nullable]
    pub pruned: Option<u32>,
}

/// Body of [`Route::UpdateGuildWidgetSettings`](crate::v10::routes::Route::UpdateGuildWidgetSettings).
///
/// See <https://docs.discord.com/developers/resources/guild#guild-widget-settings-object-guild-widget-settings-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildWidgetSettingsBody {
    /// Whether the widget is enabled.
    pub enabled: Option<bool>,
    /// The widget channel id.
    pub channel_id: Option<Option<ChannelId>>,
}

/// Response of [`Route::GetGuildVanityUrl`](crate::v10::routes::Route::GetGuildVanityUrl).
///
/// See <https://docs.discord.com/developers/resources/guild#get-guild-vanity-url-example-partial-invite-object>
#[discord_type]
pub struct RestGetGuildVanityUrlResponse {
    /// The vanity invite code, `None` if it is not set.
    #[nullable]
    pub code: Option<String>,
    /// The number of times this invite has been used.
    pub uses: u32,
}

/// Query string of [`Route::GetGuildWidgetPng`](crate::v10::routes::Route::GetGuildWidgetPng).
///
/// See <https://docs.discord.com/developers/resources/guild#get-guild-widget-image-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetGuildWidgetPngQuery {
    /// Style of the widget image returned. Defaults to [`GuildWidgetStyle::Shield`].
    pub style: Option<GuildWidgetStyle>,
}

/// Body of [`Route::UpdateGuildWelcomeScreen`](crate::v10::routes::Route::UpdateGuildWelcomeScreen).
///
/// See <https://docs.discord.com/developers/resources/guild#modify-guild-welcome-screen-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildWelcomeScreenBody {
    /// Whether the welcome screen is enabled.
    pub enabled: Option<Option<bool>>,
    /// Channels linked in the welcome screen and their display options.
    pub welcome_channels: Option<Option<Vec<ApiGuildWelcomeScreenChannel>>>,
    /// The server description to show in the welcome screen.
    pub description: Option<Option<String>>,
}

/// Body of [`Route::PutGuildsOnboarding`](crate::v10::routes::Route::PutGuildsOnboarding).
///
/// See <https://docs.discord.com/developers/resources/guild#modify-guild-onboarding-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestPutGuildsOnboardingBody {
    /// Prompts shown during onboarding and in customize community.
    pub prompts: Option<Vec<RestGuildOnboardingPrompt>>,
    /// Channel IDs that members get opted into automatically.
    pub default_channel_ids: Option<Vec<ChannelId>>,
    /// Whether onboarding is enabled in the guild.
    pub enabled: Option<bool>,
    /// Current mode of onboarding.
    pub mode: Option<GuildOnboardingMode>,
}

/// A prompt of a [`RestPutGuildsOnboardingBody`].
///
/// See <https://docs.discord.com/developers/resources/guild#guild-onboarding-object-onboarding-prompt-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGuildOnboardingPrompt {
    /// ID of the prompt.
    pub id: OnboardingPromptId,
    /// Title of the prompt.
    pub title: String,
    /// Options available within the prompt.
    pub options: Vec<RestGuildOnboardingPromptOption>,
    /// Type of prompt.
    #[serde(rename = "type")]
    pub kind: Option<GuildOnboardingPromptType>,
    /// Indicates whether users are limited to selecting one option for the prompt.
    pub single_select: Option<bool>,
    /// Indicates whether the prompt is required before a user completes the onboarding flow.
    pub required: Option<bool>,
    /// Indicates whether the prompt is present in the onboarding flow. If `false`, the prompt will only appear in the Channels & Roles tab.
    pub in_onboarding: Option<bool>,
}

/// An option of a [`RestGuildOnboardingPrompt`].
///
/// See <https://docs.discord.com/developers/resources/guild#guild-onboarding-object-prompt-option-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGuildOnboardingPromptOption {
    /// Title of the option.
    pub title: String,
    /// ID of the prompt option.
    pub id: Option<OnboardingPromptOptionId>,
    /// IDs for channels a member is added to when the option is selected.
    pub channel_ids: Option<Vec<ChannelId>>,
    /// IDs for [roles](https://docs.discord.com/developers/topics/permissions#role-object) assigned to a member when the option is selected.
    pub role_ids: Option<Vec<RoleId>>,
    /// Emoji ID of the option.
    pub emoji_id: Option<EmojiId>,
    /// Emoji name of the option.
    pub emoji_name: Option<String>,
    /// Whether the emoji is animated.
    pub emoji_animated: Option<bool>,
    /// Description of the option.
    pub description: Option<String>,
}

/// Body of [`Route::UpdateGuildIncidentActions`](crate::v10::routes::Route::UpdateGuildIncidentActions).
///
/// See <https://docs.discord.com/developers/resources/guild#modify-guild-incident-actions-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateGuildIncidentActionsBody {
    /// When invites will be enabled again, up to 24 hours in the future. `null` disables the action.
    pub invites_disabled_until: Option<Option<Timestamp>>,
    /// When direct messages will be enabled again, up to 24 hours in the future. `null` disables the action.
    pub dms_disabled_until: Option<Option<Timestamp>>,
}

/// The new member welcome of a guild, also called the Server Guide.
///
/// See <https://support.discord.com/hc/en-us/articles/13497665141655-Server-Guide-FAQ>
#[discord_type]
pub struct ApiGuildNewMemberWelcome {
    /// The id of the guild.
    pub guild_id: GuildId,
    /// Whether the Server Guide is enabled.
    pub enabled: bool,
    /// The message shown to the new members.
    pub welcome_message: Option<ApiGuildWelcomeMessage>,
    /// What the new members should do first.
    pub new_member_actions: Vec<ApiGuildNewMemberAction>,
    /// The channels shown as resources.
    pub resource_channels: Vec<ApiGuildResourceChannel>,
}

/// The message of an [`ApiGuildNewMemberWelcome`]. Undocumented.
#[discord_type]
pub struct ApiGuildWelcomeMessage {
    /// The members shown as the authors of the message.
    pub author_ids: Vec<UserId>,
    /// The content of the message.
    pub message: String,
}

/// An action of an [`ApiGuildNewMemberWelcome`]. Undocumented.
#[discord_type]
pub struct ApiGuildNewMemberAction {
    /// The channel of the action.
    pub channel_id: ChannelId,
    /// What must be done in the channel.
    pub action_type: GuildNewMemberActionType,
    /// The title of the action.
    pub title: String,
    /// The description of the action.
    pub description: String,
    /// The emoji of the action.
    pub emoji: Option<ApiPartialEmoji>,
    /// The icon hash of the action.
    pub icon: Option<String>,
}

/// What must be done to complete an [`ApiGuildNewMemberAction`]. Undocumented.
#[discord_enum(u8)]
pub enum GuildNewMemberActionType {
    /// View the channel.
    View = 0,
    /// Send a message in the channel.
    Talk = 1,
}

/// A resource channel of an [`ApiGuildNewMemberWelcome`]. Undocumented.
#[discord_type]
pub struct ApiGuildResourceChannel {
    /// The id of the channel.
    pub channel_id: ChannelId,
    /// The title of the resource.
    pub title: String,
    /// The description of the resource.
    pub description: String,
    /// The emoji of the resource.
    pub emoji: Option<ApiPartialEmoji>,
    /// The icon hash of the resource.
    pub icon: Option<String>,
}

/// A request of a user to join a guild. Undocumented.
#[discord_type]
pub struct ApiGuildJoinRequest {
    /// The id of the request.
    pub id: JoinRequestId,
    /// When the request was created.
    pub created_at: Timestamp,
    /// When the request was reviewed.
    #[nullable]
    pub reviewed_at: Option<Timestamp>,
    /// The status of the request.
    #[nullable]
    pub application_status: Option<GuildJoinRequestStatus>,
    /// Why the request was rejected, only set if it was.
    #[nullable]
    pub rejection_reason: Option<String>,
    /// The id of the guild.
    pub guild_id: GuildId,
    /// The id of the user who wants to join.
    pub user_id: UserId,
    /// The user who wants to join.
    pub user: Option<ApiUser>,
    /// The answers to the join request form.
    pub form_responses: Option<Vec<ApiGuildJoinRequestFormResponse>>,
    /// The user who reviewed the request.
    pub actioned_by_user: Option<ApiUser>,
}

/// The status of an [`ApiGuildJoinRequest`]. Undocumented.
#[discord_str_enum(SCREAMING_SNAKE_CASE)]
pub enum GuildJoinRequestStatus {
    /// The form is not submitted yet.
    Started,
    /// Waiting for a review.
    Submitted,
    Rejected,
    Approved,
}

/// A field of the form of an [`ApiGuildJoinRequest`], with its answer. Undocumented.
#[discord_type]
pub struct ApiGuildJoinRequestFormResponse {
    /// The type of the field.
    pub field_type: GuildJoinRequestFormFieldType,
    /// Label shown above the field.
    pub label: Option<String>,
    /// Helper text shown below the label.
    pub description: Option<String>,
    /// Whether the field must be filled in.
    pub required: Option<bool>,
    /// Text shown in the empty input.
    pub placeholder: Option<String>,
    /// The choices of a `MultipleChoice` field.
    pub choices: Option<Vec<String>>,
    /// The terms of a `Terms` field.
    pub values: Option<Vec<String>>,
    /// The answer.
    pub response: Option<GuildJoinRequestFormAnswer>,
}

/// The type of an [`ApiGuildJoinRequestFormResponse`]. Undocumented.
#[discord_str_enum(SCREAMING_SNAKE_CASE)]
pub enum GuildJoinRequestFormFieldType {
    Terms,
    TextInput,
    Paragraph,
    MultipleChoice,
}

/// The answer to an [`ApiGuildJoinRequestFormResponse`]. Undocumented.
#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
#[serde(untagged)]
pub enum GuildJoinRequestFormAnswer {
    /// Whether the terms are accepted.
    Accepted(bool),
    /// The index of the selected choice.
    Choice(u32),
    /// The text of a `TextInput` or `Paragraph` field.
    Text(String),
}

/// Query string of [`Route::GetGuildJoinRequests`](crate::v10::routes::Route::GetGuildJoinRequests). Undocumented.
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestGetGuildJoinRequestsQuery {
    /// Requests with this status.
    pub status: Option<GuildJoinRequestStatus>,
    /// Max number of requests to return (1-100).
    pub limit: Option<u8>,
    /// Requests before this id.
    pub before: Option<JoinRequestId>,
    /// Requests after this id.
    pub after: Option<JoinRequestId>,
}

/// Response of [`Route::GetGuildJoinRequests`](crate::v10::routes::Route::GetGuildJoinRequests). Undocumented.
#[discord_type]
pub struct RestGetGuildJoinRequestsResponse {
    /// The total number of requests.
    pub total: Option<u32>,
    /// The requests.
    pub guild_join_requests: Option<Vec<ApiGuildJoinRequest>>,
}

/// Body of [`Route::ActionGuildJoinRequest`](crate::v10::routes::Route::ActionGuildJoinRequest). Undocumented.
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestActionGuildJoinRequestBody {
    /// [`Approved`](GuildJoinRequestStatus::Approved) or [`Rejected`](GuildJoinRequestStatus::Rejected).
    pub action: GuildJoinRequestStatus,
    /// Why the request is rejected (max 160 characters).
    pub rejection_reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn guild_features_use_the_names_of_the_docs() {
        for (feature, name) in [
            (GuildFeature::Community, "COMMUNITY"),
            (
                GuildFeature::ApplicationCommandPermissionsV2,
                "APPLICATION_COMMAND_PERMISSIONS_V2",
            ),
            (GuildFeature::VanityUrl, "VANITY_URL"),
            (GuildFeature::Unknown("NEW_ONE".into()), "NEW_ONE"),
        ] {
            assert_eq!(serde_json::to_value(&feature).unwrap(), json!(name));
            assert_eq!(
                serde_json::from_value::<GuildFeature>(json!(name)).unwrap(),
                feature
            );
        }
    }

    #[test]
    fn update_member_body_distinguishes_null_from_missing() {
        let body = RestUpdateGuildMemberBody::new()
            .roles([RoleId::new(1)])
            .null_communication_disabled_until();

        assert_eq!(
            serde_json::to_value(body).unwrap(),
            json!({ "roles": ["1"], "communication_disabled_until": null })
        );
    }

    #[test]
    fn communication_is_disabled_only_until_the_timeout_expires() {
        let now = Timestamp::now().as_second();
        let past = Timestamp::from_second(now - 3600).unwrap();
        let future = Timestamp::from_second(now + 3600).unwrap();

        for (until, expected) in [(None, false), (Some(past), false), (Some(future), true)] {
            let data = json!({
                "roles": [], "joined_at": null, "deaf": false, "mute": false, "flags": 0,
                "communication_disabled_until": until,
            });
            let member: ApiGuildMember = serde_json::from_value(data.clone()).unwrap();
            let partial: ApiPartialGuildMember = serde_json::from_value(data).unwrap();

            assert_eq!(member.is_communication_disabled(), expected);
            assert_eq!(partial.is_communication_disabled(), expected);
        }
    }

    #[test]
    fn prune_count_is_null_when_not_computed() {
        let response: RestPruneGuildResponse =
            serde_json::from_value(json!({ "pruned": null })).unwrap();
        assert_eq!(response.pruned, None);
    }
}
