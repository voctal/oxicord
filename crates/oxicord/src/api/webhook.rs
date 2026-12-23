//! Webhook API methods.

use crate::api::PendingRequest;

use super::Api;
use oxicord_api_types::v10::{
    channel::RestCreateMessageBody,
    routes::Route,
    webhook::{
        ApiWebhook, RestCreateWebhookBody, RestExecuteWebhookBody, RestExecuteWebhookQuery,
        RestUpdateWebhookBody, RestUpdateWebhookByTokenBody,
    },
};
use oxicord_cache::{CacheBackend, CacheModels};
use oxicord_rest::RestError;
use oxicord_snowflake::{ChannelId, GuildId, WebhookId};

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
    pub async fn create_webhook(
        &self,
        channel_id: ChannelId,
        body: RestCreateWebhookBody,
    ) -> Result<ApiWebhook, RestError> {
        self.rest
            .request()
            .post(Route::CreateWebhook { channel_id })
            .json(&body)
            .send()
            .await
    }

    /// Get webhook.
    ///
    /// `GET /webhooks/{webhook_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#get-webhook>
    pub async fn get_webhook(&self, webhook_id: WebhookId) -> Result<ApiWebhook, RestError> {
        self.rest
            .request()
            .get(Route::GetWebhook { webhook_id })
            .send()
            .await
    }

    /// Get webhook with token.
    ///
    /// `GET /webhooks/{webhook_id}/{webhook_token}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#get-webhook-with-token>
    pub async fn get_webhook_by_token(
        &self,
        webhook_id: WebhookId,
        webhook_token: &str,
    ) -> Result<ApiWebhook, RestError> {
        self.rest
            .request()
            .get(Route::GetWebhookByToken {
                webhook_id,
                webhook_token,
            })
            .send()
            .await
    }

    /// Modify webhook.
    ///
    /// `PATCH /webhooks/{webhook_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#modify-webhook>
    pub async fn update_webhook(
        &self,
        webhook_id: WebhookId,
        body: RestUpdateWebhookBody,
    ) -> Result<ApiWebhook, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateWebhook { webhook_id })
            .json(&body)
            .send()
            .await
    }

    /// Modify webhook with token.
    ///
    /// `PATCH /webhooks/{webhook_id}/{webhook_token}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#modify-webhook-with-token>
    pub async fn update_webhook_by_token(
        &self,
        webhook_id: WebhookId,
        webhook_token: &str,
        body: RestUpdateWebhookByTokenBody,
    ) -> Result<ApiWebhook, RestError> {
        self.rest
            .request()
            .patch(Route::UpdateWebhookByToken {
                webhook_id,
                webhook_token,
            })
            .json(&body)
            .send()
            .await
    }

    /// Delete webhook.
    ///
    /// `DELETE /webhooks/{webhook_id}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#delete-webhook>
    pub async fn delete_webhook(&self, webhook_id: WebhookId) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteWebhook { webhook_id })
            .send()
            .await
    }

    /// Delete webhook with token.
    ///
    /// `DELETE /webhooks/{webhook_id}/{webhook_token}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#delete-webhook-with-token>
    pub async fn delete_webhook_by_token(
        &self,
        webhook_id: WebhookId,
        webhook_token: &str,
    ) -> Result<(), RestError> {
        self.rest
            .request()
            .delete(Route::DeleteWebhookByToken {
                webhook_id,
                webhook_token,
            })
            .send()
            .await
    }

    /// Get channel webhooks.
    ///
    /// `GET /channels/{channel_id}/webhooks`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#get-channel-webhooks>
    pub async fn list_channel_webhooks(
        &self,
        channel_id: ChannelId,
    ) -> Result<Vec<ApiWebhook>, RestError> {
        self.rest
            .request()
            .get(Route::ListChannelWebhooks { channel_id })
            .send()
            .await
    }

    /// Get guild webhooks.
    ///
    /// `GET /guilds/{guild_id}/webhooks`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#get-guild-webhooks>
    pub async fn get_guild_webhooks(
        &self,
        guild_id: GuildId,
    ) -> Result<Vec<ApiWebhook>, RestError> {
        self.rest
            .request()
            .get(Route::GetGuildWebhooks { guild_id })
            .send()
            .await
    }

    /// Execute a webhook.
    ///
    /// `POST /webhooks/{webhook_id}/{webhook_token}`
    ///
    /// See: <https://docs.discord.com/developers/resources/webhook#execute-webhook>
    pub fn execute_webhook<'a>(
        &'a self,
        webhook_id: WebhookId,
        webhook_token: &'a str,
        body: RestExecuteWebhookBody,
    ) -> PendingRequest<'a, RestExecuteWebhookQuery, ()> {
        PendingRequest::new(
            self.rest
                .request()
                .post(Route::ExecuteWebhook {
                    webhook_id,
                    webhook_token,
                })
                .json(&body),
        )
    }
}
