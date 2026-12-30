#![doc = include_str!("../README.md")]

mod backend;
mod cache;
mod config;
#[cfg(feature = "gateway")]
mod gateway;
mod models;
mod mutations;
mod stats;

pub use backend::{CacheBackend, InMemoryBackend, InMemoryCache, NoCache, NoCacheBackend};
pub use cache::{Cache, Channels, Guilds, Messages, Users};
pub use config::{CacheConfig, ResourcePolicy};
#[cfg(feature = "gateway")]
pub use gateway::GatewayApplyError;
pub use models::{CacheModel, CacheModels, DefaultCacheModels};
pub use mutations::{CacheBatch, CacheMutation, CommitOutcome, GuildAvailability, MutationOutcome};
pub use stats::CacheStats;
