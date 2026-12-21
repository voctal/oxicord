use oxicord_api_types::v10::{
    channel::ApiMessage,
    interactions::*,
    routes::Route,
    webhook::{
        RestExecuteWebhookQuery, RestGetWebhookMessageQuery, RestUpdateWebhookMessageBody,
        RestUpdateWebhookMessageQuery,
    },
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;
use oxicord_snowflake::{ApplicationId, CommandId, GuildId, InteractionId, MessageId};

use super::{Api, PendingRequest};

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Sends the initial callback response for an interaction.
    /// Returns a callback object when `with_response` is enabled.
    pub fn create_interaction_response<'a>(
        &'a self,
        interaction_id: InteractionId,
        interaction_token: &'a str,
        body: RestCreateInteractionResponseBody,
    ) -> PendingRequest<
        'a,
        RestCreateInteractionResponseQuery,
        Option<ApiInteractionCallbackResponse>,
    > {
        PendingRequest::new(
            self.rest
                .request()
                .post(Route::CreateInteractionResponse {
                    interaction_id,
                    interaction_token,
                })
                .json(&body),
        )
    }

    /// List application commands.
    pub fn list_application_commands(
        &self,
        application_id: ApplicationId,
    ) -> PendingRequest<'_, RestListApplicationCommandsQuery, Vec<ApiApplicationCommand>> {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::ListApplicationCommands { application_id }),
        )
    }

    /// Get application command.
    pub async fn get_application_command(
        &self,
        application_id: ApplicationId,
        command_id: CommandId,
    ) -> Result<ApiApplicationCommand, RestError> {
        self.rest
            .request()
            .get(Route::GetApplicationCommand {
                application_id,
                command_id,
            })
            .send()
            .await
    }

    /// Create application command.
    pub async fn create_application_command(
        &self,
        application_id: ApplicationId,
        body: RestCreateApplicationCommandBody,
    ) -> Result<ApiApplicationCommand, RestError> {
        self.rest
            .request()
            .post(Route::CreateApplicationCommand { application_id })
            .json(&body)
            .send()
            .await
    }

    /// Update application command.
    pub async fn update_application_command(
        &self,
        application_id: ApplicationId,
        command_id: CommandId,
        body: RestUpdateApplicationCommandBody,
    ) -> Result<ApiApplicationCommand, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateApplicationCommand {
                application_id,
                command_id,
            })
            .json(&body)
            .send()
            .await
    }

    /// Delete application command.
    pub async fn delete_application_command(
        &self,
        application_id: ApplicationId,
        command_id: CommandId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteApplicationCommand {
                application_id,
                command_id,
            })
            .send()
            .await
    }

    /// Bulk set application commands.
    pub async fn bulk_set_application_commands(
        &self,
        application_id: ApplicationId,
        body: Vec<RestBulkSetApplicationCommandsItem>,
    ) -> Result<Vec<ApiApplicationCommand>, RestError> {
        self.rest
            .request()
            .put(Route::BulkSetApplicationCommands { application_id })
            .json(&body)
            .send()
            .await
    }

    /// List guild application commands.
    pub fn list_guild_application_commands(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
    ) -> PendingRequest<'_, RestListGuildApplicationCommandsQuery, Vec<ApiApplicationCommand>> {
        PendingRequest::new(
            self.rest
                .request()
                .get(Route::ListGuildApplicationCommands {
                    application_id,
                    guild_id,
                }),
        )
    }

    /// Get guild application command.
    pub async fn get_guild_application_command(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
    ) -> Result<ApiApplicationCommand, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildApplicationCommand {
                application_id,
                guild_id,
                command_id,
            })
            .send()
            .await
    }

    /// Create guild application command.
    pub async fn create_guild_application_command(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        body: RestCreateGuildApplicationCommandBody,
    ) -> Result<ApiApplicationCommand, RestError> {
        self.rest
            .request()
            .post(Route::CreateGuildApplicationCommand {
                application_id,
                guild_id,
            })
            .json(&body)
            .send()
            .await
    }

    /// Update guild application command.
    pub async fn update_guild_application_command(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
        body: RestUpdateGuildApplicationCommandBody,
    ) -> Result<ApiApplicationCommand, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateGuildApplicationCommand {
                application_id,
                guild_id,
                command_id,
            })
            .json(&body)
            .send()
            .await
    }

    /// Delete guild application command.
    pub async fn delete_guild_application_command(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteGuildApplicationCommand {
                application_id,
                guild_id,
                command_id,
            })
            .send()
            .await
    }

    /// Bulk set guild application commands.
    pub async fn bulk_set_guild_application_commands(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        body: Vec<RestBulkSetGuildApplicationCommandsItem>,
    ) -> Result<Vec<ApiApplicationCommand>, RestError> {
        self.rest
            .request()
            .put(Route::BulkSetGuildApplicationCommands {
                application_id,
                guild_id,
            })
            .json(&body)
            .send()
            .await
    }

    /// Get original interaction response.
    pub fn get_original_interaction_response<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &'a str,
    ) -> PendingRequest<'a, RestGetWebhookMessageQuery, ApiMessage> {
        PendingRequest::new(self.rest.request().get(Route::GetOriginalWebhookMessage {
            webhook_id: application_id.cast(),
            webhook_token: interaction_token,
        }))
    }

    /// Update original interaction response.
    pub fn update_original_interaction_response<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &'a str,
        body: RestUpdateWebhookMessageBody,
    ) -> PendingRequest<'a, RestUpdateWebhookMessageQuery, ApiMessage> {
        PendingRequest::new(
            self.rest
                .request()
                .patch(Route::UpdateOriginalWebhookMessage {
                    webhook_id: application_id.cast(),
                    webhook_token: interaction_token,
                })
                .json(&body),
        )
    }

    /// Delete original interaction response.
    pub fn delete_original_interaction_response<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &'a str,
    ) -> PendingRequest<'a, RestGetWebhookMessageQuery, ()> {
        PendingRequest::new(
            self.rest
                .request()
                .delete(Route::DeleteOriginalWebhookMessage {
                    webhook_id: application_id.cast(),
                    webhook_token: interaction_token,
                }),
        )
    }

    /// Create interaction followup. The request always sets `wait=true` to
    /// return the created message, including when a query is supplied.
    pub fn create_interaction_followup<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &'a str,
        body: RestInteractionResponseMessage,
    ) -> PendingRequest<'a, RestExecuteWebhookQuery, ApiMessage> {
        PendingRequest::new(
            self.rest
                .request()
                .post(Route::ExecuteWebhook {
                    webhook_id: application_id.cast(),
                    webhook_token: interaction_token,
                })
                .json(&body),
        )
        .force_wait()
    }

    /// Get interaction followup.
    pub fn get_interaction_followup<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &'a str,
        message_id: MessageId,
    ) -> PendingRequest<'a, RestGetWebhookMessageQuery, ApiMessage> {
        PendingRequest::new(self.rest.request().get(Route::GetWebhookMessage {
            webhook_id: application_id.cast(),
            webhook_token: interaction_token,
            message_id,
        }))
    }

    /// Update interaction followup.
    pub fn update_interaction_followup<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &'a str,
        message_id: MessageId,
        body: RestUpdateWebhookMessageBody,
    ) -> PendingRequest<'a, RestUpdateWebhookMessageQuery, ApiMessage> {
        PendingRequest::new(
            self.rest
                .request()
                .patch(Route::UpdateWebhookMessage {
                    webhook_id: application_id.cast(),
                    webhook_token: interaction_token,
                    message_id,
                })
                .json(&body),
        )
    }

    /// Delete interaction followup.
    pub fn delete_interaction_followup<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &'a str,
        message_id: MessageId,
    ) -> PendingRequest<'a, RestGetWebhookMessageQuery, ()> {
        PendingRequest::new(self.rest.request().delete(Route::DeleteWebhookMessage {
            webhook_id: application_id.cast(),
            webhook_token: interaction_token,
            message_id,
        }))
    }
}
