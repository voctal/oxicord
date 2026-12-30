use std::borrow::Cow;

#[cfg(feature = "gateway")]
use rscord_api_types::v10::{
    emoji::ApiPartialEmoji,
    gateway::{GatewayMessageCreate, GatewayMessageReactionAdd, GatewayMessageReactionRemove},
};
use rscord_api_types::v10::{
    gateway::GatewayDispatchEvent,
    interactions::{ApiInteraction, InteractionType},
};
#[cfg(feature = "gateway")]
use rscord_gateway::GatewayDispatchData;
#[cfg(feature = "gateway")]
use rscord_snowflake::{ChannelId, GuildId, MessageId, UserId};

use crate::Event;

/// A kind of thing that can be collected.
///
/// Implement it on a marker type to collect other events, with
/// [`Collectors::event`](crate::Collectors::event):
///
/// ```
/// # #[cfg(feature = "gateway")] {
/// use std::borrow::Cow;
///
/// use rscord_api_types::v10::gateway::{GatewayDispatchEvent, GatewayTypingStart};
/// use rscord_collectors::{Collect, Collectors, Event};
/// use rscord_gateway::GatewayDispatchData;
///
/// struct Typing;
///
/// impl Collect for Typing {
///     type Item = GatewayTypingStart;
///     const EVENTS: &'static [GatewayDispatchEvent] = &[GatewayDispatchEvent::TypingStart];
///
///     fn extract(event: Event<'_>) -> Option<Cow<'_, Self::Item>> {
///         match event {
///             Event::Dispatch(GatewayDispatchData::TypingStart(typing)) => {
///                 Some(Cow::Borrowed(typing))
///             }
///             _ => None,
///         }
///     }
/// }
///
/// let typing = Collectors::new().event::<Typing>().max(3).start();
/// # }
/// ```
pub trait Collect: 'static {
    /// What the collector yields.
    type Item: Clone + Send + 'static;

    /// The events [`extract`](Self::extract) is called with.
    const EVENTS: &'static [GatewayDispatchEvent];

    /// Whether an event is given to a single collector by default, see
    /// [`CollectorBuilder::exclusive`](crate::CollectorBuilder::exclusive).
    const EXCLUSIVE: bool = false;

    /// Returns the item of an event, or `None` to ignore it.
    ///
    /// Return a borrowed item when possible: it is only cloned once every filter accepted it.
    fn extract(event: Event<'_>) -> Option<Cow<'_, Self::Item>>;
}

/// Kinds whose events are about a message, which unlocks the `message` scope.
pub trait HasMessage: Collect {}

/// Interaction kinds with a custom ID, which unlocks the `custom_id` scopes.
pub trait HasCustomId: Collect {}

/// Collects every interaction, except pings. Exclusive by default.
#[derive(Debug)]
pub struct Interactions;

impl Collect for Interactions {
    type Item = ApiInteraction;
    const EVENTS: &'static [GatewayDispatchEvent] = &[GatewayDispatchEvent::InteractionCreate];
    const EXCLUSIVE: bool = true;

    fn extract(event: Event<'_>) -> Option<Cow<'_, Self::Item>> {
        match event {
            Event::Interaction(interaction) if interaction.kind != InteractionType::Ping => {
                Some(Cow::Borrowed(interaction))
            }
            _ => None,
        }
    }
}

/// Collects message component interactions (buttons and selects). Exclusive by default.
#[derive(Debug)]
pub struct Components;

impl Collect for Components {
    type Item = ApiInteraction;
    const EVENTS: &'static [GatewayDispatchEvent] = &[GatewayDispatchEvent::InteractionCreate];
    const EXCLUSIVE: bool = true;

    fn extract(event: Event<'_>) -> Option<Cow<'_, Self::Item>> {
        interaction_of(event, InteractionType::MessageComponent)
    }
}

impl HasMessage for Components {}
impl HasCustomId for Components {}

/// Collects modal submissions. Exclusive by default.
///
/// Only modals opened from a component have a message.
#[derive(Debug)]
pub struct Modals;

impl Collect for Modals {
    type Item = ApiInteraction;
    const EVENTS: &'static [GatewayDispatchEvent] = &[GatewayDispatchEvent::InteractionCreate];
    const EXCLUSIVE: bool = true;

    fn extract(event: Event<'_>) -> Option<Cow<'_, Self::Item>> {
        interaction_of(event, InteractionType::ModalSubmit)
    }
}

impl HasMessage for Modals {}
impl HasCustomId for Modals {}

fn interaction_of(event: Event<'_>, kind: InteractionType) -> Option<Cow<'_, ApiInteraction>> {
    match event {
        Event::Interaction(interaction) if interaction.kind == kind => {
            Some(Cow::Borrowed(interaction))
        }
        _ => None,
    }
}

/// Collects created messages.
#[cfg(feature = "gateway")]
#[derive(Debug)]
pub struct Messages;

#[cfg(feature = "gateway")]
impl Collect for Messages {
    type Item = GatewayMessageCreate;
    const EVENTS: &'static [GatewayDispatchEvent] = &[GatewayDispatchEvent::MessageCreate];

    fn extract(event: Event<'_>) -> Option<Cow<'_, Self::Item>> {
        match event {
            Event::Dispatch(GatewayDispatchData::MessageCreate(message)) => {
                Some(Cow::Borrowed(message))
            }
            _ => None,
        }
    }
}

/// Collects added and removed reactions.
#[cfg(feature = "gateway")]
#[derive(Debug)]
pub struct Reactions;

#[cfg(feature = "gateway")]
impl Collect for Reactions {
    type Item = Reaction;
    const EVENTS: &'static [GatewayDispatchEvent] = &[
        GatewayDispatchEvent::MessageReactionAdd,
        GatewayDispatchEvent::MessageReactionRemove,
    ];

    fn extract(event: Event<'_>) -> Option<Cow<'_, Self::Item>> {
        match event {
            Event::Dispatch(GatewayDispatchData::MessageReactionAdd(reaction)) => {
                Some(Cow::Owned(Reaction::Added(reaction.clone())))
            }
            Event::Dispatch(GatewayDispatchData::MessageReactionRemove(reaction)) => {
                Some(Cow::Owned(Reaction::Removed(reaction.clone())))
            }
            _ => None,
        }
    }
}

#[cfg(feature = "gateway")]
impl HasMessage for Reactions {}

/// A reaction added to, or removed from a message.
#[cfg(feature = "gateway")]
#[derive(Debug, Clone, PartialEq)]
pub enum Reaction {
    /// The reaction was added.
    Added(Box<GatewayMessageReactionAdd>),
    /// The reaction was removed.
    Removed(Box<GatewayMessageReactionRemove>),
}

#[cfg(feature = "gateway")]
macro_rules! reaction_field {
    ($self:ident, $reaction:ident => $value:expr) => {
        match $self {
            Reaction::Added($reaction) => $value,
            Reaction::Removed($reaction) => $value,
        }
    };
}

#[cfg(feature = "gateway")]
impl Reaction {
    /// Whether the reaction was added.
    pub fn is_added(&self) -> bool {
        matches!(self, Self::Added(_))
    }

    /// The user who added or removed their reaction.
    pub fn user_id(&self) -> UserId {
        reaction_field!(self, reaction => reaction.user_id)
    }

    /// The channel of the message.
    pub fn channel_id(&self) -> ChannelId {
        reaction_field!(self, reaction => reaction.channel_id)
    }

    /// The message.
    pub fn message_id(&self) -> MessageId {
        reaction_field!(self, reaction => reaction.message_id)
    }

    /// The guild, if the message is in one.
    pub fn guild_id(&self) -> Option<GuildId> {
        reaction_field!(self, reaction => reaction.guild_id)
    }

    /// The emoji.
    pub fn emoji(&self) -> &ApiPartialEmoji {
        reaction_field!(self, reaction => &reaction.emoji)
    }
}
