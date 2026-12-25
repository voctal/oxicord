use std::sync::atomic::AtomicBool;

use oxicord_api_types::v10::{
    interactions::{
        ApiInteraction, ApiInteractionData, ApiModalSubmitInteractionData, ApiResolvedData,
        InteractionType,
    },
    user::ApiUser,
};
use oxicord_cache::{CacheBackend, CacheModels, DefaultCacheModels, InMemoryBackend};

use super::ContextError;
use crate::{api::Api, interactions::ModalFields};

/// A context for a submitted modal.
pub struct ModalSubmitContext<'a, B = InMemoryBackend<DefaultCacheModels>, M = DefaultCacheModels>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// The interaction.
    pub interaction: &'a ApiInteraction,
    pub api: &'a Api<B, M>,
    pub user: &'a ApiUser,
    pub(super) data: &'a ApiModalSubmitInteractionData,
    pub(super) initial_response: AtomicBool,
}

impl<'a, B, M> ModalSubmitContext<'a, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Creates a context for a modal submission.
    pub fn new(interaction: &'a ApiInteraction, api: &'a Api<B, M>) -> Result<Self, ContextError> {
        match (interaction.kind, interaction.data.as_ref()) {
            (InteractionType::ModalSubmit, Some(ApiInteractionData::ModalSubmit(data))) => {
                Ok(Self {
                    interaction,
                    initial_response: AtomicBool::new(false),
                    api,
                    data,
                    user: ContextError::user(interaction)?,
                })
            }
            _ => Err(ContextError::new(InteractionType::ModalSubmit, interaction)),
        }
    }

    /// Returns the modal data.
    pub fn modal(&self) -> &'a ApiModalSubmitInteractionData {
        self.data
    }

    /// Returns the developer-defined modal ID.
    pub fn custom_id(&self) -> &'a str {
        &self.data.custom_id
    }

    /// Returns a view of the submitted fields.
    pub fn fields(&self) -> ModalFields<'a> {
        ModalFields::new(self.data)
    }

    /// Returns resolved entities included with the submission.
    pub fn resolved(&self) -> Option<&'a ApiResolvedData> {
        self.data.resolved.as_ref()
    }
}
