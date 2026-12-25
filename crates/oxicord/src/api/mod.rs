use std::sync::Arc;

use oxicord_cache::{Cache, CacheBackend, CacheModels, DefaultCacheModels, InMemoryBackend};
use oxicord_rest::Rest;
use thiserror::Error;

mod application;
mod channel;
mod emoji;
mod entitlement;
mod gateway;
mod guild;
mod interactions;
mod invite;
mod poll;
mod request;
mod sticker;
mod user;
mod webhook;

pub use request::{Handle, Noop, PendingRequest, ResponseHandler};

/// Lightweight API methods wrapper.
///
/// Cloning an `Api` is cheap.
pub struct Api<B = InMemoryBackend<DefaultCacheModels>, M = DefaultCacheModels>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    pub(crate) rest: Arc<Rest>,
    pub(crate) cache: Arc<Cache<B, M>>,
}

/// An error returned by an API request or its cache update.
#[derive(Debug, Error)]
pub enum ApiError<E: std::error::Error + Send + Sync + 'static> {
    /// The REST request failed.
    #[error(transparent)]
    Rest(#[from] oxicord_rest::RestError),
    /// The configured cache failed to apply the result.
    #[error("failed to update the cache: {0}")]
    Cache(#[source] E),
}

impl<B, M> Clone for Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    fn clone(&self) -> Self {
        Self {
            rest: Arc::clone(&self.rest),
            cache: Arc::clone(&self.cache),
        }
    }
}

impl<B, M> Api<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Creates an API wrapper with the given cache.
    pub fn with_cache(rest: Arc<Rest>, cache: Arc<Cache<B, M>>) -> Self {
        Self { rest, cache }
    }

    /// Returns the rest.
    pub fn rest(&self) -> &Arc<Rest> {
        &self.rest
    }

    /// Returns the cache.
    pub fn cache(&self) -> &Arc<Cache<B, M>> {
        &self.cache
    }
}

impl From<ApiError<!>> for oxicord_rest::RestError {
    fn from(error: ApiError<!>) -> Self {
        match error {
            ApiError::Rest(rest) => rest,
            ApiError::Cache(never) => match never {},
        }
    }
}
