//! Auto moderation types.

use rscord_macros::{DiscordBuilder, discord_enum, discord_type};
use rscord_snowflake::{AutoModerationRuleId, ChannelId, GuildId, RoleId, UserId};

/// A rule checking the content of a guild, with the actions to run when it is triggered.
///
/// See <https://docs.discord.com/developers/resources/auto-moderation#auto-moderation-rule-object-auto-moderation-rule-structure>
#[discord_type]
pub struct ApiAutoModerationRule {
    /// The id of this rule.
    pub id: AutoModerationRuleId,
    /// The id of the guild which this rule belongs to.
    pub guild_id: GuildId,
    /// The rule name.
    pub name: String,
    /// The user which first created this rule.
    pub creator_id: UserId,
    /// The rule event type.
    pub event_type: AutoModerationEventType,
    /// The rule trigger type.
    pub trigger_type: AutoModerationTriggerType,
    /// The rule trigger metadata.
    pub trigger_metadata: ApiAutoModerationTriggerMetadata,
    /// The actions which will execute when the rule is triggered.
    pub actions: Vec<ApiAutoModerationAction>,
    /// Whether the rule is enabled.
    pub enabled: bool,
    /// The role ids that should not be affected by the rule (maximum of 20).
    pub exempt_roles: Vec<RoleId>,
    /// The channel ids that should not be affected by the rule (maximum of 50).
    pub exempt_channels: Vec<ChannelId>,
}

/// What a rule checks.
///
/// See <https://docs.discord.com/developers/resources/auto-moderation#auto-moderation-rule-object-trigger-types>
#[discord_enum(u8)]
pub enum AutoModerationTriggerType {
    /// Check if content contains words from a user defined list of keywords (maximum of 6 per guild).
    Keyword = 1,
    /// Check if content represents generic spam (maximum of 1 per guild).
    Spam = 3,
    /// Check if content contains words from internal pre-defined wordsets (maximum of 1 per guild).
    KeywordPreset = 4,
    /// Check if content contains more unique mentions than allowed (maximum of 1 per guild).
    MentionSpam = 5,
    /// Check if member profile contains words from a user defined list of keywords (maximum of 1 per guild).
    MemberProfile = 6,
}

/// Additional data used to determine whether a rule should be triggered.
///
/// The fields to use depend on the [`AutoModerationTriggerType`] of the rule.
///
/// See <https://docs.discord.com/developers/resources/auto-moderation#auto-moderation-rule-object-trigger-metadata>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiAutoModerationTriggerMetadata {
    /// Substrings which will be searched for in content (maximum of 1000).
    ///
    /// For `Keyword` and `MemberProfile`.
    pub keyword_filter: Option<Vec<String>>,
    /// Regular expression patterns (Rust flavored) which will be matched against content (maximum of 10).
    ///
    /// For `Keyword` and `MemberProfile`.
    pub regex_patterns: Option<Vec<String>>,
    /// The internally pre-defined wordsets which will be searched for in content.
    ///
    /// For `KeywordPreset`.
    pub presets: Option<Vec<AutoModerationKeywordPresetType>>,
    /// Substrings which should not trigger the rule (maximum of 100, or 1000 for `KeywordPreset`).
    ///
    /// For `Keyword`, `KeywordPreset` and `MemberProfile`.
    pub allow_list: Option<Vec<String>>,
    /// Total number of unique role and user mentions allowed per message (maximum of 50).
    ///
    /// For `MentionSpam`.
    pub mention_total_limit: Option<u8>,
    /// Whether to automatically detect mention raids.
    ///
    /// For `MentionSpam`.
    pub mention_raid_protection_enabled: Option<bool>,
}

/// A wordset defined by Discord.
///
/// See <https://docs.discord.com/developers/resources/auto-moderation#auto-moderation-rule-object-keyword-preset-types>
#[discord_enum(u8)]
pub enum AutoModerationKeywordPresetType {
    /// Words that may be considered forms of swearing or cursing.
    Profanity = 1,
    /// Words that refer to sexually explicit behavior or activity.
    SexualContent = 2,
    /// Personal insults or words that may be considered hate speech.
    Slurs = 3,
}

/// In what event context a rule should be checked.
///
/// See <https://docs.discord.com/developers/resources/auto-moderation#auto-moderation-rule-object-event-types>
#[discord_enum(u8)]
pub enum AutoModerationEventType {
    /// When a member sends or edits a message in the guild.
    MessageSend = 1,
    /// When a member edits their profile.
    MemberUpdate = 2,
}

/// An action which will execute whenever a rule is triggered.
///
/// See <https://docs.discord.com/developers/resources/auto-moderation#auto-moderation-action-object-auto-moderation-action-structure>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiAutoModerationAction {
    /// The type of action.
    #[serde(rename = "type")]
    pub kind: AutoModerationActionType,
    /// Additional metadata needed during execution for this specific action type.
    pub metadata: Option<ApiAutoModerationActionMetadata>,
}

/// What an [`ApiAutoModerationAction`] does.
///
/// See <https://docs.discord.com/developers/resources/auto-moderation#auto-moderation-action-object-action-types>
#[discord_enum(u8)]
pub enum AutoModerationActionType {
    /// Blocks a member's message and prevents it from being posted.
    BlockMessage = 1,
    /// Logs user content to a specified channel.
    SendAlertMessage = 2,
    /// Timeout user for a specified duration.
    ///
    /// Only for the `Keyword` and `MentionSpam` rules.
    Timeout = 3,
    /// Prevents a member from using text, voice, or other interactions.
    BlockMemberInteraction = 4,
}

/// Additional data used when an action is executed.
///
/// See <https://docs.discord.com/developers/resources/auto-moderation#auto-moderation-action-object-action-metadata>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct ApiAutoModerationActionMetadata {
    /// Channel to which user content should be logged.
    ///
    /// For `SendAlertMessage`.
    pub channel_id: Option<ChannelId>,
    /// Timeout duration in seconds (maximum of 2419200, 4 weeks).
    ///
    /// For `Timeout`.
    pub duration_seconds: Option<u32>,
    /// Additional explanation that will be shown to members whenever their message is blocked (maximum of 150 characters).
    ///
    /// For `BlockMessage`.
    pub custom_message: Option<String>,
}

/// Body of [`Route::CreateAutoModerationRule`](crate::v10::routes::Route::CreateAutoModerationRule).
///
/// See <https://docs.discord.com/developers/resources/auto-moderation#create-auto-moderation-rule-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateAutoModerationRuleBody {
    /// The rule name.
    pub name: String,
    /// The event type.
    pub event_type: AutoModerationEventType,
    /// The trigger type.
    pub trigger_type: AutoModerationTriggerType,
    /// The actions which will execute when the rule is triggered.
    pub actions: Vec<ApiAutoModerationAction>,
    /// The trigger metadata. Can be omitted for the `Spam` trigger type.
    pub trigger_metadata: Option<ApiAutoModerationTriggerMetadata>,
    /// Whether the rule is enabled (`false` by default).
    pub enabled: Option<bool>,
    /// The role ids that should not be affected by the rule (maximum of 20).
    pub exempt_roles: Option<Vec<RoleId>>,
    /// The channel ids that should not be affected by the rule (maximum of 50).
    pub exempt_channels: Option<Vec<ChannelId>>,
}

/// Body of [`Route::UpdateAutoModerationRule`](crate::v10::routes::Route::UpdateAutoModerationRule).
///
/// See <https://docs.discord.com/developers/resources/auto-moderation#modify-auto-moderation-rule-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateAutoModerationRuleBody {
    /// The rule name.
    pub name: Option<String>,
    /// The event type.
    pub event_type: Option<AutoModerationEventType>,
    /// The trigger metadata.
    pub trigger_metadata: Option<ApiAutoModerationTriggerMetadata>,
    /// The actions which will execute when the rule is triggered.
    pub actions: Option<Vec<ApiAutoModerationAction>>,
    /// Whether the rule is enabled.
    pub enabled: Option<bool>,
    /// The role ids that should not be affected by the rule (maximum of 20).
    pub exempt_roles: Option<Vec<RoleId>>,
    /// The channel ids that should not be affected by the rule (maximum of 50).
    pub exempt_channels: Option<Vec<ChannelId>>,
}
