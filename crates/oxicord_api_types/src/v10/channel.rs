use oxicord_macros::{discord_bitflags, discord_enum, discord_type};
use oxicord_snowflake::{ApplicationId, ChannelId, MessageId, RoleId, WebhookId};

use crate::v10::{components::ApiComponent, embeds::ApiEmbed, user::ApiUser};
use jiff::Timestamp;

#[derive(Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize)]
#[serde(untagged)]
pub enum MessageNonce {
    Integer(u64),
    String(String),
}

/// <https://discord.com/developers/docs/resources/channel#channel-object-channel-types>
#[discord_enum(u8)]
pub enum ChannelType {
    /// A text channel within a guild
    GuildText = 0,
    /// A direct message between users
    Dm = 1,
    /// A voice channel within a guild
    GuildVoice = 2,
    /// A direct message between multiple users
    GroupDm = 3,
    /// An organizational category that contains up to 50 channels
    GuildCategory = 4,
    /// A channel that users can follow and crosspost into their own guild
    GuildAnnouncement = 5,
    /// A temporary sub-channel within a Guild Announcement channel
    AnnouncementThread = 10,
    /// A temporary sub-channel within a Guild Text or Guild Forum channel
    PublicThread = 11,
    /// A temporary sub-channel within a Guild Text channel that is only viewable by those invited and those with the Manage Threads permission
    PrivateThread = 12,
    /// A voice channel for hosting events with an audience
    GuildStageVoice = 13,
    /// The channel in a Student Hub containing the listed servers
    GuildDirectory = 14,
    /// A channel that can only contain threads
    GuildForum = 15,
    /// A channel like forum channels but contains media for server subscriptions
    GuildMedia = 16,
}

#[discord_type]
pub struct ApiPartialChannel {
    /// The id of the channel
    pub id: ChannelId,
    /// The type of the channel
    #[serde(rename = "type")]
    pub channel_type: ChannelType,
    /// The name of the channel
    #[serde(default)]
    pub name: Option<String>,
}

/// <https://discord.com/developers/docs/resources/channel#message-object-message-types>
#[discord_enum(u8)]
pub enum MessageType {
    Default = 0,
    RecipientAdd = 1,
    RecipientRemove = 2,
    Call = 3,
    ChannelNameChange = 4,
    ChannelIconChange = 5,
    ChannelPinnedMessage = 6,
    UserJoin = 7,
    GuildBoost = 8,
    GuildBoostTier1 = 9,
    GuildBoostTier2 = 10,
    GuildBoostTier3 = 11,
    ChannelFollowAdd = 12,
    GuildDiscoveryDisqualified = 14,
    GuildDiscoveryRequalified = 15,
    GuildDiscoveryGracePeriodInitialWarning = 16,
    GuildDiscoveryGracePeriodFinalWarning = 17,
    ThreadCreated = 18,
    Reply = 19,
    ChatInputCommand = 20,
    ThreadStarterMessage = 21,
    GuildInviteReminder = 22,
    ContextMenuCommand = 23,
    AutoModerationAction = 24,
    RoleSubscriptionPurchase = 25,
    InteractionPremiumUpsell = 26,
    StageStart = 27,
    StageEnd = 28,
    StageSpeaker = 29,
    StageTopic = 31,
    GuildApplicationPremiumSubscription = 32,
    GuildIncidentAlertModeEnabled = 36,
    GuildIncidentAlertModeDisabled = 37,
    GuildIncidentReportRaid = 38,
    GuildIncidentReportFalseAlarm = 39,
    PurchaseNotification = 44,
    PollResult = 46,
}

discord_bitflags! {
    /// <https://discord.com/developers/docs/resources/channel#message-object-message-flags>
    pub struct MessageFlags: u64 {
        const CROSSPOSTED = 1 << 0;
        const IS_CROSSPOST = 1 << 1;
        const SUPPRESS_EMBEDS = 1 << 2;
        const SOURCE_MESSAGE_DELETED = 1 << 3;
        const URGENT = 1 << 4;
        const HAS_THREAD = 1 << 5;
        const EPHEMERAL = 1 << 6;
        const LOADING = 1 << 7;
        const FAILED_TO_MENTION_SOME_ROLES_IN_THREAD = 1 << 8;
        const SUPPRESS_NOTIFICATIONS = 1 << 12;
        const IS_VOICE_MESSAGE = 1 << 13;
        const HAS_SNAPSHOT = 1 << 14;
        const IS_COMPONENTS_V2 = 1 << 15;
    }
}

#[discord_type]
pub struct ApiCreateMessage {
    /// Contents of the message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<ApiEmbed>>,
    /// Message flags combined as a bitfield.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,
    /// Sent if the message contains components like buttons, action rows, or other interactive components.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<ApiComponent>>,
}

/// <https://discord.com/developers/docs/resources/channel#message-object>
#[discord_type]
pub struct ApiMessage {
    /// ID of the message.
    pub id: MessageId,
    /// ID of the channel the message was sent in.
    pub channel_id: ChannelId,
    /// The author of this message (not guaranteed to be a valid user).
    pub author: ApiUser,
    /// Contents of the message.
    pub content: String,
    /// When this message was sent.
    pub timestamp: Timestamp,
    /// Timestamp when this message was edited (or null if never).
    #[serde(default)]
    pub edited_timestamp: Option<Timestamp>,
    /// Whether this was a TTS message.
    pub tts: bool,
    /// Whether this message mentions everyone.
    pub mention_everyone: bool,
    /// Users specifically mentioned in the message.
    #[serde(default)]
    pub mentions: Vec<ApiUser>,
    /// Array of role object ids.
    #[serde(default)]
    pub mention_roles: Vec<RoleId>,
    // Channels specifically mentioned in this message.
    // pub mention_channels: Option<Vec<ApiChannelMention>>,
    // Any attached files that are not referenced in embeds or components.
    // pub attachments: Vec<ApiAttachment>,
    /// Any embedded content.
    #[serde(default)]
    pub embeds: Vec<ApiEmbed>,
    // Reactions to the message.
    // pub reactions: Option<Vec<ApiReaction>>,
    /// Used for validating a message was sent.
    #[serde(default)]
    pub nonce: Option<MessageNonce>,
    /// Whether this message is pinned.
    pub pinned: bool,
    /// If the message is generated by a webhook, this is the webhook's id.
    #[serde(default)]
    pub webhook_id: Option<WebhookId>,
    /// Type of message.
    #[serde(rename = "type")]
    pub message_type: MessageType,
    // sent with Rich Presence-related chat embeds.
    // pub activity: Option<ApiMessageActivity>,
    // Sent with Rich Presence-related chat embeds.
    // pub application: Option<ApiPartialApplication>,
    /// If the message is an Interaction or application-owned webhook, this is the id of the application.
    #[serde(default)]
    pub application_id: Option<ApplicationId>,
    /// Message flags combined as a bitfield.
    #[serde(default)]
    pub flags: Option<MessageFlags>,
    // data showing the source of a crosspost, channel follow add, pin, or reply message.
    // pub message_reference: Option<ApiMessageReference>,
    // the message associated with the message_reference.
    // pub message_snapshots: Option<Vec<ApiMessageSnapshot>>,
    /// The message associated with the message_reference.
    #[serde(default)]
    pub referenced_message: Option<Box<ApiMessage>>,
    // Sent if the message is sent as a result of an interaction.
    // pub interaction_metadata: Option<ApiMessageInteractionMetadata>,
    // Deprecated in favor of interaction_metadata; sent if the message is a response to an interaction.
    // pub interaction: Option<ApiMessageInteraction>,
    // the thread that was started from this message, includes thread member object.
    // pub thread: Option<ApiChannel>,
    /// Sent if the message contains components like buttons, action rows, or other interactive components.
    #[serde(default)]
    pub components: Option<Vec<ApiComponent>>,
    // sent if the message contains stickers.
    // pub sticker_items: Option<Vec<ApiStickerItem>>,
    // Deprecated the stickers sent with the message.
    // pub stickers: Option<Vec<ApiSticker>>,
    /// A generally increasing integer (there may be gaps or duplicates) that represents the approximate position of the message in a thread, it can be used to estimate the relative position of the message in a thread in company with `total_message_sent` on parent thread.
    #[serde(default)]
    pub position: Option<i32>,
    // data of the role subscription purchase or premium upsell that prompted this ROLE_SUBSCRIPTION_PURCHASE message.
    // pub role_subscription_data: Option<ApiRoleSubscriptionData>,
    // data for users, members, channels, and roles referenced in this message.
    // pub resolved: Option<ApiResolved>,
    // A poll!.
    // pub poll: Option<ApiPoll>,
    // the call associated with the message.
    // pub call: Option<ApiMessageCall>,
    // the custom client-side theme shared via the message.
    // pub shared_client_theme: Option<ApiSharedClientTheme>,
    /// The user who triggered this message if not the `author`, e.g. the user who added the bot for a bot join message.
    #[serde(default)]
    pub actor: Option<ApiUser>,
}
