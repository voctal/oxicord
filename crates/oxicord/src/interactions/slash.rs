use std::sync::atomic::AtomicBool;

use oxicord_api_types::v10::{
    interactions::{
        ApiApplicationCommandInteractionData, ApiInteraction, ApiInteractionData,
        ApplicationCommandType, InteractionType,
    },
    user::ApiUser,
};
use oxicord_cache::{CacheBackend, CacheModels, DefaultCacheModels, InMemoryBackend};

use super::ContextError;
use crate::api::Api;

/// A context for responding to a slash command.
pub struct SlashContext<'a, B = InMemoryBackend<DefaultCacheModels>, M = DefaultCacheModels>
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

impl<'a, B, M> SlashContext<'a, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Creates a context if the interaction has the valid type.
    pub fn new(interaction: &'a ApiInteraction, api: &'a Api<B, M>) -> Result<Self, ContextError> {
        match (interaction.kind, interaction.data.as_ref()) {
            (
                InteractionType::ApplicationCommand,
                Some(ApiInteractionData::ApplicationCommand(data)),
            ) if data.kind == ApplicationCommandType::ChatInput => Ok(Self {
                interaction,
                initial_response: AtomicBool::new(false),
                api,
                data,
                user: ContextError::user(interaction)?,
            }),
            _ => Err(ContextError::new(
                InteractionType::ApplicationCommand,
                interaction,
            )),
        }
    }
}
