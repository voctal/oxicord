//! Stage instance types.

use rscord_macros::{DiscordBuilder, discord_enum, discord_type};
use rscord_snowflake::{ChannelId, GuildId, ScheduledEventId, StageInstanceId};

/// Information about a live stage.
///
/// See <https://docs.discord.com/developers/resources/stage-instance#stage-instance-object-stage-instance-structure>
#[discord_type]
pub struct ApiStageInstance {
    /// The id of this stage instance.
    pub id: StageInstanceId,
    /// The guild id of the associated stage channel.
    pub guild_id: GuildId,
    /// The id of the associated stage channel.
    pub channel_id: ChannelId,
    /// The topic of the stage instance (1-120 characters).
    pub topic: String,
    /// The [privacy level](StageInstancePrivacyLevel) of the stage instance.
    pub privacy_level: StageInstancePrivacyLevel,
    /// Whether or not stage discovery is disabled (deprecated).
    pub discoverable_disabled: bool,
    /// The id of the scheduled event for this stage instance.
    #[nullable]
    pub guild_scheduled_event_id: Option<ScheduledEventId>,
}

/// Who can see a stage instance.
///
/// See <https://docs.discord.com/developers/resources/stage-instance#stage-instance-object-privacy-level>
#[discord_enum(u8)]
pub enum StageInstancePrivacyLevel {
    /// The stage instance is visible publicly (deprecated).
    Public = 1,
    /// The stage instance is visible to only guild members.
    GuildOnly = 2,
}

/// Body of [`Route::CreateStageInstance`](crate::v10::routes::Route::CreateStageInstance).
///
/// See <https://docs.discord.com/developers/resources/stage-instance#create-stage-instance-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestCreateStageInstanceBody {
    /// The id of the stage channel.
    pub channel_id: ChannelId,
    /// The topic of the stage instance (1-120 characters).
    pub topic: String,
    /// The privacy level of the stage instance (default [`StageInstancePrivacyLevel::GuildOnly`]).
    pub privacy_level: Option<StageInstancePrivacyLevel>,
    /// Notify `@everyone` that a stage instance has started.
    ///
    /// The stage moderator must have the `MENTION_EVERYONE` permission for this notification to be sent.
    pub send_start_notification: Option<bool>,
    /// The guild scheduled event associated with this stage instance.
    pub guild_scheduled_event_id: Option<ScheduledEventId>,
}

/// Body of [`Route::UpdateStageInstance`](crate::v10::routes::Route::UpdateStageInstance).
///
/// See <https://docs.discord.com/developers/resources/stage-instance#modify-stage-instance-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateStageInstanceBody {
    /// The topic of the stage instance (1-120 characters).
    pub topic: Option<String>,
    /// The privacy level of the stage instance.
    pub privacy_level: Option<StageInstancePrivacyLevel>,
}
