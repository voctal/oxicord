//! Gateway types, behind the `gateway` feature.

use crate::v10::{
    application::{ApiPartialApplication, ApplicationFlags},
    audit_log::ApiAuditLogEntry,
    auto_moderation::{ApiAutoModerationAction, AutoModerationTriggerType},
    channel::{ApiChannel, ApiMessage, ApiThreadMember, ChannelType, ReactionType},
    emoji::{ApiEmoji, ApiPartialEmoji},
    guild::{
        ApiGuild, ApiGuildIntegration, ApiGuildMember, ApiPartialGuildMember, ApiUnavailableGuild,
    },
    invite::InviteTargetType,
    role::ApiRole,
    scheduled_event::ApiGuildScheduledEvent,
    soundboard::ApiSoundboardSound,
    stage_instance::ApiStageInstance,
    sticker::ApiSticker,
    user::{ApiUser, PresenceStatus},
    voice::ApiVoiceState,
};
use jiff::Timestamp;
use rscord_macros::{discord_bitflags, discord_enum, discord_str_enum, discord_type};
use rscord_snowflake::{
    ApplicationId, AutoModerationRuleId, ChannelId, EmojiId, GuildId, IntegrationId, MessageId,
    RoleId, ScheduledEventExceptionId, ScheduledEventId, SoundboardSoundId, UserId,
};
use serde::Serialize;

/// See <https://docs.discord.com/developers/topics/opcodes-and-status-codes#gateway-gateway-opcodes>
#[discord_enum(u8)]
pub enum GatewayOpcode {
    /// An event was dispatched.
    ///
    /// Client Action: Receive
    Dispatch = 0,
    /// Fired periodically by the client to keep the connection alive.
    ///
    /// Client Action: Send/Receive
    Heartbeat = 1,
    /// Starts a new session during the initial handshake.
    ///
    /// Client Action: Send
    Identify = 2,
    /// Update the client's presence.
    ///
    /// Client Action: Send
    PresenceUpdate = 3,
    /// Used to join/leave or move between voice channels.
    ///
    /// Client Action: Send
    VoiceStateUpdate = 4,
    /// Resume a previous session that was disconnected.
    ///
    /// Client Action: Send
    Resume = 6,
    /// You should attempt to reconnect and resume immediately.
    ///
    /// Client Action: Receive
    Reconnect = 7,
    /// Request information about offline guild members in a large guild.
    ///
    /// Client Action: Send
    RequestGuildMembers = 8,
    /// The session has been invalidated. You should reconnect and identify/resume accordingly.
    ///
    /// Client Action: Receive
    InvalidSession = 9,
    /// Sent immediately after connecting, contains the `heartbeat_interval` to use.
    ///
    /// Client Action: Receive
    Hello = 10,
    /// Sent in response to receiving a heartbeat to acknowledge that it has been received.
    ///
    /// Client Action: Receive
    HeartbeatAck = 11,
    /// Request information about soundboard sounds in a set of guilds.
    ///
    /// Client Action: Send
    RequestSoundboardSounds = 31,
    /// Request ephemeral channel data for channels in a guild.
    ///
    /// Client Action: Send
    RequestChannelInfo = 43,
}

/// See <https://docs.discord.com/developers/topics/opcodes-and-status-codes#gateway-gateway-close-event-codes>
#[discord_enum(u16)]
pub enum GatewayCloseCode {
    /// We're not sure what went wrong. Try reconnecting?
    ///
    /// Should reconnect: true
    UnknownError = 4_000,
    /// You sent an invalid Gateway opcode or an invalid payload for an opcode. Don't do that!
    ///
    /// See <https://docs.discord.com/developers/topics/opcodes-and-status-codes#gateway-gateway-opcodes>
    ///
    /// Should reconnect: true
    UnknownOpcode = 4_001,
    /// You sent an invalid payload to Discord. Don't do that!
    ///
    /// See <https://docs.discord.com/developers/events/gateway#sending-events>
    ///
    /// Should reconnect: true
    DecodeError = 4_002,
    /// You sent us a payload prior to identifying, or this session has been invalidated.
    ///
    /// See <https://docs.discord.com/developers/events/gateway#identifying>
    ///
    /// Should reconnect: true
    NotAuthenticated = 4_003,
    /// The account token sent with your identify payload is incorrect.
    ///
    /// See <https://docs.discord.com/developers/events/gateway-events#identify>
    ///
    /// Should reconnect: false
    AuthenticationFailed = 4_004,
    /// You sent more than one identify payload. Don't do that!
    ///
    /// Should reconnect: true
    AlreadyAuthenticated = 4_005,
    /// The sequence sent when resuming the session was invalid. Reconnect and start a new session.
    ///
    /// See <https://docs.discord.com/developers/events/gateway-events#resume>
    ///
    /// Should reconnect: true
    InvalidSeq = 4_007,
    /// Woah nelly! You're sending payloads to us too quickly. Slow it down! You will be disconnected on receiving this.
    ///
    /// Should reconnect: true
    RateLimited = 4_008,
    /// Your session timed out. Reconnect and start a new one.
    ///
    /// Should reconnect: true
    SessionTimedOut = 4_009,
    /// You sent us an invalid shard when identifying.
    ///
    /// See <https://docs.discord.com/developers/events/gateway#sharding>
    ///
    /// Should reconnect: false
    InvalidShard = 4_010,
    /// The session would have handled too many guilds - you are required to shard your connection in order to connect.
    ///
    /// See <https://docs.discord.com/developers/events/gateway#sharding>
    ///
    /// Should reconnect: false
    ShardingRequired = 4_011,
    /// You sent an invalid version for the gateway.
    ///
    /// Should reconnect: false
    InvalidApiVersion = 4_012,
    /// You sent an invalid intent for a Gateway Intent. You may have incorrectly calculated the bitwise value.
    ///
    /// See <https://docs.discord.com/developers/events/gateway#gateway-intents>
    ///
    /// Should reconnect: false
    InvalidIntents = 4_013,
    /// You sent a disallowed intent for a Gateway Intent.
    /// You may have tried to specify an intent that you have not enabled or are not approved for.
    ///
    /// See <https://docs.discord.com/developers/events/gateway#gateway-intents>
    ///
    /// See <https://docs.discord.com/developers/events/gateway#privileged-intents>
    ///
    /// Should reconnect: false
    DisallowedIntents = 4_014,
}

impl GatewayCloseCode {
    /// Whether the client may open a new connection after this close code.
    ///
    /// Unknown codes are considered recoverable.
    pub const fn can_reconnect(self) -> bool {
        !matches!(
            self,
            Self::AuthenticationFailed
                | Self::InvalidShard
                | Self::ShardingRequired
                | Self::InvalidApiVersion
                | Self::InvalidIntents
                | Self::DisallowedIntents
        )
    }

    /// Whether the session is still valid after this close code, meaning the client can resume it.
    pub const fn can_resume(self) -> bool {
        self.can_reconnect() && !matches!(self, Self::InvalidSeq | Self::SessionTimedOut)
    }

    /// A short, human readable description of the code.
    pub const fn description(self) -> &'static str {
        match self {
            Self::UnknownError => "unknown error",
            Self::UnknownOpcode => "unknown opcode",
            Self::DecodeError => "decode error",
            Self::NotAuthenticated => "not authenticated",
            Self::AuthenticationFailed => "authentication failed (invalid token)",
            Self::AlreadyAuthenticated => "already authenticated",
            Self::InvalidSeq => "invalid sequence number",
            Self::RateLimited => "rate limited",
            Self::SessionTimedOut => "session timed out",
            Self::InvalidShard => "invalid shard",
            Self::ShardingRequired => "sharding required",
            Self::InvalidApiVersion => "invalid API version",
            Self::InvalidIntents => "invalid intents",
            Self::DisallowedIntents => "disallowed intents (enable them in the developer portal)",
            Self::Unknown(_) => "unknown close code",
        }
    }
}

/// The payload structure shared by every gateway event.
///
/// See <https://docs.discord.com/developers/events/gateway-events#payload-structure>
#[discord_type]
pub struct GatewayPayload {
    /// Gateway opcode, which indicates the payload type.
    pub op: GatewayOpcode,
    /// Event data.
    #[nullable]
    pub d: Option<serde_json::Value>,
    /// Sequence number of event used for resuming sessions and heartbeating.
    #[nullable]
    pub s: Option<u64>,
    /// Event name.
    #[nullable]
    pub t: Option<String>,
}

/// An event sent by the client to the gateway.
pub trait GatewayCommand: Serialize + Sized {
    /// The opcode this command is sent with.
    const OPCODE: GatewayOpcode;

    /// Serializes the command into a complete gateway payload (`{"op": .., "d": ..}`).
    fn to_payload(&self) -> serde_json::Result<String> {
        #[derive(Serialize)]
        struct Payload<'a, D> {
            op: GatewayOpcode,
            d: &'a D,
        }

        serde_json::to_string(&Payload {
            op: Self::OPCODE,
            d: self,
        })
    }
}

#[cfg(test)]
mod protocol_tests {
    use super::*;

    #[test]
    fn close_code_policy() {
        assert!(!GatewayCloseCode::AuthenticationFailed.can_reconnect());
        assert!(!GatewayCloseCode::DisallowedIntents.can_reconnect());
        assert!(GatewayCloseCode::UnknownError.can_resume());
        assert!(GatewayCloseCode::InvalidSeq.can_reconnect());
        assert!(!GatewayCloseCode::InvalidSeq.can_resume());
        assert!(!GatewayCloseCode::SessionTimedOut.can_resume());
        assert!(GatewayCloseCode::from(4999).can_resume());
    }

    #[test]
    fn opcode_roundtrip() {
        assert_eq!(GatewayOpcode::from(10), GatewayOpcode::Hello);
        assert_eq!(u8::from(GatewayOpcode::HeartbeatAck), 11);
        assert_eq!(GatewayOpcode::from(200), GatewayOpcode::Unknown(200));
    }

    #[test]
    fn payload_parses_with_null_fields() {
        let payload: GatewayPayload =
            serde_json::from_str(r#"{"t":null,"s":null,"op":11,"d":null}"#).unwrap();
        assert_eq!(payload.op, GatewayOpcode::HeartbeatAck);
        assert!(payload.d.is_none() && payload.s.is_none() && payload.t.is_none());
    }
}

discord_bitflags! {
    /// Gateway capabilities.
    ///
    /// See <https://docs.discord.com/developers/events/gateway-events#identify-gateway-capabilities>
    pub struct GatewayCapabilities: u64 {
        /// Opts the client into receiving obfuscated channel metadata over the Gateway for channels it can't view.
        const CHANNEL_OBFUSCATION = 1 << 15;
    }
}

discord_bitflags! {
    /// Gateway intents.
    ///
    /// See <https://docs.discord.com/developers/events/gateway#list-of-intents>
    pub struct GatewayIntents: u64 {
        const GUILDS = 1 << 0;
        /// Privileged.
        const GUILD_MEMBERS = 1 << 1;
        const GUILD_MODERATION = 1 << 2;
        const GUILD_EXPRESSIONS = 1 << 3;
        const GUILD_INTEGRATIONS = 1 << 4;
        const GUILD_WEBHOOKS = 1 << 5;
        const GUILD_INVITES = 1 << 6;
        const GUILD_VOICE_STATES = 1 << 7;
        /// Privileged.
        const GUILD_PRESENCES = 1 << 8;
        const GUILD_MESSAGES = 1 << 9;
        const GUILD_MESSAGE_REACTIONS = 1 << 10;
        const GUILD_MESSAGE_TYPING = 1 << 11;
        const DIRECT_MESSAGES = 1 << 12;
        const DIRECT_MESSAGE_REACTIONS = 1 << 13;
        const DIRECT_MESSAGE_TYPING = 1 << 14;
        /// Privileged.
        const MESSAGE_CONTENT = 1 << 15;
        const GUILD_SCHEDULED_EVENTS = 1 << 16;
        const AUTO_MODERATION_CONFIGURATION = 1 << 20;
        const AUTO_MODERATION_EXECUTION = 1 << 21;
        const GUILD_MESSAGE_POLLS = 1 << 24;
        const DIRECT_MESSAGE_POLLS = 1 << 25;
    }
}

impl GatewayIntents {
    /// Intents that must be enabled in the developer portal before they can be used.
    pub const PRIVILEGED: Self = Self::GUILD_MEMBERS
        .union(Self::GUILD_PRESENCES)
        .union(Self::MESSAGE_CONTENT);

    /// Every intent that is not privileged.
    pub const NON_PRIVILEGED: Self = Self::all().difference(Self::PRIVILEGED);
}

#[cfg(test)]
mod intents_tests {
    use super::*;

    #[test]
    fn privileged_split() {
        assert!(GatewayIntents::PRIVILEGED.contains(GatewayIntents::MESSAGE_CONTENT));
        assert!(!GatewayIntents::NON_PRIVILEGED.contains(GatewayIntents::MESSAGE_CONTENT));
        assert!(GatewayIntents::NON_PRIVILEGED.contains(GatewayIntents::GUILDS));
    }

    #[test]
    fn serializes_as_number() {
        let intents = GatewayIntents::GUILDS | GatewayIntents::GUILD_MODERATION;
        assert_eq!(serde_json::to_string(&intents).unwrap(), "5");
    }
}

/// See <https://docs.discord.com/developers/events/gateway-events#update-presence>
#[discord_type]
pub struct GatewayUpdatePresence {
    /// Unix time (in milliseconds) of when the client went idle, or `None` if the client is not idle.
    #[nullable]
    pub since: Option<u64>,
    /// The user's activities.
    pub activities: Vec<GatewayActivity>,
    /// The user's new status.
    pub status: PresenceStatus,
    /// Whether or not the client is afk.
    pub afk: bool,
}

impl GatewayUpdatePresence {
    pub fn new(status: PresenceStatus) -> Self {
        Self {
            since: None,
            activities: Vec::new(),
            status,
            afk: false,
        }
    }

    pub fn with_activity(mut self, activity: GatewayActivity) -> Self {
        self.activities.push(activity);
        self
    }
}

impl GatewayCommand for GatewayUpdatePresence {
    const OPCODE: GatewayOpcode = GatewayOpcode::PresenceUpdate;
}

/// See <https://docs.discord.com/developers/events/gateway-events#activity-object-activity-types>
#[discord_enum(u8)]
pub enum GatewayActivityType {
    /// Playing `{name}`
    Playing = 0,
    /// Streaming `{details}`
    Streaming = 1,
    /// Listening to `{name}`
    Listening = 2,
    /// Watching `{name}`
    Watching = 3,
    /// `{emoji}` `{state}`
    Custom = 4,
    /// Competing in `{name}`
    Competing = 5,
}

/// See <https://docs.discord.com/developers/events/gateway-events#activity-object-status-display-types>
#[discord_enum(u8)]
pub enum GatewayActivityStatusDisplayType {
    Name = 0,
    State = 1,
    Details = 2,
}

/// See <https://docs.discord.com/developers/events/gateway-events#activity-object>
///
/// Bots can only set `name`, `type`, `state` and `url`.
#[discord_type]
pub struct GatewayActivity {
    /// The activity's name.
    pub name: String,
    #[serde(rename = "type")]
    pub kind: GatewayActivityType,
    /// Stream URL, validated when the type is [`GatewayActivityType::Streaming`].
    pub url: Option<String>,
    /// Unix timestamp (in milliseconds) of when the activity was added to the user's session.
    pub created_at: Option<u64>,
    pub timestamps: Option<GatewayActivityTimestamps>,
    pub application_id: Option<ApplicationId>,
    pub status_display_type: Option<GatewayActivityStatusDisplayType>,
    /// What the player is currently doing.
    pub details: Option<String>,
    pub details_url: Option<String>,
    /// The user's current party status, or the text of a custom status.
    pub state: Option<String>,
    pub state_url: Option<String>,
    pub emoji: Option<GatewayActivityEmoji>,
    pub party: Option<GatewayActivityParty>,
    pub assets: Option<GatewayActivityAssets>,
    pub secrets: Option<GatewayActivitySecrets>,
    /// Whether the activity is an instanced game session.
    pub instance: Option<bool>,
    pub flags: Option<GatewayActivityFlags>,
}

impl GatewayActivity {
    pub fn new(kind: GatewayActivityType, name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kind,
            url: None,
            created_at: None,
            timestamps: None,
            application_id: None,
            status_display_type: None,
            details: None,
            details_url: None,
            state: None,
            state_url: None,
            emoji: None,
            party: None,
            assets: None,
            secrets: None,
            instance: None,
            flags: None,
        }
    }

    pub fn playing(name: impl Into<String>) -> Self {
        Self::new(GatewayActivityType::Playing, name)
    }

    pub fn listening(name: impl Into<String>) -> Self {
        Self::new(GatewayActivityType::Listening, name)
    }

    pub fn watching(name: impl Into<String>) -> Self {
        Self::new(GatewayActivityType::Watching, name)
    }

    pub fn competing(name: impl Into<String>) -> Self {
        Self::new(GatewayActivityType::Competing, name)
    }

    pub fn streaming(name: impl Into<String>, url: impl Into<String>) -> Self {
        let mut activity = Self::new(GatewayActivityType::Streaming, name);
        activity.url = Some(url.into());
        activity
    }

    /// A custom status, displayed as `state`.
    pub fn custom(state: impl Into<String>) -> Self {
        let mut activity = Self::new(GatewayActivityType::Custom, "Custom Status");
        activity.state = Some(state.into());
        activity
    }
}

/// See <https://docs.discord.com/developers/events/gateway-events#activity-object-activity-timestamps>
#[discord_type]
pub struct GatewayActivityTimestamps {
    /// Unix time (in milliseconds) of when the activity started.
    pub start: Option<u64>,
    /// Unix time (in milliseconds) of when the activity ends.
    pub end: Option<u64>,
}

/// See <https://docs.discord.com/developers/events/gateway-events#activity-object-activity-emoji>
#[discord_type]
pub struct GatewayActivityEmoji {
    pub name: String,
    pub id: Option<EmojiId>,
    pub animated: Option<bool>,
}

/// See <https://docs.discord.com/developers/events/gateway-events#activity-object-activity-party>
#[discord_type]
pub struct GatewayActivityParty {
    pub id: Option<String>,
    /// Current and maximum size of the party.
    pub size: Option<(u32, u32)>,
}

/// See <https://docs.discord.com/developers/events/gateway-events#activity-object-activity-assets>
#[discord_type]
pub struct GatewayActivityAssets {
    pub large_image: Option<String>,
    pub large_text: Option<String>,
    pub large_url: Option<String>,
    pub small_image: Option<String>,
    pub small_text: Option<String>,
    pub small_url: Option<String>,
    pub invite_cover_image: Option<String>,
}

/// See <https://docs.discord.com/developers/events/gateway-events#activity-object-activity-secrets>
#[discord_type]
pub struct GatewayActivitySecrets {
    pub join: Option<String>,
    pub spectate: Option<String>,
    #[serde(rename = "match")]
    pub match_secret: Option<String>,
}

discord_bitflags! {
    /// See <https://docs.discord.com/developers/events/gateway-events#activity-object-activity-flags>
    pub struct GatewayActivityFlags: u64 {
        const INSTANCE = 1 << 0;
        const JOIN = 1 << 1;
        const SPECTATE = 1 << 2;
        const JOIN_REQUEST = 1 << 3;
        const SYNC = 1 << 4;
        const PLAY = 1 << 5;
        const PARTY_PRIVACY_FRIENDS = 1 << 6;
        const PARTY_PRIVACY_VOICE_CHANNEL = 1 << 7;
        const EMBEDDED = 1 << 8;
    }
}

#[cfg(test)]
mod presence_tests {
    use super::*;

    #[test]
    fn presence_payload() {
        let presence = GatewayUpdatePresence::new(PresenceStatus::Dnd)
            .with_activity(GatewayActivity::watching("the gateway"));

        assert_eq!(
            presence.to_payload().unwrap(),
            r#"{"op":3,"d":{"since":null,"activities":[{"name":"the gateway","type":3}],"status":"dnd","afk":false}}"#
        );
    }

    #[test]
    fn unknown_status_is_preserved() {
        let status: PresenceStatus = serde_json::from_str(r#""brb""#).unwrap();
        assert_eq!(status, PresenceStatus::Unknown("brb".into()));
    }
}

/// Response of `GET /gateway`.
///
/// See <https://docs.discord.com/developers/events/gateway#get-gateway>
#[discord_type]
pub struct ApiGatewayInfo {
    /// WSS URL that can be used for connecting to the gateway.
    pub url: String,
}

/// Response of `GET /gateway/bot`.
///
/// See <https://docs.discord.com/developers/events/gateway#get-gateway-bot>
#[discord_type]
pub struct ApiGatewayBotInfo {
    /// WSS URL that can be used for connecting to the gateway.
    pub url: String,
    /// Recommended number of shards to use when connecting.
    pub shards: u32,
    /// Information on the current session start limit.
    pub session_start_limit: ApiGatewaySessionStartLimit,
}

/// See <https://docs.discord.com/developers/events/gateway#session-start-limit-object>
#[discord_type]
pub struct ApiGatewaySessionStartLimit {
    /// Total number of session starts the current user is allowed.
    pub total: u32,
    /// Remaining number of session starts the current user is allowed.
    pub remaining: u32,
    /// Number of milliseconds after which the limit resets.
    pub reset_after: u64,
    /// Number of identify requests allowed per 5 seconds.
    pub max_concurrency: u32,
}

#[cfg(test)]
mod bot_tests {
    use super::*;

    #[test]
    fn parses_gateway_bot_response() {
        let info: ApiGatewayBotInfo = serde_json::from_str(
            r#"{"url":"wss://gateway.discord.gg/","shards":9,"session_start_limit":{"total":1000,"remaining":999,"reset_after":14400000,"max_concurrency":1}}"#,
        )
        .unwrap();

        assert_eq!(info.shards, 9);
        assert_eq!(info.session_start_limit.max_concurrency, 1);
    }
}

/// The `d` payload of an `Identify` (opcode 2) gateway event.
///
/// See <https://docs.discord.com/developers/events/gateway-events#identify>
#[discord_type]
pub struct GatewayIdentify {
    /// Authentication token.
    pub token: String,
    /// Connection properties.
    pub properties: GatewayIdentifyConnectionProperties,
    /// Whether this connection supports payload compression.
    pub compress: Option<bool>,
    /// Total number of members where the gateway will stop sending offline members in the guild member list (50-250).
    pub large_threshold: Option<u8>,
    /// Used for guild sharding, as `(shard_id, num_shards)`.
    pub shard: Option<(u32, u32)>,
    /// Presence structure for the initial presence information.
    pub presence: Option<GatewayUpdatePresence>,
    /// Gateway intents you wish to receive.
    pub intents: GatewayIntents,
    /// Capabilities of the gateway client.
    pub capabilities: Option<GatewayCapabilities>,
}

impl GatewayCommand for GatewayIdentify {
    const OPCODE: GatewayOpcode = GatewayOpcode::Identify;
}

/// See <https://docs.discord.com/developers/events/gateway-events#identify-identify-connection-properties>
#[discord_type]
pub struct GatewayIdentifyConnectionProperties {
    /// Your operating system.
    pub os: String,
    /// Your library name.
    pub browser: String,
    /// Your library name.
    pub device: String,
}

/// The `d` payload of a `Resume` (opcode 6) gateway event.
///
/// See <https://docs.discord.com/developers/events/gateway-events#resume>
#[discord_type]
pub struct GatewayResume {
    /// Session token.
    pub token: String,
    /// Session ID.
    pub session_id: String,
    /// Last sequence number received.
    pub seq: u64,
}

impl GatewayCommand for GatewayResume {
    const OPCODE: GatewayOpcode = GatewayOpcode::Resume;
}

/// The `d` payload of a `Heartbeat` (opcode 1) gateway event: the last
/// sequence number received, or `None` if there is none yet.
///
/// See <https://docs.discord.com/developers/events/gateway-events#heartbeat>
#[discord_type]
#[serde(transparent)]
pub struct GatewayHeartbeat(pub Option<u64>);

impl GatewayCommand for GatewayHeartbeat {
    const OPCODE: GatewayOpcode = GatewayOpcode::Heartbeat;
}

/// The `d` payload of a `Request Guild Members` (opcode 8) gateway event.
///
/// Discord answers with `GUILD_MEMBERS_CHUNK` events.
///
/// See <https://docs.discord.com/developers/events/gateway-events#request-guild-members>
#[discord_type]
pub struct GatewayRequestGuildMembers {
    /// The guild to get members for.
    pub guild_id: GuildId,
    /// String that usernames start with, or an empty string to return all members.
    pub query: Option<String>,
    /// Maximum number of members to send matching the `query`, `0` for no limit.
    /// Required when specifying `query`.
    pub limit: Option<u32>,
    /// Whether to include the presences of the matched members.
    pub presences: Option<bool>,
    /// The users to fetch, at most 100.
    pub user_ids: Option<Vec<UserId>>,
    /// Identifies the `GUILD_MEMBERS_CHUNK` responses, up to 32 bytes.
    pub nonce: Option<String>,
}

impl GatewayRequestGuildMembers {
    /// Requests every member of the guild, which needs the `GuildMembers` intent.
    pub fn all(guild_id: GuildId) -> Self {
        Self::query(guild_id, "", 0)
    }

    /// Requests the members whose username starts with `query`.
    pub fn query(guild_id: GuildId, query: impl Into<String>, limit: u32) -> Self {
        Self {
            guild_id,
            query: Some(query.into()),
            limit: Some(limit),
            presences: None,
            user_ids: None,
            nonce: None,
        }
    }

    /// Requests specific members.
    pub fn users(guild_id: GuildId, user_ids: Vec<UserId>) -> Self {
        Self {
            guild_id,
            query: None,
            limit: None,
            presences: None,
            user_ids: Some(user_ids),
            nonce: None,
        }
    }

    pub fn with_nonce(mut self, nonce: impl Into<String>) -> Self {
        self.nonce = Some(nonce.into());
        self
    }

    pub fn with_presences(mut self, presences: bool) -> Self {
        self.presences = Some(presences);
        self
    }
}

impl GatewayCommand for GatewayRequestGuildMembers {
    const OPCODE: GatewayOpcode = GatewayOpcode::RequestGuildMembers;
}

/// The `d` payload of an `Update Voice State` (opcode 4) gateway event.
///
/// See <https://docs.discord.com/developers/events/gateway-events#update-voice-state>
#[discord_type]
pub struct GatewayUpdateVoiceState {
    pub guild_id: GuildId,
    /// The voice channel to join, or `None` to disconnect.
    #[nullable]
    pub channel_id: Option<ChannelId>,
    pub self_mute: bool,
    pub self_deaf: bool,
}

impl GatewayCommand for GatewayUpdateVoiceState {
    const OPCODE: GatewayOpcode = GatewayOpcode::VoiceStateUpdate;
}

/// The `d` payload of a `Request Soundboard Sounds` (opcode 31) gateway event.
///
/// See <https://docs.discord.com/developers/events/gateway-events#request-soundboard-sounds>
#[discord_type]
pub struct GatewayRequestSoundboardSounds {
    pub guild_ids: Vec<GuildId>,
}

impl GatewayCommand for GatewayRequestSoundboardSounds {
    const OPCODE: GatewayOpcode = GatewayOpcode::RequestSoundboardSounds;
}

/// A field that can be asked for in a [`GatewayRequestChannelInfo`].
#[discord_str_enum]
pub enum GatewayChannelInfoField {
    Status,
    VoiceStartTime,
}

/// The `d` payload of a `Request Channel Info` (opcode 43) gateway event.
///
/// See <https://docs.discord.com/developers/events/gateway-events#request-channel-info>
#[discord_type]
pub struct GatewayRequestChannelInfo {
    pub guild_id: GuildId,
    pub fields: Vec<GatewayChannelInfoField>,
}

impl GatewayCommand for GatewayRequestChannelInfo {
    const OPCODE: GatewayOpcode = GatewayOpcode::RequestChannelInfo;
}

#[cfg(test)]
mod commands_tests {
    use rscord_snowflake::GuildId;

    use super::*;

    #[test]
    fn identify_skips_unset_fields() {
        let identify = GatewayIdentify {
            token: "token".into(),
            properties: GatewayIdentifyConnectionProperties {
                os: "linux".into(),
                browser: "rscord".into(),
                device: "rscord".into(),
            },
            compress: None,
            large_threshold: None,
            shard: Some((0, 2)),
            presence: None,
            intents: GatewayIntents::GUILDS,
            capabilities: None,
        };

        assert_eq!(
            identify.to_payload().unwrap(),
            r#"{"op":2,"d":{"token":"token","properties":{"os":"linux","browser":"rscord","device":"rscord"},"shard":[0,2],"intents":1}}"#
        );
    }

    #[test]
    fn heartbeat_payload() {
        assert_eq!(
            GatewayHeartbeat(Some(7)).to_payload().unwrap(),
            r#"{"op":1,"d":7}"#
        );
        assert_eq!(
            GatewayHeartbeat(None).to_payload().unwrap(),
            r#"{"op":1,"d":null}"#
        );
    }

    #[test]
    fn resume_payload() {
        let resume = GatewayResume {
            token: "t".into(),
            session_id: "s".into(),
            seq: 3,
        };
        assert_eq!(
            resume.to_payload().unwrap(),
            r#"{"op":6,"d":{"token":"t","session_id":"s","seq":3}}"#
        );
    }

    #[test]
    fn request_guild_members_serializes_ids_as_strings() {
        let request = GatewayRequestGuildMembers::all(GuildId::new(41771983444115456));
        assert_eq!(
            request.to_payload().unwrap(),
            r#"{"op":8,"d":{"guild_id":"41771983444115456","query":"","limit":0}}"#
        );
    }

    #[test]
    fn voice_state_disconnect_sends_null_channel() {
        let update = GatewayUpdateVoiceState {
            guild_id: GuildId::new(1),
            channel_id: None,
            self_mute: false,
            self_deaf: false,
        };
        assert!(
            update
                .to_payload()
                .unwrap()
                .contains(r#""channel_id":null"#)
        );
    }

    #[test]
    fn channel_info_fields() {
        let request = GatewayRequestChannelInfo {
            guild_id: GuildId::new(1),
            fields: vec![
                GatewayChannelInfoField::Status,
                GatewayChannelInfoField::VoiceStartTime,
            ],
        };
        assert!(
            request
                .to_payload()
                .unwrap()
                .contains(r#""fields":["status","voice_start_time"]"#)
        );
    }
}

macro_rules! dispatch_events {
    ($($variant:ident => $name:literal,)*) => {
        /// The name (`t` field) of a dispatch event.
        ///
        /// Names this version doesn't know about map to [`GatewayDispatchEvent::Unknown`],
        /// the original name is not kept.
        ///
        /// See <https://docs.discord.com/developers/events/gateway-events#receive-events>
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        #[repr(u8)]
        pub enum GatewayDispatchEvent {
            $(
                #[doc = concat!("`", $name, "`")]
                $variant,
            )*
            /// An event unknown to this version of the crate.
            Unknown,
        }

        impl GatewayDispatchEvent {
            /// Every known event, [`GatewayDispatchEvent::Unknown`] excluded.
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];

            /// Maps the `t` field of a dispatch payload to an event.
            pub fn from_name(name: &str) -> Self {
                match name {
                    $($name => Self::$variant,)*
                    _ => Self::Unknown,
                }
            }

            /// The `t` field Discord uses for this event.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)*
                    Self::Unknown => "UNKNOWN",
                }
            }

            /// A unique, dense index of this event, [`GatewayDispatchEvent::Unknown`] being the last one.
            pub const fn index(self) -> usize {
                self as usize
            }
        }
    };
}

dispatch_events! {
    Ready => "READY",
    Resumed => "RESUMED",
    RateLimited => "RATE_LIMITED",
    ApplicationCommandPermissionsUpdate => "APPLICATION_COMMAND_PERMISSIONS_UPDATE",
    AutoModerationRuleCreate => "AUTO_MODERATION_RULE_CREATE",
    AutoModerationRuleUpdate => "AUTO_MODERATION_RULE_UPDATE",
    AutoModerationRuleDelete => "AUTO_MODERATION_RULE_DELETE",
    AutoModerationActionExecution => "AUTO_MODERATION_ACTION_EXECUTION",
    ChannelCreate => "CHANNEL_CREATE",
    ChannelUpdate => "CHANNEL_UPDATE",
    ChannelDelete => "CHANNEL_DELETE",
    ChannelInfo => "CHANNEL_INFO",
    ChannelPinsUpdate => "CHANNEL_PINS_UPDATE",
    ThreadCreate => "THREAD_CREATE",
    ThreadUpdate => "THREAD_UPDATE",
    ThreadDelete => "THREAD_DELETE",
    ThreadListSync => "THREAD_LIST_SYNC",
    ThreadMemberUpdate => "THREAD_MEMBER_UPDATE",
    ThreadMembersUpdate => "THREAD_MEMBERS_UPDATE",
    EntitlementCreate => "ENTITLEMENT_CREATE",
    EntitlementUpdate => "ENTITLEMENT_UPDATE",
    EntitlementDelete => "ENTITLEMENT_DELETE",
    GuildCreate => "GUILD_CREATE",
    GuildUpdate => "GUILD_UPDATE",
    GuildDelete => "GUILD_DELETE",
    GuildAuditLogEntryCreate => "GUILD_AUDIT_LOG_ENTRY_CREATE",
    GuildBanAdd => "GUILD_BAN_ADD",
    GuildBanRemove => "GUILD_BAN_REMOVE",
    GuildEmojisUpdate => "GUILD_EMOJIS_UPDATE",
    GuildStickersUpdate => "GUILD_STICKERS_UPDATE",
    GuildIntegrationsUpdate => "GUILD_INTEGRATIONS_UPDATE",
    GuildMemberAdd => "GUILD_MEMBER_ADD",
    GuildMemberRemove => "GUILD_MEMBER_REMOVE",
    GuildMemberUpdate => "GUILD_MEMBER_UPDATE",
    GuildMembersChunk => "GUILD_MEMBERS_CHUNK",
    GuildRoleCreate => "GUILD_ROLE_CREATE",
    GuildRoleUpdate => "GUILD_ROLE_UPDATE",
    GuildRoleDelete => "GUILD_ROLE_DELETE",
    GuildScheduledEventCreate => "GUILD_SCHEDULED_EVENT_CREATE",
    GuildScheduledEventUpdate => "GUILD_SCHEDULED_EVENT_UPDATE",
    GuildScheduledEventDelete => "GUILD_SCHEDULED_EVENT_DELETE",
    GuildScheduledEventUserAdd => "GUILD_SCHEDULED_EVENT_USER_ADD",
    GuildScheduledEventUserRemove => "GUILD_SCHEDULED_EVENT_USER_REMOVE",
    GuildSoundboardSoundCreate => "GUILD_SOUNDBOARD_SOUND_CREATE",
    GuildSoundboardSoundUpdate => "GUILD_SOUNDBOARD_SOUND_UPDATE",
    GuildSoundboardSoundDelete => "GUILD_SOUNDBOARD_SOUND_DELETE",
    GuildSoundboardSoundsUpdate => "GUILD_SOUNDBOARD_SOUNDS_UPDATE",
    SoundboardSounds => "SOUNDBOARD_SOUNDS",
    IntegrationCreate => "INTEGRATION_CREATE",
    IntegrationUpdate => "INTEGRATION_UPDATE",
    IntegrationDelete => "INTEGRATION_DELETE",
    InteractionCreate => "INTERACTION_CREATE",
    InviteCreate => "INVITE_CREATE",
    InviteDelete => "INVITE_DELETE",
    MessageCreate => "MESSAGE_CREATE",
    MessageUpdate => "MESSAGE_UPDATE",
    MessageDelete => "MESSAGE_DELETE",
    MessageDeleteBulk => "MESSAGE_DELETE_BULK",
    MessageReactionAdd => "MESSAGE_REACTION_ADD",
    MessageReactionRemove => "MESSAGE_REACTION_REMOVE",
    MessageReactionRemoveAll => "MESSAGE_REACTION_REMOVE_ALL",
    MessageReactionRemoveEmoji => "MESSAGE_REACTION_REMOVE_EMOJI",
    MessagePollVoteAdd => "MESSAGE_POLL_VOTE_ADD",
    MessagePollVoteRemove => "MESSAGE_POLL_VOTE_REMOVE",
    PresenceUpdate => "PRESENCE_UPDATE",
    StageInstanceCreate => "STAGE_INSTANCE_CREATE",
    StageInstanceUpdate => "STAGE_INSTANCE_UPDATE",
    StageInstanceDelete => "STAGE_INSTANCE_DELETE",
    SubscriptionCreate => "SUBSCRIPTION_CREATE",
    SubscriptionUpdate => "SUBSCRIPTION_UPDATE",
    SubscriptionDelete => "SUBSCRIPTION_DELETE",
    TypingStart => "TYPING_START",
    UserUpdate => "USER_UPDATE",
    VoiceChannelEffectSend => "VOICE_CHANNEL_EFFECT_SEND",
    VoiceChannelStartTimeUpdate => "VOICE_CHANNEL_START_TIME_UPDATE",
    VoiceChannelStatusUpdate => "VOICE_CHANNEL_STATUS_UPDATE",
    VoiceStateUpdate => "VOICE_STATE_UPDATE",
    VoiceServerUpdate => "VOICE_SERVER_UPDATE",
    WebhooksUpdate => "WEBHOOKS_UPDATE",
}

/// The `d` payload of a `Hello` (opcode 10) gateway event.
///
/// See <https://docs.discord.com/developers/events/gateway-events#hello>
#[discord_type]
pub struct GatewayHello {
    /// Interval (in milliseconds) an app should heartbeat with.
    pub heartbeat_interval: u64,
}

/// The `d` payload of the `READY` dispatch event.
///
/// See <https://docs.discord.com/developers/events/gateway-events#ready>
#[discord_type]
pub struct GatewayReadyDispatchData {
    /// API version.
    pub v: u8,
    /// Information about the user including email.
    pub user: ApiUser,
    /// Guilds the user is in, filtered to the shard when sharding is used.
    pub guilds: Vec<ApiUnavailableGuild>,
    /// Used for resuming connections.
    pub session_id: String,
    /// Gateway URL for resuming connections.
    pub resume_gateway_url: String,
    /// Shard information associated with this session, if sent when identifying.
    pub shard: Option<(u32, u32)>,
    /// Partial application.
    pub application: GatewayReadyApplication,
}

#[discord_type]
pub struct GatewayReadyApplication {
    pub id: ApplicationId,
    #[serde(with = "crate::serde_utils::stringified_option")]
    pub flags_new: Option<ApplicationFlags>,
}

/// The `d` payload of a `GUILD_CREATE` dispatch event.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum GatewayGuildCreate {
    /// A guild becoming available or newly joined.
    Available(Box<GatewayGuildCreateAvailable>),
    /// A guild that is currently unavailable.
    Unavailable(ApiUnavailableGuild),
}

/// An available guild sent in a `GUILD_CREATE` dispatch.
#[discord_type]
pub struct GatewayGuildCreateAvailable {
    /// The guild object.
    #[serde(flatten)]
    pub guild: ApiGuild,
    /// When this guild was joined.
    pub joined_at: Timestamp,
    /// Whether this is considered a large guild.
    pub large: bool,
    /// Whether the guild is unavailable due to an outage.
    pub unavailable: Option<bool>,
    /// Total number of members in this guild.
    pub member_count: u32,
    /// Voice states for members currently in voice channels. These objects omit `guild_id`.
    #[serde(default)]
    pub voice_states: Vec<ApiVoiceState>,
    /// Members included with this guild payload.
    #[serde(default)]
    pub members: Vec<ApiGuildMember>,
    /// Channels included with this guild payload.
    #[serde(default)]
    pub channels: Vec<ApiChannel>,
    /// Active threads included with this guild payload.
    #[serde(default)]
    pub threads: Vec<ApiChannel>,
    /// Presence updates included with this guild payload.
    ///
    /// They are not parsed, as Discord doesn't validate them and an invalid one would discard the whole guild.
    /// Use [`GatewayPresenceUpdate`] to parse them.
    #[serde(default)]
    pub presences: Vec<serde_json::Value>,
    /// Stage instances included with this guild payload.
    #[serde(default)]
    pub stage_instances: Vec<ApiStageInstance>,
    /// Scheduled events included with this guild payload.
    #[serde(default)]
    pub guild_scheduled_events: Vec<ApiGuildScheduledEvent>,
    /// Soundboard sounds included with this guild payload.
    #[serde(default)]
    pub soundboard_sounds: Vec<ApiSoundboardSound>,
}

/// The `d` payload of a `MESSAGE_CREATE` dispatch event.
#[discord_type]
pub struct GatewayMessageCreate {
    /// The message object.
    #[serde(flatten)]
    pub message: ApiMessage,
    /// The guild the message was sent in, when applicable.
    pub guild_id: Option<GuildId>,
    /// Member properties for the message author.
    pub member: Option<ApiPartialGuildMember>,
    /// The channel type, when included.
    pub channel_type: Option<ChannelType>,
}

/// The `d` payload of the `RATE_LIMITED` dispatch event.
///
/// See <https://docs.discord.com/developers/events/gateway-events#rate-limited>
#[discord_type]
pub struct GatewayRateLimitedDispatchData {
    /// Opcode of the event that was rate limited.
    pub opcode: GatewayOpcode,
    /// The number of seconds to wait before submitting another request.
    pub retry_after: f64,
    /// Metadata for the event that was rate limited.
    #[serde(default)]
    pub meta: GatewayRateLimitedMeta,
}

/// Metadata of a rate limited event, currently only sent for `Request Guild Members`.
#[discord_type]
#[derive(Default)]
pub struct GatewayRateLimitedMeta {
    /// ID of the guild to get members for.
    pub guild_id: Option<GuildId>,
    /// nonce to identify the Guild Members Chunk response.
    pub nonce: Option<String>,
}

/// Payload of CHANNEL_INFO.
#[discord_type]
pub struct GatewayChannelInfo {
    /// The guild id.
    pub guild_id: GuildId,
    /// Ephemeral data for channels in the guild.
    pub channels: Vec<GatewayChannelInfoChannel>,
}

#[discord_type]
pub struct GatewayChannelInfoChannel {
    /// The channel id.
    pub id: ChannelId,
    /// The voice channel status.
    pub status: Option<String>,
    /// Unix timestamp (in seconds) of when the voice session started
    pub voice_start_time: Option<u64>,
}

/// Payload of VOICE_CHANNEL_STATUS_UPDATE.
#[discord_type]
pub struct GatewayVoiceChannelStatusUpdate {
    /// The channel id.
    pub id: ChannelId,
    /// The guild id.
    pub guild_id: GuildId,
    /// The new voice channel status.
    #[nullable]
    pub status: Option<String>,
}

/// Payload of VOICE_CHANNEL_START_TIME_UPDATE.
#[discord_type]
pub struct GatewayVoiceChannelStartTimeUpdate {
    /// The channel id.
    pub id: ChannelId,
    /// The guild id.
    pub guild_id: GuildId,
    /// Unix timestamp (in seconds) of when the voice session started
    #[nullable]
    pub voice_start_time: Option<u64>,
}

/// Payload of THREAD_CREATE.
#[discord_type]
pub struct GatewayThreadCreate {
    #[serde(flatten)]
    pub thread: ApiChannel,
    /// Present when the thread was newly created.
    pub newly_created: Option<bool>,
}

/// Payload of THREAD_LIST_SYNC.
#[discord_type]
pub struct GatewayThreadListSync {
    /// ID of the guild.
    pub guild_id: GuildId,
    /// Parent channel IDs whose threads are being synced.
    /// If omitted, then threads were synced for the entire guild.
    /// This array may contain channel_ids that have no active
    /// threads as well, so you know to clear that data.
    pub channel_ids: Option<Vec<ChannelId>>,
    /// All active threads in the given channels that the current user can access.
    pub threads: Vec<ApiChannel>,
    /// All thread member objects from the synced threads for the current user, indicating which threads the current user has been added to.
    pub members: Vec<ApiThreadMember>,
}

/// Payload of THREAD_MEMBER_UPDATE.
#[discord_type]
pub struct GatewayThreadMemberUpdate {
    #[serde(flatten)]
    pub member: ApiThreadMember,
    /// ID of the guild.
    pub guild_id: GuildId,
}

/// A thread member included in THREAD_MEMBERS_UPDATE.
#[discord_type]
pub struct GatewayAddedThreadMember {
    #[serde(flatten)]
    pub member: ApiThreadMember,
    #[nullable]
    pub presence: Option<GatewayPresenceUpdate>,
}

/// Payload of THREAD_MEMBERS_UPDATE.
#[discord_type]
pub struct GatewayThreadMembersUpdate {
    /// ID of the thread.
    pub id: ChannelId,
    /// ID of the guild.
    pub guild_id: GuildId,
    /// Approximate number of members in the thread, capped at 50.
    pub member_count: u32,
    /// Users who were added to the thread.
    pub added_members: Option<Vec<GatewayAddedThreadMember>>,
    /// ID of the users who were removed from the thread.
    pub removed_member_ids: Option<Vec<UserId>>,
}

/// Payload of CHANNEL_PINS_UPDATE.
#[discord_type]
pub struct GatewayChannelPinsUpdate {
    /// ID of the guild.
    pub guild_id: Option<GuildId>,
    /// ID of the channel.
    pub channel_id: ChannelId,
    /// Time at which the most recent pinned message was pinned.
    #[nullable]
    pub last_pin_timestamp: Option<Timestamp>,
}

/// Payload shared by GUILD_BAN_ADD, GUILD_BAN_REMOVE and GUILD_MEMBER_REMOVE.
#[discord_type]
pub struct GatewayGuildUser {
    pub guild_id: GuildId,
    pub user: ApiUser,
}

/// Payload of GUILD_EMOJIS_UPDATE.
#[discord_type]
pub struct GatewayGuildEmojisUpdate {
    pub guild_id: GuildId,
    pub emojis: Vec<ApiEmoji>,
}

/// Payload of GUILD_STICKERS_UPDATE.
#[discord_type]
pub struct GatewayGuildStickersUpdate {
    pub guild_id: GuildId,
    pub stickers: Vec<ApiSticker>,
}

/// Payload of GUILD_INTEGRATIONS_UPDATE.
#[discord_type]
pub struct GatewayGuildIntegrationsUpdate {
    pub guild_id: GuildId,
}

/// Payload of GUILD_MEMBER_ADD.
#[discord_type]
pub struct GatewayGuildMemberAdd {
    #[serde(flatten)]
    pub member: ApiGuildMember,
    pub guild_id: GuildId,
}

/// Payload of GUILD_MEMBER_UPDATE.
#[discord_type]
pub struct GatewayGuildMemberUpdate {
    #[serde(flatten)]
    pub member: ApiPartialGuildMember,
    pub guild_id: GuildId,
    pub user: ApiUser,
}

/// Payload of GUILD_MEMBERS_CHUNK.
#[discord_type]
pub struct GatewayGuildMembersChunk {
    pub guild_id: GuildId,
    pub members: Vec<ApiGuildMember>,
    pub chunk_index: u32,
    pub chunk_count: u32,
    pub not_found: Option<Vec<UserId>>,
    pub presences: Option<Vec<GatewayPresenceUpdate>>,
    pub nonce: Option<String>,
}

/// Payload shared by GUILD_ROLE_CREATE and GUILD_ROLE_UPDATE.
#[discord_type]
pub struct GatewayGuildRole {
    pub guild_id: GuildId,
    pub role: ApiRole,
}

/// Payload of GUILD_ROLE_DELETE.
#[discord_type]
pub struct GatewayGuildRoleDelete {
    pub guild_id: GuildId,
    pub role_id: RoleId,
}

/// Payload of AUTO_MODERATION_ACTION_EXECUTION.
///
/// See <https://docs.discord.com/developers/events/gateway-events#auto-moderation-action-execution>
#[discord_type]
pub struct GatewayAutoModerationActionExecution {
    /// ID of the guild in which action was executed.
    pub guild_id: GuildId,
    /// Action which was executed.
    pub action: ApiAutoModerationAction,
    /// ID of the rule which action belongs to.
    pub rule_id: AutoModerationRuleId,
    /// Trigger type of rule which was triggered.
    pub rule_trigger_type: AutoModerationTriggerType,
    /// ID of the user which generated the content which triggered the rule.
    pub user_id: UserId,
    /// ID of the channel in which user content was posted.
    pub channel_id: Option<ChannelId>,
    /// ID of any user message which content belongs to. Missing if the message was blocked.
    pub message_id: Option<MessageId>,
    /// ID of any system auto moderation messages posted as a result of this action.
    pub alert_system_message_id: Option<MessageId>,
    /// User-generated text content. Requires the `MESSAGE_CONTENT` intent.
    #[serde(default)]
    pub content: String,
    /// Word or phrase configured in the rule that triggered the rule.
    #[nullable]
    pub matched_keyword: Option<String>,
    /// Substring in content that triggered the rule. Requires the `MESSAGE_CONTENT` intent.
    pub matched_content: Option<String>,
}

/// Payload of GUILD_AUDIT_LOG_ENTRY_CREATE.
///
/// See <https://docs.discord.com/developers/events/gateway-events#guild-audit-log-entry-create>
#[discord_type]
pub struct GatewayGuildAuditLogEntryCreate {
    #[serde(flatten)]
    pub entry: ApiAuditLogEntry,
    pub guild_id: GuildId,
}

/// Payload of GUILD_SOUNDBOARD_SOUND_DELETE.
///
/// See <https://docs.discord.com/developers/events/gateway-events#guild-soundboard-sound-delete>
#[discord_type]
pub struct GatewayGuildSoundboardSoundDelete {
    pub sound_id: SoundboardSoundId,
    pub guild_id: GuildId,
}

/// Payload shared by GUILD_SOUNDBOARD_SOUNDS_UPDATE and SOUNDBOARD_SOUNDS.
///
/// See <https://docs.discord.com/developers/events/gateway-events#guild-soundboard-sounds-update>
#[discord_type]
pub struct GatewayGuildSoundboardSounds {
    pub soundboard_sounds: Vec<ApiSoundboardSound>,
    pub guild_id: GuildId,
}

/// Payload of VOICE_CHANNEL_EFFECT_SEND.
///
/// See <https://docs.discord.com/developers/events/gateway-events#voice-channel-effect-send>
#[discord_type]
pub struct GatewayVoiceChannelEffectSend {
    /// ID of the channel the effect was sent in.
    pub channel_id: ChannelId,
    /// ID of the guild the effect was sent in.
    pub guild_id: GuildId,
    /// ID of the user who sent the effect.
    pub user_id: UserId,
    /// The emoji sent, for emoji reaction and soundboard effects.
    pub emoji: Option<ApiPartialEmoji>,
    /// The type of emoji animation, for emoji reaction and soundboard effects.
    pub animation_type: Option<GatewayVoiceChannelEffectAnimationType>,
    /// The ID of the emoji animation, for emoji reaction and soundboard effects.
    pub animation_id: Option<u64>,
    /// The ID of the soundboard sound, for soundboard effects.
    pub sound_id: Option<SoundboardSoundId>,
    /// The volume of the soundboard sound, from 0 to 1, for soundboard effects.
    pub sound_volume: Option<f64>,
}

/// The animation of a [`GatewayVoiceChannelEffectSend`].
///
/// See <https://docs.discord.com/developers/events/gateway-events#voice-channel-effect-send-animation-types>
#[discord_enum(u8)]
pub enum GatewayVoiceChannelEffectAnimationType {
    /// A fun animation, sent by a Nitro subscriber.
    Premium = 0,
    /// The standard animation.
    Basic = 1,
}

/// Payload shared by scheduled event user add and remove.
#[discord_type]
pub struct GatewayScheduledEventUser {
    pub guild_scheduled_event_id: ScheduledEventId,
    /// The occurrence the user responded to, if it isn't for the whole event.
    pub guild_scheduled_event_exception_id: Option<ScheduledEventExceptionId>,
    pub user_id: UserId,
    pub guild_id: GuildId,
}

/// Payload shared by INTEGRATION_CREATE and INTEGRATION_UPDATE.
#[discord_type]
pub struct GatewayIntegration {
    #[serde(flatten)]
    pub integration: ApiGuildIntegration,
    pub guild_id: GuildId,
}

/// Payload of INTEGRATION_DELETE.
#[discord_type]
pub struct GatewayIntegrationDelete {
    pub id: IntegrationId,
    pub guild_id: GuildId,
    pub application_id: Option<ApplicationId>,
}

/// Payload of INVITE_CREATE. Gateway invites contain channel and guild IDs rather than objects.
#[discord_type]
pub struct GatewayInviteCreate {
    /// Channel the invite is for.
    pub channel_id: ChannelId,
    /// Unique invite code.
    pub code: String,
    /// Time at which the invite was created.
    pub created_at: Timestamp,
    /// Guild of the invite.
    pub guild_id: Option<GuildId>,
    /// User that created the invite.
    pub inviter: Option<ApiUser>,
    /// How long the invite is valid for (in seconds).
    pub max_age: u32,
    /// Maximum number of times the invite can be used.
    pub max_uses: u32,
    /// Type of target for this voice channel invite.
    pub target_type: Option<InviteTargetType>,
    /// User whose stream to display for this voice channel stream invite.
    pub target_user: Option<ApiUser>,
    /// Embedded application to open for this voice channel embedded application invite.
    pub target_application: Option<ApiPartialApplication>,
    /// Whether or not the invite is temporary (invited users will be kicked on disconnect unless they’re assigned a role).
    pub temporary: bool,
    /// How many times the invite has been used (always will be 0).
    pub uses: u32,
    /// The expiration date of this invite.
    #[nullable]
    pub expires_at: Option<Timestamp>,
    /// The role ID(s) for roles in the guild given to the users that accept this invite.
    pub role_ids: Option<Vec<RoleId>>,
}

/// Payload of INVITE_DELETE.
#[discord_type]
pub struct GatewayInviteDelete {
    pub channel_id: ChannelId,
    pub guild_id: Option<GuildId>,
    pub code: String,
}

/// Payload of MESSAGE_DELETE.
#[discord_type]
pub struct GatewayMessageDelete {
    pub id: MessageId,
    pub channel_id: ChannelId,
    pub guild_id: Option<GuildId>,
}

/// Payload of MESSAGE_DELETE_BULK.
#[discord_type]
pub struct GatewayMessageDeleteBulk {
    pub ids: Vec<MessageId>,
    pub channel_id: ChannelId,
    pub guild_id: Option<GuildId>,
}

/// Payload of MESSAGE_REACTION_ADD.
#[discord_type]
pub struct GatewayMessageReactionAdd {
    pub user_id: UserId,
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub guild_id: Option<GuildId>,
    /// Member who reacted if this happened in a guild.
    pub member: Option<ApiGuildMember>,
    /// Emoji used to react.
    pub emoji: ApiPartialEmoji,
    /// ID of the user who authored the message which was reacted to.
    pub message_author_id: Option<UserId>,
    /// true if this is a super-reaction.
    pub burst: bool,
    /// Colors used for super-reaction animation in "#rrggbb" format.
    pub burst_colors: Option<Vec<String>>,
    /// The type of reaction.
    #[serde(rename = "type")]
    pub kind: ReactionType,
}

/// Payload of MESSAGE_REACTION_REMOVE.
#[discord_type]
pub struct GatewayMessageReactionRemove {
    pub user_id: UserId,
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub guild_id: Option<GuildId>,
    /// Emoji used to react.
    pub emoji: ApiPartialEmoji,
    /// true if this was a super-reaction.
    pub burst: bool,
    /// The type of reaction.
    #[serde(rename = "type")]
    pub kind: ReactionType,
}

/// Payload of MESSAGE_REACTION_REMOVE_ALL.
#[discord_type]
pub struct GatewayMessageReactionRemoveAll {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub guild_id: Option<GuildId>,
}

/// Payload of MESSAGE_REACTION_REMOVE_EMOJI.
#[discord_type]
pub struct GatewayMessageReactionRemoveEmoji {
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub guild_id: Option<GuildId>,
    pub emoji: ApiPartialEmoji,
}

/// Payload shared by MESSAGE_POLL_VOTE_ADD and MESSAGE_POLL_VOTE_REMOVE.
#[discord_type]
pub struct GatewayMessagePollVote {
    pub user_id: UserId,
    pub channel_id: ChannelId,
    pub message_id: MessageId,
    pub guild_id: Option<GuildId>,
    pub answer_id: u32,
}

/// A user in a presence update may contain only an ID.
#[discord_type]
pub struct GatewayPresenceUser {
    pub id: UserId,
    pub username: Option<String>,
    pub discriminator: Option<String>,
    pub global_name: Option<String>,
    pub avatar: Option<String>,
    pub bot: Option<bool>,
}

/// Platform-specific statuses in a presence update.
#[discord_type]
pub struct GatewayClientStatus {
    pub desktop: Option<PresenceStatus>,
    pub mobile: Option<PresenceStatus>,
    /// User's status set for an active web (browser, bot user) application session.
    pub web: Option<PresenceStatus>,
    pub vr: Option<PresenceStatus>,
}

/// Payload of PRESENCE_UPDATE.
#[discord_type]
pub struct GatewayPresenceUpdate {
    pub user: GatewayPresenceUser,
    /// Missing from the presences of `GUILD_CREATE` and `GUILD_MEMBERS_CHUNK`.
    pub guild_id: Option<GuildId>,
    pub status: PresenceStatus,
    /// User's current activities.
    pub activities: Vec<GatewayActivity>,
    /// User's platform-dependent status.
    pub client_status: GatewayClientStatus,
}

/// Payload of TYPING_START.
#[discord_type]
pub struct GatewayTypingStart {
    pub channel_id: ChannelId,
    pub guild_id: Option<GuildId>,
    pub user_id: UserId,
    /// Unix time in seconds.
    pub timestamp: u64,
    pub member: Option<ApiGuildMember>,
}

/// Payload of VOICE_SERVER_UPDATE.
///
/// Sent when a guild's voice server is updated. This is sent when initially
/// connecting to voice, and when the current voice instance fails over to a new server.
#[discord_type]
pub struct GatewayVoiceServerUpdate {
    /// Voice connection token.
    pub token: String,
    /// Guild this voice server update is for.
    pub guild_id: GuildId,
    /// Voice server host.
    #[nullable]
    pub endpoint: Option<String>,
}

/// Payload of WEBHOOKS_UPDATE.
#[discord_type]
pub struct GatewayWebhooksUpdate {
    pub guild_id: GuildId,
    pub channel_id: ChannelId,
}

#[cfg(test)]
mod events_tests {
    use super::*;

    #[test]
    fn event_names_roundtrip() {
        for &event in GatewayDispatchEvent::ALL {
            assert_eq!(GatewayDispatchEvent::from_name(event.name()), event);
        }
        assert_eq!(
            GatewayDispatchEvent::from_name("SOMETHING_NEW"),
            GatewayDispatchEvent::Unknown
        );
    }

    #[test]
    fn indexes_are_dense() {
        for (i, &event) in GatewayDispatchEvent::ALL.iter().enumerate() {
            assert_eq!(event.index(), i);
        }
        assert_eq!(
            GatewayDispatchEvent::Unknown.index(),
            GatewayDispatchEvent::ALL.len()
        );
    }

    #[test]
    fn parses_ready() {
        let ready: GatewayReadyDispatchData = serde_json::from_str(
            r#"{"v":10,"user":{"id":"1","username":"bot","discriminator":"0","global_name":null,"avatar":null,"bot":true},"guilds":[{"id":"2","unavailable":true}],"session_id":"abc","resume_gateway_url":"wss://resume.discord.gg","application":{"id":"1","flags_new":"4096"}}"#,
        )
        .unwrap();

        assert_eq!(ready.session_id, "abc");
        assert_eq!(ready.guilds.len(), 1);
        assert_eq!(ready.shard, None);
        assert_eq!(
            ready.application.flags_new,
            Some(ApplicationFlags::GATEWAY_PRESENCE)
        );

        let application = serde_json::to_value(ready.application).unwrap();
        assert_eq!(application["flags_new"], "4096");
    }

    #[test]
    fn parses_rate_limited() {
        let data: GatewayRateLimitedDispatchData = serde_json::from_str(
            r#"{"opcode":8,"retry_after":1.5,"meta":{"guild_id":"5","nonce":"n"}}"#,
        )
        .unwrap();

        assert_eq!(data.opcode, GatewayOpcode::RequestGuildMembers);
        assert_eq!(data.meta.nonce.as_deref(), Some("n"));
    }

    #[test]
    fn parses_unavailable_guild_create() {
        let guild: GatewayGuildCreate =
            serde_json::from_str(r#"{"id":"2","unavailable":true}"#).unwrap();

        assert!(matches!(guild, GatewayGuildCreate::Unavailable(_)));
    }

    #[test]
    fn parses_available_guild_create_with_flattened_guild() {
        let guild: GatewayGuildCreate = serde_json::from_str(
            r#"{
                "id":"2",
                "name":"guild",
                "owner_id":"1",
                "afk_timeout":300,
                "verification_level":0,
                "default_message_notifications":0,
                "explicit_content_filter":0,
                "roles":[],
                "emojis":[],
                "features":[],
                "mfa_level":0,
                "system_channel_flags":0,
                "premium_tier":0,
                "preferred_locale":"en-US",
                "nsfw_level":0,
                "premium_progress_bar_enabled":false,
                "joined_at":"2026-01-01T00:00:00Z",
                "large":false,
                "member_count":1,
                "voice_states":[],
                "members":[],
                "channels":[],
                "threads":[],
                "presences":[],
                "stage_instances":[],
                "guild_scheduled_events":[],
                "soundboard_sounds":[]
            }"#,
        )
        .unwrap();

        let GatewayGuildCreate::Available(guild) = guild else {
            panic!("expected an available guild");
        };
        assert_eq!(guild.guild.name, "guild");
        assert_eq!(guild.member_count, 1);
        assert!(guild.unavailable.is_none());
    }

    #[test]
    fn parses_message_create_extras_and_mention_member() {
        let event: GatewayMessageCreate = serde_json::from_str(
            r#"{
                "id":"2",
                "channel_id":"3",
                "author":{"id":"1","username":"bot","discriminator":"0","global_name":null,"avatar":null},
                "content":"hello",
                "timestamp":"2026-01-01T00:00:00Z",
                "edited_timestamp":null,
                "tts":false,
                "mention_everyone":false,
                "mentions":[{"id":"4","username":"user","discriminator":"0","global_name":null,"avatar":null,"member":{"roles":[]}}],
                "mention_roles":[],
                "attachments":[],
                "embeds":[],
                "pinned":false,
                "type":0,
                "guild_id":"5",
                "member":{"roles":[],"nick":"member"},
                "channel_type":0
            }"#,
        )
        .unwrap();

        assert_eq!(event.guild_id, Some(GuildId::new(5)));
        assert_eq!(
            event
                .member
                .as_ref()
                .and_then(|member| member.nick.as_deref()),
            Some("member")
        );
        assert_eq!(
            event.message.mentions[0]
                .member
                .as_ref()
                .map(|member| member.roles.len()),
            Some(0)
        );
        assert!(event.channel_type.is_some());
    }
}
