use std::sync::atomic::AtomicBool;

use oxicord_api_types::v10::{
    interactions::{
        ApiApplicationCommandInteractionData, ApiApplicationCommandInteractionDataOption,
        ApiApplicationCommandOptionChoice, ApiInteraction, ApiInteractionData,
        InteractionResponseType, InteractionType, RestCreateInteractionResponseBody,
        RestInteractionResponseAutocomplete,
    },
    user::ApiUser,
};
use oxicord_cache::{CacheBackend, CacheModels, DefaultCacheModels, InMemoryBackend};

use super::{ContextError, InteractionResponseError};
use crate::api::Api;

/// A context for responding to command autocomplete.
pub struct AutocompleteContext<'a, B = InMemoryBackend<DefaultCacheModels>, M = DefaultCacheModels>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// The interaction.
    pub interaction: &'a ApiInteraction,
    pub api: &'a Api<B, M>,
    pub user: &'a ApiUser,
    pub(super) data: &'a ApiApplicationCommandInteractionData,
    pub(super) initial_response: AtomicBool,
}

impl<'a, B, M> AutocompleteContext<'a, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Creates a context if the interaction has the valid type.
    pub fn new(interaction: &'a ApiInteraction, api: &'a Api<B, M>) -> Result<Self, ContextError> {
        match (interaction.kind, interaction.data.as_ref()) {
            (
                InteractionType::ApplicationCommandAutocomplete,
                Some(ApiInteractionData::ApplicationCommandAutocomplete(data)),
            ) => Ok(Self {
                interaction,
                api,
                user: ContextError::user(interaction)?,
                data,
                initial_response: AtomicBool::new(false),
            }),
            _ => Err(ContextError::new(
                InteractionType::ApplicationCommandAutocomplete,
                interaction,
            )),
        }
    }

    /// Sends the autocomplete choices (max 25).
    pub async fn respond(
        &self,
        choices: Vec<ApiApplicationCommandOptionChoice>,
    ) -> Result<(), InteractionResponseError> {
        self.claim_initial_response()?;

        let body = RestCreateInteractionResponseBody::new(
            InteractionResponseType::ApplicationCommandAutocompleteResult,
        )
        .data(RestInteractionResponseAutocomplete { choices });
        self.api
            .create_interaction_response(self.interaction.id, &self.interaction.token, body)
            .await?;

        Ok(())
    }
}

/// The current value of a focused autocomplete option.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FocusedValue<'a> {
    /// A string value.
    String(&'a str),
    /// An integer value.
    Integer(i64),
    /// A numeric value.
    Number(f64),
}

// Find the focused leaf inside the active command or subcommand.
pub(crate) fn focused_option(
    data: &ApiApplicationCommandInteractionData,
) -> Option<&ApiApplicationCommandInteractionDataOption> {
    fn find(
        options: &[ApiApplicationCommandInteractionDataOption],
    ) -> Option<&ApiApplicationCommandInteractionDataOption> {
        options.iter().find_map(|option| {
            if option.focused == Some(true) {
                Some(option)
            } else {
                option.options.as_deref().and_then(find)
            }
        })
    }

    find(data.options.as_deref()?)
}

impl<'a, B, M> AutocompleteContext<'a, B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Returns the focused option name and value, if available.
    pub fn get_focused(&self) -> Option<(&'a str, FocusedValue<'a>)> {
        use oxicord_api_types::v10::interactions::{
            ApplicationCommandOptionType as Kind, ApplicationCommandOptionValue as Value,
        };

        let option = focused_option(self.data)?;

        let value = match option.value.as_ref()? {
            Value::String(value) => FocusedValue::String(value),
            Value::Integer(value) if option.kind == Kind::Number => {
                FocusedValue::Number(*value as f64)
            }
            Value::Integer(value) => FocusedValue::Integer(*value),
            Value::Number(value) => FocusedValue::Number(*value),
            _ => return None,
        };

        Some((&option.name, value))
    }

    /// Returns the focused string, if there is one.
    pub fn get_focused_string(&self) -> Option<&'a str> {
        match self.get_focused()?.1 {
            FocusedValue::String(value) => Some(value),
            _ => None,
        }
    }

    /// Returns the focused integer, if there is one.
    pub fn get_focused_integer(&self) -> Option<i64> {
        match self.get_focused()?.1 {
            FocusedValue::Integer(value) => Some(value),
            _ => None,
        }
    }

    /// Returns the focused number, if there is one.
    pub fn get_focused_number(&self) -> Option<f64> {
        match self.get_focused()?.1 {
            FocusedValue::Number(value) => Some(value),
            _ => None,
        }
    }
}
