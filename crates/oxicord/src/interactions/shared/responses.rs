use super::*;
use oxicord_api_types::v10::interactions::{
    ApiInteractionCallbackResponse, RestCreateInteractionResponseQuery,
    RestInteractionResponseModal,
};
use oxicord_rest::RestError;

// Closure variants of the methods. They return the future of the method they call.
macro_rules! builder_responses {
    ($context:ident) => {
        impl<'a, B, M> $context<'a, B, M>
        where
            M: CacheModels,
            B: CacheBackend<M>,
        {
            /// Like [`reply`](Self::reply), but builds the message with a closure.
            ///
            /// ```ignore
            /// context.reply_with(|r| r.content("hello")).await?;
            /// ```
            pub fn reply_with<F>(
                &self,
                f: F,
            ) -> impl Future<Output = Result<(), InteractionResponseError>>
            where
                F: FnOnce(RestInteractionResponseMessage) -> RestInteractionResponseMessage,
            {
                self.reply(f(RestInteractionResponseMessage::new()))
            }

            /// Like [`edit_reply`](Self::edit_reply), but builds the body with a closure.
            pub fn edit_reply_with<F>(
                &self,
                f: F,
            ) -> impl Future<Output = Result<ApiMessage, RestError>>
            where
                F: FnOnce(RestUpdateWebhookMessageBody) -> RestUpdateWebhookMessageBody,
            {
                self.edit_reply(f(RestUpdateWebhookMessageBody::new()))
            }

            /// Like [`follow_up`](Self::follow_up), but builds the message with a closure.
            pub fn follow_up_with<F>(
                &self,
                f: F,
            ) -> impl Future<Output = Result<ApiMessage, RestError>>
            where
                F: FnOnce(RestInteractionResponseMessage) -> RestInteractionResponseMessage,
            {
                self.follow_up(f(RestInteractionResponseMessage::new()))
            }

            /// Like [`edit_follow_up`](Self::edit_follow_up), but builds the body with a closure.
            pub fn edit_follow_up_with<F>(
                &self,
                id: MessageId,
                f: F,
            ) -> impl Future<Output = Result<ApiMessage, RestError>>
            where
                F: FnOnce(RestUpdateWebhookMessageBody) -> RestUpdateWebhookMessageBody,
            {
                self.edit_follow_up(id, f(RestUpdateWebhookMessageBody::new()))
            }
        }
    };
}

builder_responses!(SlashContext);
builder_responses!(ContextMenuContext);
builder_responses!(MessageComponentContext);
builder_responses!(ModalSubmitContext);

macro_rules! activity_response {
    ($context:ident) => {
        impl<'a, B, M> $context<'a, B, M>
        where
            M: CacheModels,
            B: CacheBackend<M>,
        {
            /// Launches the application's Activity as the initial response.
            pub async fn launch_activity(&self) -> Result<(), InteractionResponseError> {
                self.claim_initial_response()?;

                let body =
                    RestCreateInteractionResponseBody::new(InteractionResponseType::LaunchActivity);
                self.api
                    .create_interaction_response(self.interaction.id, &self.interaction.token, body)
                    .await?;

                Ok(())
            }
        }
    };
}

activity_response!(SlashContext);
activity_response!(ContextMenuContext);
activity_response!(MessageComponentContext);
activity_response!(ModalSubmitContext);

macro_rules! component_responses {
    ($context:ident) => {
        impl<'a, B, M> $context<'a, B, M>
        where
            M: CacheModels,
            B: CacheBackend<M>,
        {
            /// Returns the source message, when the interaction has one.
            pub fn message(&self) -> Option<&'a ApiMessage> {
                self.interaction.message.as_deref()
            }

            /// Sends a new reply as the initial response.
            pub async fn reply(
                &self,
                message: RestInteractionResponseMessage,
            ) -> Result<(), InteractionResponseError> {
                self.claim_initial_response()?;

                let body = RestCreateInteractionResponseBody::new(
                    InteractionResponseType::ChannelMessageWithSource,
                )
                .data(message);
                self.api
                    .create_interaction_response(self.interaction.id, &self.interaction.token, body)
                    .await?;

                Ok(())
            }

            /// Defers a new reply with a loading state.
            pub async fn defer_reply(
                &self,
                ephemeral: bool,
            ) -> Result<(), InteractionResponseError> {
                self.claim_initial_response()?;

                let body = RestCreateInteractionResponseBody::new(
                    InteractionResponseType::DeferredChannelMessageWithSource,
                )
                .data(RestInteractionResponseMessage::new().ephemeral(ephemeral));
                self.api
                    .create_interaction_response(self.interaction.id, &self.interaction.token, body)
                    .await?;

                Ok(())
            }

            /// Defers an update to the source message.
            pub async fn defer_update(&self) -> Result<(), InteractionResponseError> {
                self.claim_initial_response()?;

                let body = RestCreateInteractionResponseBody::new(
                    InteractionResponseType::DeferredUpdateMessage,
                );
                self.api
                    .create_interaction_response(self.interaction.id, &self.interaction.token, body)
                    .await?;
                Ok(())
            }

            /// Updates the source message. Modal submissions require a source message.
            pub async fn update(
                &self,
                message: RestInteractionResponseMessage,
            ) -> Result<(), InteractionResponseError> {
                self.claim_initial_response()?;

                let body =
                    RestCreateInteractionResponseBody::new(InteractionResponseType::UpdateMessage)
                        .data(message);
                self.api
                    .create_interaction_response(self.interaction.id, &self.interaction.token, body)
                    .await?;

                Ok(())
            }

            /// Like [`update`](Self::update), but builds the message with a closure.
            pub fn update_with<F>(
                &self,
                f: F,
            ) -> impl Future<Output = Result<(), InteractionResponseError>>
            where
                F: FnOnce(RestInteractionResponseMessage) -> RestInteractionResponseMessage,
            {
                self.update(f(RestInteractionResponseMessage::new()))
            }

            /// Fetches the original reply.
            pub async fn fetch_reply(&self) -> Result<ApiMessage, oxicord_rest::RestError> {
                self.api
                    .get_original_interaction_response(
                        self.interaction.application_id,
                        &self.interaction.token,
                    )
                    .await
            }

            /// Deletes the original reply.
            pub async fn delete_reply(&self) -> Result<(), oxicord_rest::RestError> {
                self.api
                    .delete_original_interaction_response(
                        self.interaction.application_id,
                        &self.interaction.token,
                    )
                    .await
            }

            /// Edits the original response.
            pub async fn edit_reply(
                &self,
                body: RestUpdateWebhookMessageBody,
            ) -> Result<ApiMessage, oxicord_rest::RestError> {
                self.api
                    .update_original_interaction_response(
                        self.interaction.application_id,
                        &self.interaction.token,
                        body,
                    )
                    .await
            }

            /// Sends a follow-up message.
            pub async fn follow_up(
                &self,
                message: RestInteractionResponseMessage,
            ) -> Result<ApiMessage, oxicord_rest::RestError> {
                self.api
                    .create_interaction_followup(
                        self.interaction.application_id,
                        &self.interaction.token,
                        message,
                    )
                    .await
            }

            /// Fetches a follow-up message.
            pub async fn fetch_follow_up(
                &self,
                id: MessageId,
            ) -> Result<ApiMessage, oxicord_rest::RestError> {
                self.api
                    .get_interaction_followup(
                        self.interaction.application_id,
                        &self.interaction.token,
                        id,
                    )
                    .await
            }

            /// Edits a follow-up message.
            pub async fn edit_follow_up(
                &self,
                id: MessageId,
                body: RestUpdateWebhookMessageBody,
            ) -> Result<ApiMessage, oxicord_rest::RestError> {
                self.api
                    .update_interaction_followup(
                        self.interaction.application_id,
                        &self.interaction.token,
                        id,
                        body,
                    )
                    .await
            }

            /// Deletes a follow-up message.
            pub async fn delete_follow_up(
                &self,
                id: MessageId,
            ) -> Result<(), oxicord_rest::RestError> {
                self.api
                    .delete_interaction_followup(
                        self.interaction.application_id,
                        &self.interaction.token,
                        id,
                    )
                    .await
            }
        }
    };
}

component_responses!(MessageComponentContext);
component_responses!(ModalSubmitContext);

macro_rules! command_responses {
    ($context:ident) => {
        impl<'a, B, M> $context<'a, B, M>
        where
            M: CacheModels,
            B: CacheBackend<M>,
        {
            /// Sends the initial reply.
            pub async fn reply(
                &self,
                message: RestInteractionResponseMessage,
            ) -> Result<(), InteractionResponseError> {
                self.claim_initial_response()?;

                let body = RestCreateInteractionResponseBody::new(
                    InteractionResponseType::ChannelMessageWithSource,
                )
                .data(message);
                self.api
                    .create_interaction_response(self.interaction.id, &self.interaction.token, body)
                    .await?;

                Ok(())
            }

            /// Sends the initial reply.
            pub async fn reply_with_response(
                &self,
                message: RestInteractionResponseMessage,
            ) -> Result<Option<ApiInteractionCallbackResponse>, InteractionResponseError> {
                self.claim_initial_response()?;

                let body = RestCreateInteractionResponseBody::new(
                    InteractionResponseType::ChannelMessageWithSource,
                )
                .data(message);
                self.api
                    .create_interaction_response(self.interaction.id, &self.interaction.token, body)
                    .with_query(RestCreateInteractionResponseQuery::new().with_response(true))
                    .await
                    .map_err(Into::into)
            }

            /// Defers the command with a loading state. Use `edit_reply` to edit the deferred reply.
            pub async fn defer_reply(
                &self,
                ephemeral: bool,
            ) -> Result<(), InteractionResponseError> {
                self.claim_initial_response()?;

                let body = RestCreateInteractionResponseBody::new(
                    InteractionResponseType::DeferredChannelMessageWithSource,
                )
                .data(RestInteractionResponseMessage::new().ephemeral(ephemeral));
                self.api
                    .create_interaction_response(self.interaction.id, &self.interaction.token, body)
                    .await?;

                Ok(())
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

            /// Fetches the original reply.
            pub async fn fetch_reply(&self) -> Result<ApiMessage, RestError> {
                self.api
                    .get_original_interaction_response(
                        self.interaction.application_id,
                        &self.interaction.token,
                    )
                    .await
            }

            /// Edits the original reply (including a deferred reply).
            pub async fn edit_reply(
                &self,
                body: RestUpdateWebhookMessageBody,
            ) -> Result<ApiMessage, RestError> {
                self.api
                    .update_original_interaction_response(
                        self.interaction.application_id,
                        &self.interaction.token,
                        body,
                    )
                    .await
            }

            /// Deletes the original reply.
            pub async fn delete_reply(&self) -> Result<(), RestError> {
                self.api
                    .delete_original_interaction_response(
                        self.interaction.application_id,
                        &self.interaction.token,
                    )
                    .await
            }

            /// Sends an additional message after the initial response.
            pub async fn follow_up(
                &self,
                message: RestInteractionResponseMessage,
            ) -> Result<ApiMessage, RestError> {
                self.api
                    .create_interaction_followup(
                        self.interaction.application_id,
                        &self.interaction.token,
                        message,
                    )
                    .await
            }

            /// Fetches a follow-up message by ID.
            pub async fn fetch_follow_up(&self, id: MessageId) -> Result<ApiMessage, RestError> {
                self.api
                    .get_interaction_followup(
                        self.interaction.application_id,
                        &self.interaction.token,
                        id,
                    )
                    .await
            }

            /// Edits a follow-up message by ID.
            pub async fn edit_follow_up(
                &self,
                id: MessageId,
                body: RestUpdateWebhookMessageBody,
            ) -> Result<ApiMessage, RestError> {
                self.api
                    .update_interaction_followup(
                        self.interaction.application_id,
                        &self.interaction.token,
                        id,
                        body,
                    )
                    .await
            }

            /// Deletes a follow-up message by ID.
            pub async fn delete_follow_up(&self, id: MessageId) -> Result<(), RestError> {
                self.api
                    .delete_interaction_followup(
                        self.interaction.application_id,
                        &self.interaction.token,
                        id,
                    )
                    .await
            }

            /// Defers the initial reply with a loading state.
            pub async fn defer(&self, ephemeral: bool) -> Result<(), InteractionResponseError> {
                self.defer_reply(ephemeral).await
            }
        }
    };
}

command_responses!(SlashContext);
command_responses!(ContextMenuContext);

#[cfg(test)]
mod response_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn only_one_concurrent_initial_response_can_claim_the_guard() {
        let guard = AtomicBool::new(false);
        let successes = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..8)
                .map(|_| scope.spawn(|| claim_response(&guard).is_ok()))
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().unwrap())
                .filter(|success| *success)
                .count()
        });
        assert_eq!(successes, 1);
        assert!(guard.load(Ordering::Acquire));
    }
}
