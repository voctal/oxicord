use std::sync::Arc;

use oxicord_gateway::Gateway;
use oxicord_rest::Rest;

use crate::Api;

/// A Discord client.
pub struct Client {
    /// The REST transport used by this client and its [`Api`].
    pub rest: Arc<Rest>,
    /// The optional gateway.
    pub gateway: Option<Gateway>,
    /// Convenience methods for Discord API routes.
    pub api: Api,
}

/// [`Client`] builder.
#[derive(Default)]
pub struct ClientBuilder {
    rest: Option<Arc<Rest>>,
    gateway: Option<Gateway>,
}

impl ClientBuilder {
    /// Creates a builder using the default (unauthenticated) REST transport.
    pub fn new() -> Self {
        Self::default()
    }

    /// Uses a shared REST transport.
    ///
    /// Pass an `Arc` when the same transport should also be used outside this client.
    pub fn with_rest(mut self, rest: Arc<Rest>) -> Self {
        self.rest = Some(rest);
        self
    }

    /// Gives this client a gateway.
    ///
    /// The gateway can then used with [`Client::gateway`], or taken back out
    /// of the client when it needs to be used independently.
    pub fn with_gateway(mut self, gateway: Gateway) -> Self {
        self.gateway = Some(gateway);
        self
    }

    /// Builds the client.
    pub fn build(self) -> Client {
        let rest = self.rest.unwrap_or_else(|| Arc::new(Rest::without_token()));
        let api = Api::new(Arc::clone(&rest));

        Client {
            rest,
            gateway: self.gateway,
            api,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_and_api_share_the_supplied_rest_transport() {
        let rest = Arc::new(Rest::without_token());
        let client = ClientBuilder::new().with_rest(Arc::clone(&rest)).build();

        assert!(Arc::ptr_eq(&client.rest, &rest));
        assert!(Arc::ptr_eq(&client.api.rest, &rest));
    }
}
