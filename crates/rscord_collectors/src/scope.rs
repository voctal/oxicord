use rscord_api_types::v10::{
    components::ComponentType,
    interactions::{ApiInteraction, ApiInteractionData},
};
#[cfg(feature = "gateway")]
use rscord_gateway::GatewayDispatchData;
use rscord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::Event;

#[derive(Debug)]
pub(crate) enum CustomId {
    Exact(String),
    Prefix(String),
}

/// What a collector listens to. These checks are cheap and run no user code, so they are
/// done before anything else.
#[derive(Debug, Default)]
pub(crate) struct Scope {
    pub guild: Option<GuildId>,
    pub channel: Option<ChannelId>,
    pub message: Option<MessageId>,
    /// `None` accepts everything, an empty list accepts nothing.
    pub users: Option<Vec<UserId>>,
    pub custom_ids: Option<Vec<CustomId>>,
    pub component_types: Option<Vec<ComponentType>>,
}

impl Scope {
    pub fn matches(&self, target: &Target<'_>) -> bool {
        fn same<T: PartialEq>(expected: &Option<T>, actual: &Option<T>) -> bool {
            expected.is_none() || expected == actual
        }

        fn any<T, U>(
            expected: &Option<Vec<T>>,
            actual: Option<U>,
            f: impl Fn(&T, &U) -> bool,
        ) -> bool {
            expected.as_ref().is_none_or(|expected| {
                actual.is_some_and(|actual| expected.iter().any(|item| f(item, &actual)))
            })
        }

        same(&self.guild, &target.guild)
            && same(&self.channel, &target.channel)
            && same(&self.message, &target.message)
            && any(&self.users, target.user, |a, b| a == b)
            && any(&self.component_types, target.component_type, |a, b| a == b)
            && any(&self.custom_ids, target.custom_id, |a, b| match a {
                CustomId::Exact(id) => id == b,
                CustomId::Prefix(prefix) => b.starts_with(prefix),
            })
    }

    /// Whether what this scope points to no longer exists after this event.
    #[cfg(feature = "gateway")]
    pub fn is_deleted_by(&self, event: Event<'_>) -> bool {
        let Event::Dispatch(data) = event else {
            return false;
        };
        match data {
            GatewayDispatchData::MessageDelete(message) => self.message == Some(message.id),
            GatewayDispatchData::MessageDeleteBulk(messages) => {
                self.message.is_some_and(|id| messages.ids.contains(&id))
            }
            GatewayDispatchData::ChannelDelete(channel)
            | GatewayDispatchData::ThreadDelete(channel) => self.channel == Some(channel.id),
            // An unavailable guild is an outage, it will come back.
            GatewayDispatchData::GuildDelete(guild) => {
                guild.unavailable != Some(true) && self.guild == Some(guild.id)
            }
            _ => false,
        }
    }

    #[cfg(not(feature = "gateway"))]
    pub fn is_deleted_by(&self, _event: Event<'_>) -> bool {
        false
    }
}

/// What an event is about.
#[derive(Debug, Default)]
pub(crate) struct Target<'a> {
    guild: Option<GuildId>,
    channel: Option<ChannelId>,
    message: Option<MessageId>,
    user: Option<UserId>,
    custom_id: Option<&'a str>,
    component_type: Option<ComponentType>,
}

impl<'a> Target<'a> {
    pub fn of(event: Event<'a>) -> Self {
        match event {
            Event::Interaction(interaction) => Self::of_interaction(interaction),
            #[cfg(feature = "gateway")]
            Event::Dispatch(data) => Self::of_dispatch(data),
        }
    }

    fn of_interaction(interaction: &'a ApiInteraction) -> Self {
        let (custom_id, component_type) = match &interaction.data {
            Some(ApiInteractionData::MessageComponent(data)) => {
                (Some(data.custom_id.as_str()), Some(data.component_type))
            }
            Some(ApiInteractionData::ModalSubmit(data)) => (Some(data.custom_id.as_str()), None),
            _ => (None, None),
        };

        Self {
            guild: interaction.guild_id,
            channel: interaction
                .channel_id
                .or_else(|| interaction.channel.as_ref().map(|channel| channel.id)),
            message: interaction.message.as_ref().map(|message| message.id),
            user: interaction
                .member
                .as_ref()
                .and_then(|member| member.user.as_ref())
                .or(interaction.user.as_ref())
                .map(|user| user.id),
            custom_id,
            component_type,
        }
    }

    #[cfg(feature = "gateway")]
    fn of_dispatch(data: &GatewayDispatchData) -> Self {
        use GatewayDispatchData as Data;

        let ids = |guild, channel, message, user| Self {
            guild,
            channel,
            message,
            user,
            ..Self::default()
        };

        match data {
            Data::MessageCreate(e) | Data::MessageUpdate(e) => ids(
                e.guild_id,
                Some(e.message.channel_id),
                Some(e.message.id),
                Some(e.message.author.id),
            ),
            Data::MessageDelete(e) => ids(e.guild_id, Some(e.channel_id), Some(e.id), None),
            Data::MessageDeleteBulk(e) => ids(e.guild_id, Some(e.channel_id), None, None),
            Data::MessageReactionAdd(e) => ids(
                e.guild_id,
                Some(e.channel_id),
                Some(e.message_id),
                Some(e.user_id),
            ),
            Data::MessageReactionRemove(e) => ids(
                e.guild_id,
                Some(e.channel_id),
                Some(e.message_id),
                Some(e.user_id),
            ),
            Data::MessageReactionRemoveAll(e) => {
                ids(e.guild_id, Some(e.channel_id), Some(e.message_id), None)
            }
            Data::MessageReactionRemoveEmoji(e) => {
                ids(e.guild_id, Some(e.channel_id), Some(e.message_id), None)
            }
            Data::MessagePollVoteAdd(e) | Data::MessagePollVoteRemove(e) => ids(
                e.guild_id,
                Some(e.channel_id),
                Some(e.message_id),
                Some(e.user_id),
            ),
            Data::TypingStart(e) => ids(e.guild_id, Some(e.channel_id), None, Some(e.user_id)),
            Data::ChannelCreate(e)
            | Data::ChannelUpdate(e)
            | Data::ChannelDelete(e)
            | Data::ThreadUpdate(e)
            | Data::ThreadDelete(e) => ids(e.guild_id, Some(e.id), None, None),
            Data::ThreadCreate(e) => ids(e.thread.guild_id, Some(e.thread.id), None, None),
            Data::ThreadMembersUpdate(e) => ids(Some(e.guild_id), Some(e.id), None, None),
            Data::ThreadMemberUpdate(e) => ids(Some(e.guild_id), None, None, None),
            Data::ThreadListSync(e) => ids(Some(e.guild_id), None, None, None),
            Data::ChannelPinsUpdate(e) => ids(e.guild_id, Some(e.channel_id), None, None),
            Data::ChannelInfo(e) => ids(Some(e.guild_id), None, None, None),
            Data::WebhooksUpdate(e) => ids(Some(e.guild_id), Some(e.channel_id), None, None),
            Data::InviteCreate(e) => ids(
                e.guild_id,
                Some(e.channel_id),
                None,
                e.inviter.as_ref().map(|user| user.id),
            ),
            Data::InviteDelete(e) => ids(e.guild_id, Some(e.channel_id), None, None),
            Data::VoiceChannelStatusUpdate(e) => ids(Some(e.guild_id), Some(e.id), None, None),
            Data::VoiceChannelStartTimeUpdate(e) => ids(Some(e.guild_id), Some(e.id), None, None),
            Data::VoiceServerUpdate(e) => ids(Some(e.guild_id), None, None, None),
            Data::EntitlementCreate(e)
            | Data::EntitlementUpdate(e)
            | Data::EntitlementDelete(e) => ids(e.guild_id, None, None, e.user_id),
            Data::GuildUpdate(e) => ids(Some(e.id), None, None, None),
            Data::GuildDelete(e) => ids(Some(e.id), None, None, None),
            Data::GuildBanAdd(e) | Data::GuildBanRemove(e) | Data::GuildMemberRemove(e) => {
                ids(Some(e.guild_id), None, None, Some(e.user.id))
            }
            Data::GuildMemberAdd(e) => ids(
                Some(e.guild_id),
                None,
                None,
                e.member.user.as_ref().map(|user| user.id),
            ),
            Data::GuildMemberUpdate(e) => ids(Some(e.guild_id), None, None, Some(e.user.id)),
            Data::GuildMembersChunk(e) => ids(Some(e.guild_id), None, None, None),
            Data::GuildEmojisUpdate(e) => ids(Some(e.guild_id), None, None, None),
            Data::GuildStickersUpdate(e) => ids(Some(e.guild_id), None, None, None),
            Data::GuildIntegrationsUpdate(e) => ids(Some(e.guild_id), None, None, None),
            Data::GuildRoleCreate(e) | Data::GuildRoleUpdate(e) => {
                ids(Some(e.guild_id), None, None, None)
            }
            Data::GuildRoleDelete(e) => ids(Some(e.guild_id), None, None, None),
            Data::GuildScheduledEventUserAdd(e) | Data::GuildScheduledEventUserRemove(e) => {
                ids(Some(e.guild_id), None, None, Some(e.user_id))
            }
            Data::IntegrationCreate(e) | Data::IntegrationUpdate(e) => {
                ids(Some(e.guild_id), None, None, None)
            }
            Data::IntegrationDelete(e) => ids(Some(e.guild_id), None, None, None),
            Data::ApplicationCommandPermissionsUpdate(e) => ids(Some(e.guild_id), None, None, None),
            Data::PresenceUpdate(e) => ids(e.guild_id, None, None, Some(e.user.id)),
            Data::UserUpdate(e) => ids(None, None, None, Some(e.id)),
            Data::VoiceStateUpdate(e) => ids(e.guild_id, e.channel_id, None, Some(e.user_id)),
            Data::VoiceChannelEffectSend(e) => {
                ids(Some(e.guild_id), Some(e.channel_id), None, Some(e.user_id))
            }
            Data::StageInstanceCreate(e)
            | Data::StageInstanceUpdate(e)
            | Data::StageInstanceDelete(e) => ids(Some(e.guild_id), Some(e.channel_id), None, None),
            Data::GuildScheduledEventCreate(e)
            | Data::GuildScheduledEventUpdate(e)
            | Data::GuildScheduledEventDelete(e) => {
                ids(Some(e.guild_id), e.channel_id, None, e.creator_id)
            }
            Data::GuildSoundboardSoundCreate(e) | Data::GuildSoundboardSoundUpdate(e) => {
                ids(e.guild_id, None, None, None)
            }
            Data::GuildSoundboardSoundDelete(e) => ids(Some(e.guild_id), None, None, None),
            Data::GuildSoundboardSoundsUpdate(e) | Data::SoundboardSounds(e) => {
                ids(Some(e.guild_id), None, None, None)
            }
            Data::AutoModerationRuleCreate(e)
            | Data::AutoModerationRuleUpdate(e)
            | Data::AutoModerationRuleDelete(e) => {
                ids(Some(e.guild_id), None, None, Some(e.creator_id))
            }
            Data::AutoModerationActionExecution(e) => ids(
                Some(e.guild_id),
                e.channel_id,
                e.message_id,
                Some(e.user_id),
            ),
            Data::GuildAuditLogEntryCreate(e) => ids(Some(e.guild_id), None, None, e.entry.user_id),
            Data::SubscriptionCreate(e)
            | Data::SubscriptionUpdate(e)
            | Data::SubscriptionDelete(e) => ids(None, None, None, Some(e.user_id)),
            // The others are not about a guild, a channel, a message or a user.
            _ => Self::default(),
        }
    }
}
