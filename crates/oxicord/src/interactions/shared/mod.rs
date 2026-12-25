use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use oxicord_api_types::v10::{
    channel::{ApiChannel, ApiMessage},
    guild::ApiGuildMember,
    interactions::{
        ApiApplicationCommandInteractionData, InteractionResponseType,
        RestCreateInteractionResponseBody, RestInteractionResponseMessage,
    },
    webhook::RestUpdateWebhookMessageBody,
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_snowflake::{ChannelId, CommandId, MessageId, UserId};

mod accessors;
mod responses;

// Prevent multiple initial responses.
pub(super) fn claim_response(state: &AtomicBool) -> Result<(), InteractionResponseError> {
    state
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .map(|_| ())
        .map_err(|_| InteractionResponseError::AlreadyResponded)
}

macro_rules! response_guard {
    ($context:ident) => {
        impl<'a, B, M> $context<'a, B, M>
        where
            M: CacheModels,
            B: CacheBackend<M>,
        {
            /// Returns whether an initial response has been sent.
            pub fn has_sent_initial_response(&self) -> bool {
                self.initial_response.load(Ordering::Acquire)
            }

            // Marks the initial response state as sent.
            pub(super) fn claim_initial_response(&self) -> Result<(), InteractionResponseError> {
                claim_response(&self.initial_response)
            }
        }
    };
}

response_guard!(SlashContext);
response_guard!(AutocompleteContext);
response_guard!(MessageComponentContext);
response_guard!(ModalSubmitContext);
response_guard!(ContextMenuContext);
