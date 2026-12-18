use std::sync::Arc;

use oxicord_gateway::{Gateway, GatewayError};
use oxicord_rest::{Rest, RestError};

use crate::Api;

pub(crate) mod builder;

/// Errors returned while building or starting a [`Client`].
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    /// A token is required when the REST transport or gateway must be created.
    #[error("a token is required to build the REST transport and gateway")]
    MissingToken,
    /// Fetching Discord gateway information failed.
    #[error(transparent)]
    Rest(#[from] RestError),
    /// The gateway could not be started.
    #[error(transparent)]
    Gateway(#[from] GatewayError),
}

/// A Discord client.
pub struct Client {
    /// The REST transport used by this client and its [`Api`].
    pub rest: Arc<Rest>,
    /// The gateway.
    pub gateway: Gateway,
    /// Convenience methods for Discord API routes.
    pub api: Api,
}

impl Client {
    /// Starts the prepared gateway shard tasks.
    pub fn start(&mut self) -> Result<(), ClientError> {
        self.gateway.start()?;
        Ok(())
    }
}
