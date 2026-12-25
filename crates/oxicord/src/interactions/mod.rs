//! Helpers for responding to interactions.

use oxicord_api_types::v10::{
    interactions::{ApiInteraction, InteractionType},
    user::ApiUser,
};

use oxicord_snowflake::GuildId;

mod autocomplete;
mod component;
mod context_menu;
mod fields;
mod modal;
mod options;
mod slash;

pub use autocomplete::*;
pub use component::*;
pub use context_menu::*;
pub use fields::*;
pub use modal::*;
pub use options::*;
pub use slash::*;

mod shared;

/// An interaction cannot be used to construct the requested context.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ContextError {
    /// The interaction has the wrong type or payload.
    #[error("expected {expected:?} interaction with matching data, got {actual:?}")]
    InvalidInteraction {
        /// The required interaction type.
        expected: InteractionType,
        /// The received interaction type.
        actual: InteractionType,
    },
    /// The interaction does not identify its invoking user.
    #[error("interaction is missing its invoking user")]
    MissingUser,
}

impl ContextError {
    pub(crate) fn new(expected: InteractionType, interaction: &ApiInteraction) -> Self {
        Self::InvalidInteraction {
            expected,
            actual: interaction.kind,
        }
    }

    /// Get the user that invoked the interaction, or return an error.
    pub(crate) fn user(interaction: &ApiInteraction) -> Result<&ApiUser, Self> {
        interaction
            .member
            .as_ref()
            .and_then(|member| member.user.as_ref())
            .or(interaction.user.as_ref())
            .ok_or(Self::MissingUser)
    }
}

/// An initial response could not be sent.
#[derive(Debug, thiserror::Error)]
pub enum InteractionResponseError {
    /// An initial response was already attempted through this context.
    #[error("an initial response has already been attempted")]
    AlreadyResponded,
    /// Discord or the transport returned an error.
    #[error(transparent)]
    Rest(#[from] oxicord_rest::RestError),
}
