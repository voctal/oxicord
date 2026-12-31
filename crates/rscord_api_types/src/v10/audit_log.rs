//! Audit log types.

use rscord_macros::{DiscordBuilder, discord_enum, discord_type};
use rscord_snowflake::{AnyId, ApplicationId, AuditLogEntryId, ChannelId, MessageId, UserId};

use crate::v10::{
    auto_moderation::ApiAutoModerationRule,
    channel::ApiChannel,
    interactions::ApiApplicationCommand,
    scheduled_event::ApiGuildScheduledEvent,
    user::{ApiPartialGuildIntegration, ApiUser},
    webhook::ApiWebhook,
};

/// The audit log of a guild, with the objects its entries refer to.
///
/// See <https://docs.discord.com/developers/resources/audit-log#audit-log-object-audit-log-structure>
#[discord_type]
pub struct ApiAuditLog {
    /// List of application commands referenced in the audit log.
    pub application_commands: Vec<ApiApplicationCommand>,
    /// List of audit log entries, sorted from most to least recent.
    pub audit_log_entries: Vec<ApiAuditLogEntry>,
    /// List of auto moderation rules referenced in the audit log.
    pub auto_moderation_rules: Vec<Option<ApiAutoModerationRule>>,
    /// List of guild scheduled events referenced in the audit log.
    pub guild_scheduled_events: Vec<ApiGuildScheduledEvent>,
    /// List of partial integration objects.
    pub integrations: Vec<ApiPartialGuildIntegration>,
    /// List of threads referenced in the audit log.
    ///
    /// Threads referenced in `THREAD_CREATE` and `THREAD_UPDATE` events are included in the threads map since archived threads might not be kept in memory by clients.
    pub threads: Vec<ApiChannel>,
    /// List of users referenced in the audit log.
    pub users: Vec<ApiUser>,
    /// List of webhooks referenced in the audit log.
    pub webhooks: Vec<ApiWebhook>,
}

/// A single administrative action.
///
/// See <https://docs.discord.com/developers/resources/audit-log#audit-log-entry-object-audit-log-entry-structure>
#[discord_type]
pub struct ApiAuditLogEntry {
    /// ID of the affected entity (webhook, user, role, etc.).
    ///
    /// For `ApplicationCommandPermissionUpdate` events, it is the command or application id.
    #[nullable]
    pub target_id: Option<AnyId>,
    /// Changes made to the `target_id`.
    pub changes: Option<Vec<ApiAuditLogChange>>,
    /// User or app that made the changes.
    #[nullable]
    pub user_id: Option<UserId>,
    /// ID of the entry.
    pub id: AuditLogEntryId,
    /// Type of action that occurred.
    pub action_type: AuditLogEvent,
    /// Additional info for certain event types.
    pub options: Option<ApiAuditLogEntryOptions>,
    /// Reason for the change (1-512 characters).
    pub reason: Option<String>,
}

/// A change of an [`ApiAuditLogEntry`].
///
/// The type of the values depends on the key, so they are not parsed.
///
/// If `new_value` is not present in the change object while `old_value` is, it indicates that the property has been reset or set to `null`.
///
/// See <https://docs.discord.com/developers/resources/audit-log#audit-log-change-object-audit-log-change-structure>
#[discord_type]
pub struct ApiAuditLogChange {
    /// New value of the key.
    pub new_value: Option<serde_json::Value>,
    /// Old value of the key.
    pub old_value: Option<serde_json::Value>,
    /// Name of the changed entity, with a few [exceptions](https://docs.discord.com/developers/resources/audit-log#audit-log-change-object-audit-log-change-exceptions).
    pub key: String,
}

/// Additional info of an [`ApiAuditLogEntry`]. Which fields are set depends on its event.
///
/// See <https://docs.discord.com/developers/resources/audit-log#audit-log-entry-object-optional-audit-entry-info>
#[discord_type]
pub struct ApiAuditLogEntryOptions {
    /// ID of the app whose permissions were targeted.
    pub application_id: Option<ApplicationId>,
    /// Name of the auto moderation rule that was triggered.
    pub auto_moderation_rule_name: Option<String>,
    /// Trigger type of the auto moderation rule that was triggered.
    pub auto_moderation_rule_trigger_type: Option<String>,
    /// Channel in which the entities were targeted.
    pub channel_id: Option<ChannelId>,
    /// Number of entities that were targeted, or number of position updates.
    pub count: Option<String>,
    /// Number of days after which inactive members were kicked.
    pub delete_member_days: Option<String>,
    /// ID of the overwritten entity.
    pub id: Option<AnyId>,
    /// Number of members removed by the prune.
    pub members_removed: Option<String>,
    /// ID of the message that was targeted.
    pub message_id: Option<MessageId>,
    /// Name of the role if `kind` is `"0"` (not present if it is `"1"`).
    pub role_name: Option<String>,
    /// Type of overwritten entity, role (`"0"`) or member (`"1"`).
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// The type of integration which performed the action.
    pub integration_type: Option<String>,
    /// The new voice channel status.
    pub status: Option<String>,
}

/// The action an [`ApiAuditLogEntry`] is about.
///
/// See <https://docs.discord.com/developers/resources/audit-log#audit-log-entry-object-audit-log-events>
#[discord_enum(u8)]
pub enum AuditLogEvent {
    GuildUpdate = 1,
    ChannelCreate = 10,
    ChannelUpdate = 11,
    ChannelDelete = 12,
    ChannelOverwriteCreate = 13,
    ChannelOverwriteUpdate = 14,
    ChannelOverwriteDelete = 15,
    ChannelPositionUpdate = 16,
    MemberKick = 20,
    MemberPrune = 21,
    MemberBanAdd = 22,
    MemberBanRemove = 23,
    MemberUpdate = 24,
    MemberRoleUpdate = 25,
    MemberMove = 26,
    MemberDisconnect = 27,
    BotAdd = 28,
    RoleCreate = 30,
    RoleUpdate = 31,
    RoleDelete = 32,
    RolePositionUpdate = 33,
    InviteCreate = 40,
    InviteUpdate = 41,
    InviteDelete = 42,
    WebhookCreate = 50,
    WebhookUpdate = 51,
    WebhookDelete = 52,
    EmojiCreate = 60,
    EmojiUpdate = 61,
    EmojiDelete = 62,
    MessageDelete = 72,
    MessageBulkDelete = 73,
    MessagePin = 74,
    MessageUnpin = 75,
    IntegrationCreate = 80,
    IntegrationUpdate = 81,
    IntegrationDelete = 82,
    StageInstanceCreate = 83,
    StageInstanceUpdate = 84,
    StageInstanceDelete = 85,
    StickerCreate = 90,
    StickerUpdate = 91,
    StickerDelete = 92,
    GuildScheduledEventCreate = 100,
    GuildScheduledEventUpdate = 101,
    GuildScheduledEventDelete = 102,
    ThreadCreate = 110,
    ThreadUpdate = 111,
    ThreadDelete = 112,
    ApplicationCommandPermissionUpdate = 121,
    SoundboardSoundCreate = 130,
    SoundboardSoundUpdate = 131,
    SoundboardSoundDelete = 132,
    AutoModerationRuleCreate = 140,
    AutoModerationRuleUpdate = 141,
    AutoModerationRuleDelete = 142,
    AutoModerationBlockMessage = 143,
    AutoModerationFlagToChannel = 144,
    AutoModerationUserCommunicationDisabled = 145,
    AutoModerationQuarantineUser = 146,
    CreatorMonetizationRequestCreated = 150,
    CreatorMonetizationTermsAccepted = 151,
    OnboardingPromptCreate = 163,
    OnboardingPromptUpdate = 164,
    OnboardingPromptDelete = 165,
    OnboardingCreate = 166,
    OnboardingUpdate = 167,
    GuildHomeFeatureItem = 171,
    GuildHomeRemoveItem = 172,
    HarmfulLinksBlockedMessage = 180,
    HomeSettingsCreate = 190,
    HomeSettingsUpdate = 191,
    VoiceChannelStatusCreate = 192,
    VoiceChannelStatusDelete = 193,
    GuildScheduledEventExceptionCreate = 200,
    GuildScheduledEventExceptionUpdate = 201,
    GuildScheduledEventExceptionDelete = 202,
    GuildProfileUpdate = 211,
}

/// Query string of [`Route::ListGuildAuditLogEntries`](crate::v10::routes::Route::ListGuildAuditLogEntries).
///
/// See <https://docs.discord.com/developers/resources/audit-log#get-guild-audit-log-query-string-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestListGuildAuditLogEntriesQuery {
    /// Entries from a specific user ID.
    pub user_id: Option<UserId>,
    /// Entries for a specific target (webhook, user, role, etc.).
    pub target_id: Option<AnyId>,
    /// Entries for a specific audit log event.
    pub action_type: Option<AuditLogEvent>,
    /// Entries with ID less than a specific audit log entry ID.
    pub before: Option<AuditLogEntryId>,
    /// Entries with ID greater than a specific audit log entry ID.
    pub after: Option<AuditLogEntryId>,
    /// Maximum number of entries (between 1-100) to return, defaults to 50.
    pub limit: Option<u8>,
}
