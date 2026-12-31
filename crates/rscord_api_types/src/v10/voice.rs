//! Voice types.
//!
//! The types of the voice gateway are not here, as they are not a part of this API.

use jiff::Timestamp;
use rscord_macros::{DiscordBuilder, discord_type};
use rscord_snowflake::{ChannelId, GuildId, UserId};

use crate::v10::guild::ApiGuildMember;

/// A user's voice connection status.
///
/// See <https://docs.discord.com/developers/resources/voice#voice-state-object-voice-state-structure>
#[discord_type]
pub struct ApiVoiceState {
    /// The guild id this voice state is for.
    ///
    /// Missing from the voice states of the `GUILD_CREATE` gateway event.
    pub guild_id: Option<GuildId>,
    /// The channel id this user is connected to, `None` when the user left.
    #[nullable]
    pub channel_id: Option<ChannelId>,
    /// The user id this voice state is for.
    pub user_id: UserId,
    /// The guild member this voice state is for.
    pub member: Option<ApiGuildMember>,
    /// The session id for this voice state.
    pub session_id: String,
    /// Whether this user is deafened by the server.
    pub deaf: bool,
    /// Whether this user is muted by the server.
    pub mute: bool,
    /// Whether this user is locally deafened.
    pub self_deaf: bool,
    /// Whether this user is locally muted.
    pub self_mute: bool,
    /// Whether this user is streaming using "Go Live".
    pub self_stream: Option<bool>,
    /// Whether this user's camera is enabled.
    // Missing from the example of the documentation.
    #[serde(default)]
    pub self_video: bool,
    /// Whether this user's permission to speak is denied.
    pub suppress: bool,
    /// The time at which the user requested to speak.
    #[nullable]
    pub request_to_speak_timestamp: Option<Timestamp>,
}

/// A region a voice channel can be hosted in.
///
/// See <https://docs.discord.com/developers/resources/voice#voice-region-object-voice-region-structure>
#[discord_type]
pub struct ApiVoiceRegion {
    /// Unique id for the region.
    pub id: String,
    /// Name of the region.
    pub name: String,
    /// `true` for a single server that is closest to the current user's client.
    pub optimal: bool,
    /// Whether this is a deprecated voice region (avoid switching to these).
    pub deprecated: bool,
    /// Whether this is a custom voice region (used for events/etc).
    pub custom: bool,
}

/// Body of [`Route::UpdateSelfVoiceState`](crate::v10::routes::Route::UpdateSelfVoiceState).
///
/// See <https://docs.discord.com/developers/resources/voice#modify-current-user-voice-state-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateSelfVoiceStateBody {
    /// The id of the channel the user is currently in.
    pub channel_id: Option<ChannelId>,
    /// Toggles the user's suppress state.
    pub suppress: Option<bool>,
    /// Sets the user's request to speak. `null` removes the request.
    pub request_to_speak_timestamp: Option<Option<Timestamp>>,
}

/// Body of [`Route::UpdateVoiceState`](crate::v10::routes::Route::UpdateVoiceState).
///
/// See <https://docs.discord.com/developers/resources/voice#modify-user-voice-state-json-params>
#[discord_type]
#[derive(DiscordBuilder)]
pub struct RestUpdateVoiceStateBody {
    /// The id of the channel the user is currently in.
    pub channel_id: Option<ChannelId>,
    /// Toggles the user's suppress state.
    pub suppress: Option<bool>,
}
