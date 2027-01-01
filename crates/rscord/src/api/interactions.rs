use super::{AcceptsFiles, Api, Execute, PendingRequest, send};
use rscord_api_types::v10::{
    channel::ApiMessage,
    interactions::*,
    routes::Route,
    webhook::{
        RestExecuteWebhookQuery, RestGetWebhookMessageQuery, RestUpdateWebhookMessageBody,
        RestUpdateWebhookMessageQuery,
    },
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{ApplicationId, CommandId, GuildId, InteractionId, MessageId};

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
        interaction_token: &str,
        body: RestCreateInteractionResponseBody,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = Option<ApiInteractionCallbackResponse>, Error = RestError>
        + use<'a, B, M>,
        RestCreateInteractionResponseQuery,
        AcceptsFiles,
    > {
        send(
            self.rest
                .request()
                .post(Route::CreateInteractionResponse {
                    interaction_id,
                    interaction_token,
                })
                .json(&body),
        )
        .accept_query()
        .accept_files()
    }

    /// Get global application commands.
    ///
    /// `GET /applications/{application_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#get-global-application-commands>
    pub fn list_application_commands(
        &self,
        application_id: ApplicationId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiApplicationCommand>, Error = RestError>,
        RestListApplicationCommandsQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListApplicationCommands { application_id }),
        )
        .accept_query()
    }

    /// Get global application command.
    ///
    /// `GET /applications/{application_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#get-global-application-command>
    pub fn get_application_command(
        &self,
        application_id: ApplicationId,
        command_id: CommandId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplicationCommand, Error = RestError>>
    {
        send(self.rest.request().get(Route::GetApplicationCommand {
            application_id,
            command_id,
        }))
    }

    /// Create global application command.
    ///
    /// `POST /applications/{application_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#create-global-application-command>
    pub fn create_application_command(
        &self,
        application_id: ApplicationId,
        body: RestCreateApplicationCommandBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplicationCommand, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .post(Route::CreateApplicationCommand { application_id })
                .json(&body),
        )
    }

    /// Edit global application command.
    ///
    /// `PATCH /applications/{application_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#edit-global-application-command>
    pub fn update_application_command(
        &self,
        application_id: ApplicationId,
        command_id: CommandId,
        body: RestUpdateApplicationCommandBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplicationCommand, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .patch(Route::UpdateApplicationCommand {
                    application_id,
                    command_id,
                })
                .json(&body),
        )
    }

    /// Delete global application command.
    ///
    /// `DELETE /applications/{application_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#delete-global-application-command>
    pub fn delete_application_command(
        &self,
        application_id: ApplicationId,
        command_id: CommandId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(self.rest.request().delete(Route::DeleteApplicationCommand {
            application_id,
            command_id,
        }))
    }

    /// Bulk overwrite global application commands.
    ///
    /// `PUT /applications/{application_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#bulk-overwrite-global-application-commands>
    pub fn bulk_set_application_commands(
        &self,
        application_id: ApplicationId,
        body: Vec<RestBulkSetApplicationCommandsItem>,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiApplicationCommand>, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .put(Route::BulkSetApplicationCommands { application_id })
                .json(&body),
        )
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
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiApplicationCommand>, Error = RestError>,
        RestListGuildApplicationCommandsQuery,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListGuildApplicationCommands {
                    application_id,
                    guild_id,
                }),
        )
        .accept_query()
    }

    /// Get guild application command.
    ///
    /// `GET /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#get-guild-application-command>
    pub fn get_guild_application_command(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplicationCommand, Error = RestError>>
    {
        send(self.rest.request().get(Route::GetGuildApplicationCommand {
            application_id,
            guild_id,
            command_id,
        }))
    }

    /// Create guild application command.
    ///
    /// `POST /applications/{application_id}/guilds/{guild_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#create-guild-application-command>
    pub fn create_guild_application_command(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        body: RestCreateGuildApplicationCommandBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplicationCommand, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .post(Route::CreateGuildApplicationCommand {
                    application_id,
                    guild_id,
                })
                .json(&body),
        )
    }

    /// Edit guild application command.
    ///
    /// `PATCH /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#edit-guild-application-command>
    pub fn update_guild_application_command(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
        body: RestUpdateGuildApplicationCommandBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiApplicationCommand, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .patch(Route::UpdateGuildApplicationCommand {
                    application_id,
                    guild_id,
                    command_id,
                })
                .json(&body),
        )
    }

    /// Delete guild application command.
    ///
    /// `DELETE /applications/{application_id}/guilds/{guild_id}/commands/{command_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#delete-guild-application-command>
    pub fn delete_guild_application_command(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteGuildApplicationCommand {
                    application_id,
                    guild_id,
                    command_id,
                }),
        )
    }

    /// Bulk overwrite guild application commands.
    ///
    /// `PUT /applications/{application_id}/guilds/{guild_id}/commands`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#bulk-overwrite-guild-application-commands>
    pub fn bulk_set_guild_application_commands(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        body: Vec<RestBulkSetGuildApplicationCommandsItem>,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiApplicationCommand>, Error = RestError>>
    {
        send(
            self.rest
                .request()
                .put(Route::BulkSetGuildApplicationCommands {
                    application_id,
                    guild_id,
                })
                .json(&body),
        )
    }

    /// Get original interaction response.
    ///
    /// `GET /webhooks/{webhook_id}/{webhook_token}/messages/@original`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#get-original-interaction-response>
    pub fn get_original_interaction_response<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &str,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiMessage, Error = RestError> + use<'a, B, M>,
        RestGetWebhookMessageQuery,
    > {
        send(self.rest.request().get(Route::GetOriginalWebhookMessage {
            webhook_id: application_id.cast(),
            webhook_token: interaction_token,
        }))
        .accept_query()
    }

    /// Edit original interaction response.
    ///
    /// `PATCH /webhooks/{webhook_id}/{webhook_token}/messages/@original`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#edit-original-interaction-response>
    pub fn update_original_interaction_response<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &str,
        body: RestUpdateWebhookMessageBody,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiMessage, Error = RestError> + use<'a, B, M>,
        RestUpdateWebhookMessageQuery,
        AcceptsFiles,
    > {
        send(
            self.rest
                .request()
                .patch(Route::UpdateOriginalWebhookMessage {
                    webhook_id: application_id.cast(),
                    webhook_token: interaction_token,
                })
                .json(&body),
        )
        .accept_query()
        .accept_files()
    }

    /// Delete original interaction response.
    ///
    /// `DELETE /webhooks/{webhook_id}/{webhook_token}/messages/@original`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#delete-original-interaction-response>
    pub fn delete_original_interaction_response<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &str,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = (), Error = RestError> + use<'a, B, M>,
        RestGetWebhookMessageQuery,
    > {
        send(
            self.rest
                .request()
                .delete(Route::DeleteOriginalWebhookMessage {
                    webhook_id: application_id.cast(),
                    webhook_token: interaction_token,
                }),
        )
        .accept_query()
    }

    /// Create followup message.
    ///
    /// `POST /webhooks/{webhook_id}/{webhook_token}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#create-followup-message>
    pub fn create_interaction_followup<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &str,
        body: RestInteractionResponseMessage,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiMessage, Error = RestError> + use<'a, B, M>,
        RestExecuteWebhookQuery,
        AcceptsFiles,
    > {
        send(
            self.rest
                .request()
                .post(Route::ExecuteWebhook {
                    webhook_id: application_id.cast(),
                    webhook_token: interaction_token,
                })
                .json(&body),
        )
        .force_wait()
        .accept_query()
        .accept_files()
    }

    /// Get followup message.
    ///
    /// `GET /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#get-followup-message>
    pub fn get_interaction_followup<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &str,
        message_id: MessageId,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiMessage, Error = RestError> + use<'a, B, M>,
        RestGetWebhookMessageQuery,
    > {
        send(self.rest.request().get(Route::GetWebhookMessage {
            webhook_id: application_id.cast(),
            webhook_token: interaction_token,
            message_id,
        }))
        .accept_query()
    }

    /// Edit followup message.
    ///
    /// `PATCH /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#edit-followup-message>
    pub fn update_interaction_followup<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &str,
        message_id: MessageId,
        body: RestUpdateWebhookMessageBody,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = ApiMessage, Error = RestError> + use<'a, B, M>,
        RestUpdateWebhookMessageQuery,
        AcceptsFiles,
    > {
        send(
            self.rest
                .request()
                .patch(Route::UpdateWebhookMessage {
                    webhook_id: application_id.cast(),
                    webhook_token: interaction_token,
                    message_id,
                })
                .json(&body),
        )
        .accept_query()
        .accept_files()
    }

    /// Delete followup message.
    ///
    /// `DELETE /webhooks/{webhook_id}/{webhook_token}/messages/{message_id}`
    ///
    /// See: <https://docs.discord.com/developers/interactions/receiving-and-responding#delete-followup-message>
    pub fn delete_interaction_followup<'a>(
        &'a self,
        application_id: ApplicationId,
        interaction_token: &str,
        message_id: MessageId,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = (), Error = RestError> + use<'a, B, M>,
        RestGetWebhookMessageQuery,
    > {
        send(self.rest.request().delete(Route::DeleteWebhookMessage {
            webhook_id: application_id.cast(),
            webhook_token: interaction_token,
            message_id,
        }))
        .accept_query()
    }

    /// Get guild application command permissions.
    ///
    /// `GET /applications/{application_id}/guilds/{guild_id}/commands/permissions`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#get-guild-application-command-permissions>
    pub fn list_guild_application_command_permissions(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = Vec<ApiGuildApplicationCommandPermissions>, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::ListGuildApplicationCommandPermissions {
                    application_id,
                    guild_id,
                }),
        )
    }

    /// Get application command permissions.
    ///
    /// `GET /applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#get-application-command-permissions>
    pub fn get_guild_application_command_permissions(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiGuildApplicationCommandPermissions, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .get(Route::GetGuildApplicationCommandPermissions {
                    application_id,
                    guild_id,
                    command_id,
                }),
        )
    }

    /// Edit application command permissions. Requires a `Bearer` token.
    ///
    /// `PUT /applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions`
    ///
    /// See: <https://docs.discord.com/developers/interactions/application-commands#edit-application-command-permissions>
    pub fn set_guild_application_command_permissions(
        &self,
        application_id: ApplicationId,
        guild_id: GuildId,
        command_id: CommandId,
        body: RestSetGuildApplicationCommandPermissionsBody,
    ) -> PendingRequest<
        '_,
        impl Execute<'_, Output = ApiGuildApplicationCommandPermissions, Error = RestError>,
    > {
        send(
            self.rest
                .request()
                .put(Route::SetGuildApplicationCommandPermissions {
                    application_id,
                    guild_id,
                    command_id,
                })
                .json(&body),
        )
    }
}
