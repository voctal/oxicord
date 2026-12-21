<div align="center">
    <img src="https://github.com/voctal/oxicord/raw/HEAD/crates/oxicord/docs/images/ferris.png" width="152" alt="Ferris">
    <h1>oxicord_cache</h1>
    <p>
        <a href="https://voctal.dev/discord"><img src="https://img.shields.io/discord/1336303640725553213?color=5865F2&logo=discord&logoColor=white" alt="Discord server" /></a>
        <a href="https://github.com/voctal/oxicord/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/voctal/oxicord?logo=github&logoColor=ffffff" /></a>
    </p>
</div>

## About

Cache structures for Oxicord. It provides a generic `Cache<B, M>` struct with
a `CacheBackend`. `InMemoryCache` is the default backend, but a `NoCache` backend is also available.

The cache can be customized with your own models, so you keep only the properties you need.
You can also configure a per-resource policy with TTL, filters, max capacity, etc.

### In-memory cache

```rust
use oxicord_api_types::v10::{
    channel::{ApiChannel, ApiMessage},
    guild::ApiGuild,
    user::ApiUser,
};
use oxicord_cache::{CacheModel, CacheModels, InMemoryCache};
use oxicord_snowflake::GuildId;
use std::sync::Arc;

// Defining your cached model with only the properties you need:

struct CachedGuild {
    id: GuildId,
    name: String,
}

impl CacheModel for CachedGuild {
    type Id = GuildId;

    fn id(&self) -> Self::Id {
        self.id
    }
}

impl From<ApiGuild> for CachedGuild {
    fn from(guild: ApiGuild) -> Self {
        Self {
            id: guild.id,
            name: guild.name,
        }
    }
}

// "Models" contains your cached models types

struct Models;

impl CacheModels for Models {
    type Guild = CachedGuild; // Your custom type
    type Channel = ApiChannel; // Default type from oxicord_api_types
    type User = ApiUser; // Default type from oxicord_api_types
    type Message = ApiMessage; // Default type from oxicord_api_types
}

async fn example(
  cache: InMemoryCache<Models>
) -> Result<Option<Arc<CachedGuild>>, !> {
    let guild: ApiGuild = unimplemented!();
    let id = guild.id;

    cache.guilds().insert(guild).await?; // Insert it
    cache.guilds().get(id).await // Get it
}
```

### No cache

The no-cache backend is available if you dont need a cache but need
to use the other structures of Oxicord that requires a Cache.
It does not store anything.

```rust
use oxicord_cache::NoCache;

let cache: NoCache = NoCache::new();
```

## Config

You can configure per-resource settings with `CacheConfig` and `ResourcePolicy`.
By default, the TTL is infinite.

Each resource policy can be independently enabled/disabled and can provide a
predicate over the configured cached model. Inserts that fail the predicate
remove any existing entry with the same ID, keeping cache membership consistent
with the filter.

```rust
use std::time::Duration;
use oxicord_cache::{CacheConfig, InMemoryCache, ResourcePolicy};

let config = CacheConfig::new()
    .with_guilds(
        ResourcePolicy::new()
            .with_ttl(Duration::from_secs(60 * 60))
            .with_capacity(10_000),
    )
    .with_channels(
        ResourcePolicy::new()
            .with_ttl(Duration::from_secs(15 * 60))
            .with_capacity(100_000),
    )
    .with_messages(
        ResourcePolicy::new()
            .with_ttl(Duration::from_secs(5 * 60))
            .with_per_channel_capacity(100),
    );
let cache: InMemoryCache = InMemoryCache::with_config(config);
```

## Gateway

Enable the crate's `gateway` feature to use `Cache::apply_gateway_dispatch(&dispatch).await`.
Partial events are intentionally not applied as full replacements.
Unsupported events return `false`.

## Mutations

Use `Cache::batch()` and `Cache::commit()` to submit ordered mutations together.
The commit outcome contains one typed previous-value result per mutation. The
in-memory backend applies mutations in order but does not make a whole batch
transactional.

## TODO

- [ ] Define precedence for late REST responses versus newer gateway updates.
- [ ] Define merge behavior for partial gateway updates before handling them;
      full-model inserts replace the existing value.
- [ ] Add keep predicates only if a concrete cache use case requires them.
- [ ] Add a cache-side `UpdateMode` only if a supported operation needs
      alternate conflict behavior.
- [ ] Add tracing, memory measurements, and shared backend
      conformance/property tests.
- [ ] Add cache models and collection views for roles, members, voice states,
      and other Discord resources.
- [ ] Consider user reference tracking/GC if a concrete retention policy needs
      it.
- [ ] Document each added resource's update sources, required intents, and
      default cache policy.
- Redis backend?
- Document:
    - sweep_expired needs to be called periodically
    - `with_capacity` uses FIFO insertion order (replacing a value gives it a new insertion position)
    - The TTL starts when a value is inserted or replaced; reads do not refresh it,
      so this is TTL rather than time-to-idle. Reads and channel-index queries remove
      expired values lazily
    - TTL: Expiration is checked on reads and index queries.
