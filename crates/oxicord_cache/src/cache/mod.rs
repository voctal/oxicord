use std::marker::PhantomData;

use crate::{
    CacheBackend, CacheBatch, CacheConfig, CacheModels, CacheStats, CommitOutcome,
    DefaultCacheModels, InMemoryBackend, NoCacheBackend,
};

mod views;

pub use views::*;

/// A cache.
pub struct Cache<B, M: CacheModels = DefaultCacheModels> {
    backend: B,
    config: CacheConfig<M>,
    models: PhantomData<fn() -> M>,
}

impl<B, M> Cache<B, M>
where
    M: CacheModels,
    B: CacheBackend<M>,
{
    /// Creates a cache with the given backend.
    ///
    /// Use [`Cache::with_backend_and_config`] to specify the config.
    pub fn with_backend(backend: B) -> Self {
        Self::with_backend_and_config(backend, CacheConfig::default())
    }

    /// Creates a cache with the given backend and configuration.
    pub fn with_backend_and_config(backend: B, config: CacheConfig<M>) -> Self {
        Self {
            backend,
            config,
            models: PhantomData,
        }
    }

    /// Returns this cache's configuration.
    pub fn config(&self) -> &CacheConfig<M> {
        &self.config
    }

    /// Returns a view of the cached guilds.
    pub fn guilds(&self) -> Guilds<'_, B, M> {
        Guilds {
            backend: &self.backend,
            config: &self.config,
            models: PhantomData,
        }
    }

    /// Returns a view of the cached channels.
    pub fn channels(&self) -> Channels<'_, B, M> {
        Channels {
            backend: &self.backend,
            config: &self.config,
            models: PhantomData,
        }
    }

    /// Returns a view of the cached users.
    pub fn users(&self) -> Users<'_, B, M> {
        Users {
            backend: &self.backend,
            config: &self.config,
            models: PhantomData,
        }
    }

    /// Returns a view of the cached messages.
    pub fn messages(&self) -> Messages<'_, B, M> {
        Messages {
            backend: &self.backend,
            config: &self.config,
            models: PhantomData,
        }
    }

    /// Creates an empty mutation batch for this cache's models.
    #[inline]
    pub fn batch(&self) -> CacheBatch<M> {
        CacheBatch::new()
    }

    /// Commits a batch to the backend.
    pub async fn commit(&self, mut batch: CacheBatch<M>) -> Result<CommitOutcome<M>, B::Error> {
        batch.apply_config(&self.config);
        self.backend.commit(batch).await
    }

    /// Removes up to `limit` expired resources from the backend.
    pub async fn sweep_expired(&self, limit: usize) -> Result<usize, B::Error> {
        self.backend.sweep_expired(limit).await
    }

    /// Returns a point-in-time backend statistics snapshot, if supported by the backend.
    pub async fn stats(&self) -> Result<Option<CacheStats>, B::Error> {
        self.backend.stats().await
    }

    /// Clears cached guilds and their channels for a non-resumable gateway shard.
    ///
    /// Returns `None` when the backend does not support shard tracking.
    pub async fn invalidate_shard(&self, shard: u32) -> Result<Option<usize>, B::Error> {
        self.backend.invalidate_shard(shard).await
    }
}

impl<M: CacheModels> Cache<InMemoryBackend<M>, M> {
    /// Creates a cache using the in-memory backend.
    pub fn new() -> Self {
        Self::with_backend(InMemoryBackend::new())
    }

    /// Creates an in-memory cache with the given configuration.
    pub fn with_config(config: CacheConfig<M>) -> Self {
        Self::with_backend_and_config(InMemoryBackend::new(), config)
    }
}

impl<M: CacheModels> Default for Cache<InMemoryBackend<M>, M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: CacheModels> Cache<NoCacheBackend, M> {
    /// Creates a cache using the no-cache backend.
    pub fn new() -> Self {
        Self::with_backend(NoCacheBackend)
    }

    /// Creates a no-cache cache with the given configuration.
    pub fn with_config(config: CacheConfig<M>) -> Self {
        Self::with_backend_and_config(NoCacheBackend, config)
    }
}

impl<M: CacheModels> Default for Cache<NoCacheBackend, M> {
    fn default() -> Self {
        Self::new()
    }
}
