use std::sync::atomic::AtomicBool;

use oxicord_api_types::v10::{
    channel::ApiMessage,
    guild::ApiPartialGuildMember,
    interactions::{
        ApiApplicationCommandInteractionData, ApiInteraction, ApiInteractionData,
        ApplicationCommandType, InteractionType,
    },
    user::ApiUser,
};
use oxicord_cache::{CacheBackend, CacheModels, DefaultCacheModels, InMemoryBackend};

use super::ContextError;
use crate::api::Api;

/// A user or message context-menu command.
pub struct ContextMenuContext<'a, B = InMemoryBackend<DefaultCacheModels>, M = DefaultCacheModels>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// The interaction.
    pub interaction: &'a ApiInteraction,
    /// The API used by this context.
    pub api: &'a Api<B, M>,
    /// The invoking user.
    pub user: &'a ApiUser,
    pub(super) data: &'a ApiApplicationCommandInteractionData,
    pub(super) initial_response: AtomicBool,
}

impl<'a, B, M> ContextMenuContext<'a, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Creates a context for a user or message command.
    pub fn new(interaction: &'a ApiInteraction, api: &'a Api<B, M>) -> Result<Self, ContextError> {
        match (interaction.kind, interaction.data.as_ref()) {
            (
                InteractionType::ApplicationCommand,
                Some(ApiInteractionData::ApplicationCommand(data)),
            ) if matches!(
                data.kind,
                ApplicationCommandType::User | ApplicationCommandType::Message
            ) =>
            {
                Ok(Self {
                    interaction,
                    api,
                    user: ContextError::user(interaction)?,
                    data,
                    initial_response: AtomicBool::new(false),
                })
            }
            _ => Err(ContextError::new(
                InteractionType::ApplicationCommand,
                interaction,
            )),
        }
    }

    /// Returns whether this is a user command.
    pub fn is_user_command(&self) -> bool {
        self.data.kind == ApplicationCommandType::User
    }

    /// Returns whether this is a message command.
    pub fn is_message_command(&self) -> bool {
        self.data.kind == ApplicationCommandType::Message
    }

    /// Returns the resolved target user, if supplied.
    ///
    /// Only for user context command.
    pub fn target_user(&self) -> Option<&'a ApiUser> {
        if !self.is_user_command() {
            return None;
        }

        let id = self.data.target_id?;
        self.data.resolved.as_ref()?.users.as_ref()?.get(&id.cast())
    }

    /// Returns the target partial guild member, if supplied.
    ///
    /// Only for user context command.
    pub fn target_member(&self) -> Option<&'a ApiPartialGuildMember> {
        if !self.is_user_command() {
            return None;
        }

        let id = self.data.target_id?;
        self.data
            .resolved
            .as_ref()?
            .members
            .as_ref()?
            .get(&id.cast())
    }

    /// Returns the resolved target message, if supplied.
    ///
    /// Only for message context command.
    pub fn target_message(&self) -> Option<&'a ApiMessage> {
        if !self.is_message_command() {
            return None;
        }

        let id = self.data.target_id?;
        self.data
            .resolved
            .as_ref()?
            .messages
            .as_ref()?
            .get(&id.cast())
    }
}
