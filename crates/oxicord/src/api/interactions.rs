use super::{Api, PendingRequest};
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

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Create interaction response.
    ///
    /// `POST /interactions/{interaction_id}/{interaction_token}/callback`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#create-interaction-response>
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

    /// Get global application commands.
    ///
    /// `GET /applications/{application_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#get-global-application-commands>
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

    /// Get global application command.
    ///
    /// `GET /applications/{application_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#get-global-application-command>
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

    /// Create global application command.
    ///
    /// `POST /applications/{application_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#create-global-application-command>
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

    /// Edit global application command.
    ///
    /// `PATCH /applications/{application_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#edit-global-application-command>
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

    /// Delete global application command.
    ///
    /// `DELETE /applications/{application_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#delete-global-application-command>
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

    /// Bulk overwrite global application commands.
    ///
    /// `PUT /applications/{application_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#bulk-overwrite-global-application-commands>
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

    /// Get guild application commands.
    ///
    /// `GET /applications/{application_id}/guilds/{guild_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#get-guild-application-commands>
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
    ///
    /// `GET /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#get-guild-application-command>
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
    ///
    /// `POST /applications/{application_id}/guilds/{guild_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#create-guild-application-command>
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

    /// Edit guild application command.
    ///
    /// `PATCH /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#edit-guild-application-command>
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
    ///
    /// `DELETE /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#delete-guild-application-command>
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

    /// Bulk overwrite guild application commands.
    ///
    /// `PUT /applications/{application_id}/guilds/{guild_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#bulk-overwrite-guild-application-commands>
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
    ///
    /// `GET /webhooks/{webhook_id}/{webhook_token}/messages/@original`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#get-original-interaction-response>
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

    /// Edit original interaction response.
    ///
    /// `PATCH /webhooks/{webhook_id}/{webhook_token}/messages/@original`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#edit-original-interaction-response>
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
    ///
    /// `DELETE /webhooks/{webhook_id}/{webhook_token}/messages/@original`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#delete-original-interaction-response>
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

    /// Create followup message.
    ///
    /// `POST /webhooks/{webhook_id}/{webhook_token}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#create-followup-message>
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

    /// Get followup message.
    ///
    /// `GET /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#get-followup-message>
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

    /// Edit followup message.
    ///
    /// `PATCH /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#edit-followup-message>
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

    /// Delete followup message.
    ///
    /// `DELETE /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#delete-followup-message>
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
