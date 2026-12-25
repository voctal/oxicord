use std::sync::atomic::AtomicBool;

use oxicord_api_types::v10::{
    interactions::{
        ApiInteraction, ApiInteractionData, ApiMessageComponentInteractionData,
        InteractionResponseType, InteractionType, RestCreateInteractionResponseBody,
        RestInteractionResponseModal,
    },
    user::ApiUser,
};
use oxicord_cache::{CacheBackend, CacheModels, DefaultCacheModels, InMemoryBackend};

use super::{ComponentOptions, ContextError, InteractionResponseError};
use crate::api::Api;

/// A context for message component interactions.
pub struct MessageComponentContext<
    'a,
    B = InMemoryBackend<DefaultCacheModels>,
    M = DefaultCacheModels,
> where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// The interaction.
    pub interaction: &'a ApiInteraction,
    pub api: &'a Api<B, M>,
    pub user: &'a ApiUser,
    pub(super) data: &'a ApiMessageComponentInteractionData,
    pub(super) initial_response: AtomicBool,
}

impl<'a, B, M> MessageComponentContext<'a, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Creates a context for a message component interaction.
    pub fn new(interaction: &'a ApiInteraction, api: &'a Api<B, M>) -> Result<Self, ContextError> {
        match (interaction.kind, interaction.data.as_ref()) {
            (
                InteractionType::MessageComponent,
                Some(ApiInteractionData::MessageComponent(data)),
            ) => Ok(Self {
                interaction,
                api,
                user: ContextError::user(interaction)?,
                data,
                initial_response: AtomicBool::new(false),
            }),
            _ => Err(ContextError::new(
                InteractionType::MessageComponent,
                interaction,
            )),
        }
    }

    /// Returns the component payload.
    pub fn component(&self) -> &'a ApiMessageComponentInteractionData {
        self.data
    }

    /// Returns the developer-defined component ID.
    pub fn custom_id(&self) -> &'a str {
        &self.data.custom_id
    }

    /// Returns the selected values and their resolved objects.
    pub fn options(&self) -> ComponentOptions<'a> {
        ComponentOptions::new(self.data)
    }

    /// Opens a modal as the initial response.
    pub async fn show_modal(
        &self,
        modal: impl Into<RestInteractionResponseModal>,
    ) -> Result<(), InteractionResponseError> {
        self.claim_initial_response()?;

        let body = RestCreateInteractionResponseBody::new(InteractionResponseType::Modal)
            .data(modal.into());
        self.api
            .create_interaction_response(self.interaction.id, &self.interaction.token, body)
            .await?;

        Ok(())
    }
}

macro_rules! component_kind {
    ($method:ident, $kind:ident) => {
        #[doc = concat!("Returns whether this interaction came from a ", stringify!($kind), " component.")]
        pub fn $method(&self) -> bool {
            self.data.component_type == oxicord_api_types::v10::components::ComponentType::$kind
        }
    };
}

impl<'a, B, M> MessageComponentContext<'a, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    component_kind!(is_button, Button);
    component_kind!(is_string_select, StringSelect);
    component_kind!(is_user_select, UserSelect);
    component_kind!(is_role_select, RoleSelect);
    component_kind!(is_mentionable_select, MentionableSelect);
    component_kind!(is_channel_select, ChannelSelect);

    /// Returns whether the component is any supported select menu.
    pub fn is_any_select(&self) -> bool {
        self.is_string_select()
            || self.is_user_select()
            || self.is_role_select()
            || self.is_mentionable_select()
            || self.is_channel_select()
    }
}
