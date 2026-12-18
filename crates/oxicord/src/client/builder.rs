use std::sync::Arc;

use oxicord_api_types::v10::gateway::GatewayIntents;
use oxicord_gateway::{Gateway, GatewayBuilder};
use oxicord_rest::Rest;

use crate::{Api, Client, ClientError};

/// [`Client`] builder.
pub struct ClientBuilder {
    token: Option<String>,
    intents: Option<GatewayIntents>,
    rest: Option<Arc<Rest>>,
    gateway: Option<Gateway>,
    with_bot_info: bool,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self {
            token: None,
            intents: None,
            rest: None,
            gateway: None,
            with_bot_info: true,
        }
    }
}

impl ClientBuilder {
    /// Creates a builder using the default (unauthenticated) REST transport.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the token for the client, used by the Rest and gateway.
    pub fn with_token(mut self, token: String) -> Self {
        self.token = Some(token);
        self
    }

    /// Sets the gateway intents.
    pub fn with_intents(mut self, intents: GatewayIntents) -> Self {
        self.intents = Some(intents);
        self
    }

    /// Whether to fetch Discord's recommended gateway information during `build`.
    ///
    /// Enabled by default. This applies when the client creates its own gateway.
    pub fn with_bot_info(mut self, with_bot_info: bool) -> Self {
        self.with_bot_info = with_bot_info;
        self
    }

    /// Uses a shared REST transport.
    ///
    /// Pass an `Arc` when the same transport should also be used outside this client.
    pub fn with_rest(mut self, rest: Arc<Rest>) -> Self {
        self.rest = Some(rest);
        self
    }

    /// Gives this client a gateway. This disables gateway info fetching (`with_bot_info`).
    pub fn with_gateway(mut self, gateway: Gateway) -> Self {
        self.gateway = Some(gateway);
        self
    }

    /// Builds the client, fetching recommended settings when it creates the gateway.
    pub async fn build(self) -> Result<Client, ClientError> {
        if self.token.is_none() && (self.rest.is_none() || self.gateway.is_none()) {
            return Err(ClientError::MissingToken);
        }

        let rest = match self.rest {
            Some(rest) => rest,
            None => Arc::new(Rest::new(
                self.token.as_deref().ok_or(ClientError::MissingToken)?,
            )),
        };
        let api = Api::new(Arc::clone(&rest));

        let gateway = if let Some(gateway) = self.gateway {
            gateway
        } else {
            let mut builder = GatewayBuilder::new(
                self.token.ok_or(ClientError::MissingToken)?,
                self.intents.unwrap_or(GatewayIntents::empty()),
            );
            if self.with_bot_info {
                let bot_info = api.get_bot_gateway().await?;
                builder = builder.bot_info(&bot_info);
            }
            builder.build()?
        };

        Ok(Client { rest, gateway, api })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn client_and_api_share_the_supplied_rest_transport() {
        let rest = Arc::new(Rest::without_token());
        let gateway = GatewayBuilder::new("token", GatewayIntents::empty())
            .build()
            .unwrap();
        let client = ClientBuilder::new()
            .with_rest(Arc::clone(&rest))
            .with_gateway(gateway)
            .build()
            .await
            .unwrap();

        assert!(Arc::ptr_eq(&client.rest, &rest));
        assert!(Arc::ptr_eq(&client.api.rest, &rest));
    }

    #[tokio::test]
    async fn build_returns_an_error_when_a_token_is_required_but_missing() {
        let result = ClientBuilder::new().build().await;

        assert!(matches!(result, Err(ClientError::MissingToken)));
    }

    #[tokio::test]
    async fn build_skips_gateway_info_fetch_when_disabled() {
        let client = ClientBuilder::new()
            .with_token("token".to_owned())
            .with_rest(Arc::new(Rest::without_token()))
            .with_bot_info(false)
            .build()
            .await
            .unwrap();

        assert_eq!(client.gateway.shards().len(), 1);
    }
}
