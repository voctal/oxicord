//! Webhook API methods.

use super::{AcceptsFiles, Api, Execute, PendingRequest, send, send_raw};
use bytes::Bytes;
use rscord_api_types::v10::{
    channel::ApiMessage,
    routes::Route,
    webhook::{
        ApiWebhook, RestCreateWebhookBody, RestExecuteCompatibleWebhookQuery,
        RestExecuteWebhookBody, RestExecuteWebhookQuery, RestUpdateWebhookBody,
        RestUpdateWebhookByTokenBody,
    },
};
use rscord_cache::{CacheBackend, CacheModels};
use rscord_rest::RestError;
use rscord_snowflake::{ChannelId, GuildId, WebhookId};
use serde::Serialize;

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Create webhook.
    ///
    /// `POST /channels/{channel_id}/webhooks`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#create-webhook>
    pub fn create_webhook(
        &self,
        channel_id: ChannelId,
        body: RestCreateWebhookBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiWebhook, Error = RestError>> {
        send(
            self.rest
                .request()
                .post(Route::CreateWebhook { channel_id })
                .json(&body),
        )
    }

    /// Get webhook.
    ///
    /// `GET /webhooks/{webhook_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#get-webhook>
    pub fn get_webhook(
        &self,
        webhook_id: WebhookId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiWebhook, Error = RestError>> {
        send(self.rest.request().get(Route::GetWebhook { webhook_id }))
    }

    /// Get webhook with token.
    ///
    /// `GET /webhooks/{webhook_id}/{webhook_token}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#get-webhook-with-token>
    pub fn get_webhook_by_token<'a>(
        &'a self,
        webhook_id: WebhookId,
        webhook_token: &str,
    ) -> PendingRequest<'a, impl Execute<'a, Output = ApiWebhook, Error = RestError> + use<'a, B, M>>
    {
        send(self.rest.request().get(Route::GetWebhookByToken {
            webhook_id,
            webhook_token,
        }))
    }

    /// Modify webhook.
    ///
    /// `PATCH /webhooks/{webhook_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#modify-webhook>
    pub fn update_webhook(
        &self,
        webhook_id: WebhookId,
        body: RestUpdateWebhookBody,
    ) -> PendingRequest<'_, impl Execute<'_, Output = ApiWebhook, Error = RestError>> {
        send(
            self.rest
                .request()
                .patch(Route::UpdateWebhook { webhook_id })
                .json(&body),
        )
    }

    /// Modify webhook with token.
    ///
    /// `PATCH /webhooks/{webhook_id}/{webhook_token}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#modify-webhook-with-token>
    pub fn update_webhook_by_token<'a>(
        &'a self,
        webhook_id: WebhookId,
        webhook_token: &str,
        body: RestUpdateWebhookByTokenBody,
    ) -> PendingRequest<'a, impl Execute<'a, Output = ApiWebhook, Error = RestError> + use<'a, B, M>>
    {
        send(
            self.rest
                .request()
                .patch(Route::UpdateWebhookByToken {
                    webhook_id,
                    webhook_token,
                })
                .json(&body),
        )
    }

    /// Delete webhook.
    ///
    /// `DELETE /webhooks/{webhook_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#delete-webhook>
    pub fn delete_webhook(
        &self,
        webhook_id: WebhookId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = (), Error = RestError>> {
        send(
            self.rest
                .request()
                .delete(Route::DeleteWebhook { webhook_id }),
        )
    }

    /// Delete webhook with token.
    ///
    /// `DELETE /webhooks/{webhook_id}/{webhook_token}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#delete-webhook-with-token>
    pub fn delete_webhook_by_token<'a>(
        &'a self,
        webhook_id: WebhookId,
        webhook_token: &str,
    ) -> PendingRequest<'a, impl Execute<'a, Output = (), Error = RestError> + use<'a, B, M>> {
        send(self.rest.request().delete(Route::DeleteWebhookByToken {
            webhook_id,
            webhook_token,
        }))
    }

    /// Get channel webhooks.
    ///
    /// `GET /channels/{channel_id}/webhooks`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#get-channel-webhooks>
    pub fn list_channel_webhooks(
        &self,
        channel_id: ChannelId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiWebhook>, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::ListChannelWebhooks { channel_id }),
        )
    }

    /// Get guild webhooks.
    ///
    /// `GET /guilds/{guild_id}/webhooks`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#get-guild-webhooks>
    pub fn get_guild_webhooks(
        &self,
        guild_id: GuildId,
    ) -> PendingRequest<'_, impl Execute<'_, Output = Vec<ApiWebhook>, Error = RestError>> {
        send(
            self.rest
                .request()
                .get(Route::GetGuildWebhooks { guild_id }),
        )
    }

    /// Execute a webhook.
    ///
    /// `POST /webhooks/{webhook_id}/{webhook_token}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#execute-webhook>
    pub fn execute_webhook<'a>(
        &'a self,
        webhook_id: WebhookId,
        webhook_token: &str,
        body: RestExecuteWebhookBody,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = Option<ApiMessage>, Error = RestError> + use<'a, B, M>,
        RestExecuteWebhookQuery,
        AcceptsFiles,
    > {
        send(
            self.rest
                .request()
                .post(Route::ExecuteWebhook {
                    webhook_id,
                    webhook_token,
                })
                .json(&body),
        )
        .accept_query()
        .accept_files()
    }

    /// Execute Slack-compatible webhook. The body is the one of Slack, and the response is not JSON.
    ///
    /// `POST /webhooks/{webhook_id}/{webhook_token}/slack`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#execute-slackcompatible-webhook>
    pub fn execute_slack_compatible_webhook<'a>(
        &'a self,
        webhook_id: WebhookId,
        webhook_token: &str,
        body: &impl Serialize,
    ) -> PendingRequest<
        'a,
        impl Execute<'a, Output = Bytes, Error = RestError>,
        RestExecuteCompatibleWebhookQuery,
    > {
        send_raw(
            self.rest
                .request()
                .post(Route::ExecuteSlackCompatibleWebhook {
                    webhook_id,
                    webhook_token,
                })
                .json(body),
        )
        .accept_query()
    }
}
