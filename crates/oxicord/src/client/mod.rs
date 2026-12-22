use std::sync::Arc;

use oxicord_cache::{Cache, CacheBackend, CacheModels, DefaultCacheModels, InMemoryBackend};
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
pub struct Client<B = InMemoryBackend<DefaultCacheModels>, M = DefaultCacheModels>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// The REST transport used by this client and its [`Api`].
    pub rest: Arc<Rest>,
    /// The gateway.
    pub gateway: Gateway,
    /// The cache.
    pub cache: Arc<Cache<B, M>>,
    /// Convenience methods for Discord API routes.
    pub api: Api<B, M>,
}

impl<B, M> Client<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Starts the prepared gateway shard tasks.
    pub fn start(&mut self) -> Result<(), ClientError> {
        self.gateway.start()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Client;

    #[test]
    fn default_client_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Client>();
    }
}
