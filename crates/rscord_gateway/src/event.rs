use std::ops::{BitOr, BitOrAssign};

use rscord_api_types::v10::{
    auto_moderation::ApiAutoModerationRule,
    channel::ApiChannel,
    entitlement::ApiEntitlement,
    gateway::*,
    guild::{ApiGuild, ApiUnavailableGuild},
    interactions::{ApiGuildApplicationCommandPermissions, ApiInteraction},
    scheduled_event::ApiGuildScheduledEvent,
    soundboard::ApiSoundboardSound,
    stage_instance::ApiStageInstance,
    subscription::ApiSubscription,
    user::ApiUser,
    voice::ApiVoiceState,
};
use serde::Deserialize;
use serde_json::value::RawValue;

/// An event yielded by a [`Shard`](crate::Shard), before dispatch payload decoding.
#[derive(Debug)]
#[non_exhaustive]
pub enum RawGatewayEvent {
    /// The websocket is open, the shard is waiting for the `Hello`.
    Connected,
    /// The shard's gateway session became ready after `READY` or `RESUMED`.
    ///
    /// `resumed` is true when the existing session was resumed.
    /// This lifecycle event is emitted regardless of the dispatch event filter.
    Ready { resumed: bool },
    /// The connection was lost, the shard reconnects on the next poll.
    ///
    /// `code` is the close code of the connection when there was one, and
    /// `will_resume` whether the session is kept to be resumed.
    Disconnected {
        code: Option<u16>,
        will_resume: bool,
    },
    /// An event sent by Discord.
    Dispatch(Dispatch),
}

/// A dispatch event sent by Discord.
///
/// The payload is kept as raw JSON, so it is only deserialized, and into the
/// type you want, if you need it.
#[derive(Debug)]
pub struct Dispatch {
    kind: GatewayDispatchEvent,
    /// Name is not kept if kind.name() already has it.
    name: Option<Box<str>>,
    sequence: u64,
    data: Box<RawValue>,
}

impl Dispatch {
    pub(crate) fn new(name: &str, sequence: u64, data: Box<RawValue>) -> Self {
        let kind = GatewayDispatchEvent::from_name(name);
        let name = (kind == GatewayDispatchEvent::Unknown).then(|| name.into());

        Self {
            kind,
            name,
            sequence,
            data,
        }
    }

    pub fn kind(&self) -> GatewayDispatchEvent {
        self.kind
    }

    /// The name of the event, including the ones unknown to this version of the crate.
    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or(self.kind.name())
    }

    /// The sequence number of the event.
    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    /// The raw JSON of the event data.
    pub fn raw(&self) -> &RawValue {
        &self.data
    }

    pub fn into_raw(self) -> Box<RawValue> {
        self.data
    }

    /// Deserializes the event data. Borrowing types (`&str`, `Cow<str>`) work too.
    pub fn decode<'a, T: Deserialize<'a>>(&'a self) -> serde_json::Result<T> {
        serde_json::from_str(self.data.get())
    }
}

/// An event yielded by a [`Gateway`](crate::Gateway), with known dispatch payloads decoded.
#[derive(Debug)]
#[non_exhaustive]
pub enum GatewayEvent {
    /// The websocket is open, the shard is waiting for the `Hello`.
    Connected,
    /// The shard's gateway session became ready after `READY` or `RESUMED`.
    ///
    /// `resumed` is true when the existing session was resumed.
    Ready { resumed: bool },
    /// The connection was lost, the shard reconnects on the next poll.
    Disconnected {
        code: Option<u16>,
        will_resume: bool,
    },
    /// A Discord dispatch event.
    Dispatch(GatewayDispatch),
}

/// A dispatch event, with its event name and sequence number.
#[derive(Debug)]
pub struct GatewayDispatch {
    kind: GatewayDispatchEvent,
    sequence: u64,
    data: GatewayDispatchData,
}

impl GatewayDispatch {
    pub fn kind(&self) -> GatewayDispatchEvent {
        self.kind
    }

    /// The event name, including names unknown to this version of the crate.
    pub fn name(&self) -> &str {
        match &self.data {
            GatewayDispatchData::Raw(dispatch) => dispatch.name(),
            _ => self.kind.name(),
        }
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    pub fn data(&self) -> &GatewayDispatchData {
        &self.data
    }
}

/// A typed dispatch payload, or the original raw dispatch when no type is available.
#[derive(Debug)]
#[non_exhaustive]
pub enum GatewayDispatchData {
    Ready(Box<GatewayReadyDispatchData>),
    RateLimited(GatewayRateLimitedDispatchData),
    GuildCreate(Box<GatewayGuildCreate>),
    MessageCreate(Box<GatewayMessageCreate>),
    ApplicationCommandPermissionsUpdate(Box<ApiGuildApplicationCommandPermissions>),
    ChannelCreate(Box<ApiChannel>),
    ChannelUpdate(Box<ApiChannel>),
    ChannelDelete(Box<ApiChannel>),
    ChannelInfo(Box<GatewayChannelInfo>),
    ChannelPinsUpdate(Box<GatewayChannelPinsUpdate>),
    ThreadCreate(Box<GatewayThreadCreate>),
    ThreadUpdate(Box<ApiChannel>),
    ThreadDelete(Box<ApiChannel>),
    ThreadListSync(Box<GatewayThreadListSync>),
    ThreadMemberUpdate(Box<GatewayThreadMemberUpdate>),
    ThreadMembersUpdate(Box<GatewayThreadMembersUpdate>),
    EntitlementCreate(Box<ApiEntitlement>),
    EntitlementUpdate(Box<ApiEntitlement>),
    EntitlementDelete(Box<ApiEntitlement>),
    GuildUpdate(Box<ApiGuild>),
    GuildDelete(Box<ApiUnavailableGuild>),
    GuildBanAdd(Box<GatewayGuildUser>),
    GuildBanRemove(Box<GatewayGuildUser>),
    GuildEmojisUpdate(Box<GatewayGuildEmojisUpdate>),
    GuildStickersUpdate(Box<GatewayGuildStickersUpdate>),
    GuildIntegrationsUpdate(Box<GatewayGuildIntegrationsUpdate>),
    GuildMemberAdd(Box<GatewayGuildMemberAdd>),
    GuildMemberRemove(Box<GatewayGuildUser>),
    GuildMemberUpdate(Box<GatewayGuildMemberUpdate>),
    GuildMembersChunk(Box<GatewayGuildMembersChunk>),
    GuildRoleCreate(Box<GatewayGuildRole>),
    GuildRoleUpdate(Box<GatewayGuildRole>),
    GuildRoleDelete(Box<GatewayGuildRoleDelete>),
    GuildScheduledEventUserAdd(Box<GatewayScheduledEventUser>),
    GuildScheduledEventUserRemove(Box<GatewayScheduledEventUser>),
    IntegrationCreate(Box<GatewayIntegration>),
    IntegrationUpdate(Box<GatewayIntegration>),
    IntegrationDelete(Box<GatewayIntegrationDelete>),
    InteractionCreate(Box<ApiInteraction>),
    InviteCreate(Box<GatewayInviteCreate>),
    InviteDelete(Box<GatewayInviteDelete>),
    MessageUpdate(Box<GatewayMessageCreate>),
    MessageDelete(Box<GatewayMessageDelete>),
    MessageDeleteBulk(Box<GatewayMessageDeleteBulk>),
    MessageReactionAdd(Box<GatewayMessageReactionAdd>),
    MessageReactionRemove(Box<GatewayMessageReactionRemove>),
    MessageReactionRemoveAll(Box<GatewayMessageReactionRemoveAll>),
    MessageReactionRemoveEmoji(Box<GatewayMessageReactionRemoveEmoji>),
    MessagePollVoteAdd(Box<GatewayMessagePollVote>),
    MessagePollVoteRemove(Box<GatewayMessagePollVote>),
    PresenceUpdate(Box<GatewayPresenceUpdate>),
    TypingStart(Box<GatewayTypingStart>),
    UserUpdate(Box<ApiUser>),
    VoiceChannelStartTimeUpdate(Box<GatewayVoiceChannelStartTimeUpdate>),
    VoiceChannelStatusUpdate(Box<GatewayVoiceChannelStatusUpdate>),
    VoiceServerUpdate(Box<GatewayVoiceServerUpdate>),
    WebhooksUpdate(Box<GatewayWebhooksUpdate>),
    AutoModerationRuleCreate(Box<ApiAutoModerationRule>),
    AutoModerationRuleUpdate(Box<ApiAutoModerationRule>),
    AutoModerationRuleDelete(Box<ApiAutoModerationRule>),
    AutoModerationActionExecution(Box<GatewayAutoModerationActionExecution>),
    GuildAuditLogEntryCreate(Box<GatewayGuildAuditLogEntryCreate>),
    GuildScheduledEventCreate(Box<ApiGuildScheduledEvent>),
    GuildScheduledEventUpdate(Box<ApiGuildScheduledEvent>),
    GuildScheduledEventDelete(Box<ApiGuildScheduledEvent>),
    GuildSoundboardSoundCreate(Box<ApiSoundboardSound>),
    GuildSoundboardSoundUpdate(Box<ApiSoundboardSound>),
    GuildSoundboardSoundDelete(Box<GatewayGuildSoundboardSoundDelete>),
    GuildSoundboardSoundsUpdate(Box<GatewayGuildSoundboardSounds>),
    SoundboardSounds(Box<GatewayGuildSoundboardSounds>),
    StageInstanceCreate(Box<ApiStageInstance>),
    StageInstanceUpdate(Box<ApiStageInstance>),
    StageInstanceDelete(Box<ApiStageInstance>),
    SubscriptionCreate(Box<ApiSubscription>),
    SubscriptionUpdate(Box<ApiSubscription>),
    SubscriptionDelete(Box<ApiSubscription>),
    VoiceChannelEffectSend(Box<GatewayVoiceChannelEffectSend>),
    VoiceStateUpdate(Box<ApiVoiceState>),
    /// An event without a type, or unknown to this version of the crate.
    Raw(Dispatch),
}

impl RawGatewayEvent {
    pub(crate) fn into_typed(self) -> serde_json::Result<GatewayEvent> {
        match self {
            Self::Connected => Ok(GatewayEvent::Connected),
            Self::Ready { resumed } => Ok(GatewayEvent::Ready { resumed }),
            Self::Disconnected { code, will_resume } => {
                Ok(GatewayEvent::Disconnected { code, will_resume })
            }
            Self::Dispatch(dispatch) => {
                let kind = dispatch.kind();
                let sequence = dispatch.sequence();
                let data = match kind {
                    GatewayDispatchEvent::Ready => GatewayDispatchData::Ready(dispatch.decode()?),
                    GatewayDispatchEvent::RateLimited => {
                        GatewayDispatchData::RateLimited(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildCreate => {
                        GatewayDispatchData::GuildCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessageCreate => {
                        GatewayDispatchData::MessageCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ApplicationCommandPermissionsUpdate => {
                        GatewayDispatchData::ApplicationCommandPermissionsUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ChannelCreate => {
                        GatewayDispatchData::ChannelCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ChannelUpdate => {
                        GatewayDispatchData::ChannelUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ChannelDelete => {
                        GatewayDispatchData::ChannelDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ChannelInfo => {
                        GatewayDispatchData::ChannelInfo(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ChannelPinsUpdate => {
                        GatewayDispatchData::ChannelPinsUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ThreadCreate => {
                        GatewayDispatchData::ThreadCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ThreadUpdate => {
                        GatewayDispatchData::ThreadUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ThreadDelete => {
                        GatewayDispatchData::ThreadDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ThreadListSync => {
                        GatewayDispatchData::ThreadListSync(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ThreadMemberUpdate => {
                        GatewayDispatchData::ThreadMemberUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::ThreadMembersUpdate => {
                        GatewayDispatchData::ThreadMembersUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::EntitlementCreate => {
                        GatewayDispatchData::EntitlementCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::EntitlementUpdate => {
                        GatewayDispatchData::EntitlementUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::EntitlementDelete => {
                        GatewayDispatchData::EntitlementDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildUpdate => {
                        GatewayDispatchData::GuildUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildDelete => {
                        GatewayDispatchData::GuildDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildBanAdd => {
                        GatewayDispatchData::GuildBanAdd(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildBanRemove => {
                        GatewayDispatchData::GuildBanRemove(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildEmojisUpdate => {
                        GatewayDispatchData::GuildEmojisUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildStickersUpdate => {
                        GatewayDispatchData::GuildStickersUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildIntegrationsUpdate => {
                        GatewayDispatchData::GuildIntegrationsUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildMemberAdd => {
                        GatewayDispatchData::GuildMemberAdd(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildMemberRemove => {
                        GatewayDispatchData::GuildMemberRemove(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildMemberUpdate => {
                        GatewayDispatchData::GuildMemberUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildMembersChunk => {
                        GatewayDispatchData::GuildMembersChunk(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildRoleCreate => {
                        GatewayDispatchData::GuildRoleCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildRoleUpdate => {
                        GatewayDispatchData::GuildRoleUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildRoleDelete => {
                        GatewayDispatchData::GuildRoleDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildScheduledEventUserAdd => {
                        GatewayDispatchData::GuildScheduledEventUserAdd(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildScheduledEventUserRemove => {
                        GatewayDispatchData::GuildScheduledEventUserRemove(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::IntegrationCreate => {
                        GatewayDispatchData::IntegrationCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::IntegrationUpdate => {
                        GatewayDispatchData::IntegrationUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::IntegrationDelete => {
                        GatewayDispatchData::IntegrationDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::InteractionCreate => {
                        GatewayDispatchData::InteractionCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::InviteCreate => {
                        GatewayDispatchData::InviteCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::InviteDelete => {
                        GatewayDispatchData::InviteDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessageUpdate => {
                        GatewayDispatchData::MessageUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessageDelete => {
                        GatewayDispatchData::MessageDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessageDeleteBulk => {
                        GatewayDispatchData::MessageDeleteBulk(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessageReactionAdd => {
                        GatewayDispatchData::MessageReactionAdd(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessageReactionRemove => {
                        GatewayDispatchData::MessageReactionRemove(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessageReactionRemoveAll => {
                        GatewayDispatchData::MessageReactionRemoveAll(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessageReactionRemoveEmoji => {
                        GatewayDispatchData::MessageReactionRemoveEmoji(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessagePollVoteAdd => {
                        GatewayDispatchData::MessagePollVoteAdd(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::MessagePollVoteRemove => {
                        GatewayDispatchData::MessagePollVoteRemove(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::PresenceUpdate => {
                        GatewayDispatchData::PresenceUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::TypingStart => {
                        GatewayDispatchData::TypingStart(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::UserUpdate => {
                        GatewayDispatchData::UserUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::VoiceChannelStartTimeUpdate => {
                        GatewayDispatchData::VoiceChannelStartTimeUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::VoiceChannelStatusUpdate => {
                        GatewayDispatchData::VoiceChannelStatusUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::VoiceServerUpdate => {
                        GatewayDispatchData::VoiceServerUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::WebhooksUpdate => {
                        GatewayDispatchData::WebhooksUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::AutoModerationRuleCreate => {
                        GatewayDispatchData::AutoModerationRuleCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::AutoModerationRuleUpdate => {
                        GatewayDispatchData::AutoModerationRuleUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::AutoModerationRuleDelete => {
                        GatewayDispatchData::AutoModerationRuleDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::AutoModerationActionExecution => {
                        GatewayDispatchData::AutoModerationActionExecution(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildAuditLogEntryCreate => {
                        GatewayDispatchData::GuildAuditLogEntryCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildScheduledEventCreate => {
                        GatewayDispatchData::GuildScheduledEventCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildScheduledEventUpdate => {
                        GatewayDispatchData::GuildScheduledEventUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildScheduledEventDelete => {
                        GatewayDispatchData::GuildScheduledEventDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildSoundboardSoundCreate => {
                        GatewayDispatchData::GuildSoundboardSoundCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildSoundboardSoundUpdate => {
                        GatewayDispatchData::GuildSoundboardSoundUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildSoundboardSoundDelete => {
                        GatewayDispatchData::GuildSoundboardSoundDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::GuildSoundboardSoundsUpdate => {
                        GatewayDispatchData::GuildSoundboardSoundsUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::SoundboardSounds => {
                        GatewayDispatchData::SoundboardSounds(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::StageInstanceCreate => {
                        GatewayDispatchData::StageInstanceCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::StageInstanceUpdate => {
                        GatewayDispatchData::StageInstanceUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::StageInstanceDelete => {
                        GatewayDispatchData::StageInstanceDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::SubscriptionCreate => {
                        GatewayDispatchData::SubscriptionCreate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::SubscriptionUpdate => {
                        GatewayDispatchData::SubscriptionUpdate(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::SubscriptionDelete => {
                        GatewayDispatchData::SubscriptionDelete(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::VoiceChannelEffectSend => {
                        GatewayDispatchData::VoiceChannelEffectSend(dispatch.decode()?)
                    }
                    GatewayDispatchEvent::VoiceStateUpdate => {
                        GatewayDispatchData::VoiceStateUpdate(dispatch.decode()?)
                    }
                    _ => GatewayDispatchData::Raw(dispatch),
                };
                Ok(GatewayEvent::Dispatch(GatewayDispatch {
                    kind,
                    sequence,
                    data,
                }))
            }
        }
    }
}

// One bit per event, `Unknown` included.
const _: () = assert!(GatewayDispatchEvent::Unknown.index() < 128);

/// The set of dispatch events a shard yields.
///
/// The other events are dropped before their data is copied, which is a
/// cheap way to ignore the unused ones.
///
/// `READY` and `RESUMED` are always handled by the shard, whether they are
/// part of the set or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventFilter(u128);

impl EventFilter {
    /// Every event, including the unknown ones.
    pub const ALL: Self = Self(u128::MAX);

    pub const NONE: Self = Self(0);

    /// Exactly these events.
    pub const fn of(events: &[GatewayDispatchEvent]) -> Self {
        let mut bits = 0;
        let mut i = 0;
        while i < events.len() {
            bits |= 1 << events[i].index();
            i += 1;
        }
        Self(bits)
    }

    pub const fn contains(self, event: GatewayDispatchEvent) -> bool {
        self.0 & (1 << event.index()) != 0
    }

    pub const fn with(self, event: GatewayDispatchEvent) -> Self {
        Self(self.0 | (1 << event.index()))
    }

    pub const fn without(self, event: GatewayDispatchEvent) -> Self {
        Self(self.0 & !(1 << event.index()))
    }

    /// The events of either filter, also available as `a | b`.
    ///
    /// Useful to combine the events you handle with the ones something else needs, like a cache.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Whether every event of `other` is part of this filter.
    pub const fn contains_all(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl BitOr for EventFilter {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        self.union(other)
    }
}

impl BitOrAssign for EventFilter {
    fn bitor_assign(&mut self, other: Self) {
        *self = self.union(other);
    }
}

impl Default for EventFilter {
    fn default() -> Self {
        Self::ALL
    }
}

impl FromIterator<GatewayDispatchEvent> for EventFilter {
    fn from_iter<I: IntoIterator<Item = GatewayDispatchEvent>>(events: I) -> Self {
        events
            .into_iter()
            .fold(Self::NONE, |filter, event| filter.with(event))
    }
}

#[cfg(test)]
mod tests {
    use GatewayDispatchEvent::*;

    use super::*;

    #[test]
    fn filter_membership() {
        let filter = EventFilter::of(&[MessageCreate, Ready]);

        assert!(filter.contains(MessageCreate));
        assert!(!filter.contains(TypingStart));
        assert!(!filter.contains(Unknown));
        assert!(filter.with(TypingStart).contains(TypingStart));
        assert!(!filter.without(Ready).contains(Ready));
        assert!(EventFilter::ALL.contains(Unknown));
        assert!(!EventFilter::NONE.contains(Ready));
    }

    #[test]
    fn filter_union() {
        let mut filter = EventFilter::of(&[GuildCreate]) | EventFilter::of(&[MessageCreate]);
        assert_eq!(filter, EventFilter::of(&[MessageCreate, GuildCreate]));
        assert!(filter.contains_all(EventFilter::of(&[GuildCreate])));
        assert!(!filter.contains_all(EventFilter::of(&[GuildCreate, Ready])));

        filter |= EventFilter::of(&[Ready]);
        assert!(filter.contains(Ready));
        assert_eq!(filter | EventFilter::NONE, filter);
        assert_eq!(filter | EventFilter::ALL, EventFilter::ALL);
    }

    fn typed(name: &str, data: &str) -> GatewayDispatchData {
        let data = RawValue::from_string(data.into()).unwrap();
        match RawGatewayEvent::Dispatch(Dispatch::new(name, 1, data))
            .into_typed()
            .unwrap()
        {
            GatewayEvent::Dispatch(dispatch) => dispatch.data,
            event => panic!("expected a dispatch, got {event:?}"),
        }
    }

    #[test]
    fn typed_dispatch_decodes_voice_states() {
        let GatewayDispatchData::VoiceStateUpdate(state) = typed(
            "VOICE_STATE_UPDATE",
            r#"{"guild_id":"1","channel_id":null,"user_id":"2","session_id":"a","deaf":false,
                "mute":false,"self_deaf":false,"self_mute":true,"self_video":false,
                "suppress":false,"request_to_speak_timestamp":null}"#,
        ) else {
            panic!("expected a voice state");
        };
        assert_eq!(state.channel_id, None);
        assert!(state.self_mute);
    }

    #[test]
    fn typed_dispatch_decodes_audit_log_entries() {
        let GatewayDispatchData::GuildAuditLogEntryCreate(event) = typed(
            "GUILD_AUDIT_LOG_ENTRY_CREATE",
            r#"{"guild_id":"1","id":"3","user_id":"2","target_id":"4","action_type":14,
                "changes":[{"key":"deny","old_value":"0","new_value":"1024"}],
                "options":{"id":"5","type":"0","role_name":"@everyone"}}"#,
        ) else {
            panic!("expected an audit log entry");
        };
        assert_eq!(event.guild_id.get(), 1);
        assert_eq!(event.entry.options.unwrap().kind.as_deref(), Some("0"));
        assert_eq!(event.entry.changes.unwrap()[0].key, "deny");
    }

    #[test]
    fn filter_from_iterator() {
        let filter: EventFilter = [GuildCreate, GuildDelete].into_iter().collect();
        assert_eq!(filter, EventFilter::of(&[GuildCreate, GuildDelete]));
    }

    #[test]
    fn dispatch_keeps_the_name_of_unknown_events() {
        let data = RawValue::from_string("{}".into()).unwrap();

        let known = Dispatch::new("MESSAGE_CREATE", 3, data.clone());
        assert_eq!(known.kind(), MessageCreate);
        assert_eq!(known.name(), "MESSAGE_CREATE");

        let unknown = Dispatch::new("BRAND_NEW_EVENT", 4, data);
        assert_eq!(unknown.kind(), Unknown);
        assert_eq!(unknown.name(), "BRAND_NEW_EVENT");
        assert_eq!(unknown.sequence(), 4);
    }

    #[test]
    fn dispatch_decodes_borrowed_data() {
        #[derive(Deserialize)]
        struct Content<'a> {
            content: &'a str,
        }

        let data = RawValue::from_string(r#"{"content":"hi"}"#.into()).unwrap();
        let dispatch = Dispatch::new("MESSAGE_CREATE", 1, data);

        assert_eq!(dispatch.decode::<Content<'_>>().unwrap().content, "hi");
    }

    #[test]
    fn typed_dispatch_decodes_message_create_without_a_type_parameter() {
        let data = RawValue::from_string(
            r#"{
                "id":"2",
                "channel_id":"3",
                "author":{"id":"1","username":"bot","discriminator":"0","global_name":null,"avatar":null},
                "content":"hello",
                "timestamp":"2026-01-01T00:00:00Z",
                "edited_timestamp":null,
                "tts":false,
                "mention_everyone":false,
                "mentions":[],
                "mention_roles":[],
                "attachments":[],
                "embeds":[],
                "pinned":false,
                "type":0,
                "guild_id":"5",
                "channel_type":0
            }"#
            .into(),
        )
        .unwrap();
        let raw = RawGatewayEvent::Dispatch(Dispatch::new("MESSAGE_CREATE", 7, data));

        let GatewayEvent::Dispatch(dispatch) = raw.into_typed().unwrap() else {
            panic!("expected a dispatch");
        };
        assert_eq!(dispatch.kind(), GatewayDispatchEvent::MessageCreate);
        assert_eq!(dispatch.name(), "MESSAGE_CREATE");
        assert_eq!(dispatch.sequence(), 7);
        assert!(matches!(
            dispatch.data(),
            GatewayDispatchData::MessageCreate(message) if message.message.content == "hello"
        ));
    }

    #[test]
    fn typed_dispatch_preserves_unmodeled_payloads() {
        let data = RawValue::from_string(r#"{"value":1}"#.into()).unwrap();
        let raw = RawGatewayEvent::Dispatch(Dispatch::new("SOMETHING_NEW", 8, data));

        let GatewayEvent::Dispatch(dispatch) = raw.into_typed().unwrap() else {
            panic!("expected a dispatch");
        };
        assert_eq!(dispatch.kind(), GatewayDispatchEvent::Unknown);
        assert_eq!(dispatch.name(), "SOMETHING_NEW");
        assert_eq!(dispatch.sequence(), 8);
        assert!(matches!(
            dispatch.data(),
            GatewayDispatchData::Raw(raw) if raw.raw().get() == r#"{"value":1}"#
        ));
    }

    #[test]
    fn typed_dispatch_decodes_new_payloads() {
        fn decode(name: &str, json: &str) -> GatewayDispatchData {
            let raw = RawGatewayEvent::Dispatch(Dispatch::new(
                name,
                42,
                RawValue::from_string(json.into()).unwrap(),
            ));
            let GatewayEvent::Dispatch(dispatch) = raw.into_typed().unwrap() else {
                panic!("expected a dispatch");
            };
            assert_eq!(dispatch.name(), name);
            assert_eq!(dispatch.sequence(), 42);
            dispatch.data
        }

        assert!(matches!(
            decode("THREAD_DELETE", r#"{"id":"2","type":11,"guild_id":"3","parent_id":"4"}"#),
            GatewayDispatchData::ThreadDelete(thread) if thread.parent_id.is_some()
        ));
        assert!(matches!(
            decode("MESSAGE_DELETE_BULK", r#"{"ids":["1","2"],"channel_id":"3"}"#),
            GatewayDispatchData::MessageDeleteBulk(event) if event.ids.len() == 2 && event.guild_id.is_none()
        ));
        assert!(matches!(
            decode("PRESENCE_UPDATE", r#"{"user":{"id":"1"},"guild_id":"2","status":"online","activities":[],"client_status":{"web":"online"}}"#),
            GatewayDispatchData::PresenceUpdate(event) if event.user.username.is_none() && event.client_status.web.is_some()
        ));
        assert!(matches!(
            decode("GUILD_MEMBER_UPDATE", r#"{"guild_id":"2","user":{"id":"1","username":"u","discriminator":"0","global_name":null,"avatar":null},"roles":["3"],"nick":"n"}"#),
            GatewayDispatchData::GuildMemberUpdate(event) if event.member.nick.as_deref() == Some("n") && event.member.roles.len() == 1
        ));
        assert!(matches!(
            decode("AUTO_MODERATION_RULE_CREATE", r#"{"id":"1","guild_id":"2","name":"n","creator_id":"3","event_type":1,"trigger_type":3,"trigger_metadata":{},"actions":[{"type":1}],"enabled":true,"exempt_roles":[],"exempt_channels":[]}"#),
            GatewayDispatchData::AutoModerationRuleCreate(rule) if rule.actions.len() == 1
        ));
        assert!(matches!(
            decode("VOICE_STATE_UPDATE", r#"{"guild_id":"2","channel_id":null,"user_id":"1","session_id":"s","deaf":false,"mute":false,"self_deaf":false,"self_mute":false,"self_video":false,"suppress":false,"request_to_speak_timestamp":null}"#),
            GatewayDispatchData::VoiceStateUpdate(state) if state.channel_id.is_none()
        ));
        assert!(matches!(
            decode("RESUMED", r#"{"_trace":[]}"#),
            GatewayDispatchData::Raw(_)
        ));
    }
}
