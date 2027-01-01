use std::{fmt, time::Duration};

use crate::{BoxError, BoxFuture, ShardId};

mod in_memory;

pub use in_memory::InMemoryIdentifyQueue;
pub(crate) use in_memory::SessionStartLimit;

/// Time between two identifies of the same bucket.
const IDENTIFY_INTERVAL: Duration = Duration::from_secs(5);

/// A request to send an `Identify`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct IdentifyRequest {
    shard: ShardId,
    bucket: u32,
}

impl IdentifyRequest {
    pub(crate) fn new(shard: ShardId, max_concurrency: u32) -> Self {
        Self {
            shard,
            bucket: shard.bucket(max_concurrency),
        }
    }

    pub fn shard(&self) -> ShardId {
        self.shard
    }

    /// The rate limit key, `shard_id % max_concurrency`.
    ///
    /// Only one identify per bucket is allowed every 5 seconds.
    pub fn bucket(&self) -> u32 {
        self.bucket
    }
}

/// Controls when shards are allowed to identify.
///
/// Discord allows `max_concurrency` identifies every 5 seconds, tracked per
/// [bucket](IdentifyRequest::bucket). Implement this trait to share that limit
/// between several processes, for example with a Redis lock per bucket.
///
/// Discord also limits the identifies per day (1000 for most bots), and resets the token of a bot
/// that goes over it. A queue shared between processes should count them together, see
/// [`InMemoryIdentifyQueue::session_start_limit`] for what the default queue does.
///
/// See <https://docs.discord.com/developers/events/gateway#identifying>
///
/// ```
/// # use std::time::Duration;
/// # use rscord_gateway::{BoxError, BoxFuture, IdentifyQueue, IdentifyRequest};
///
/// #[derive(Debug)]
/// struct NoQueue;
///
/// impl IdentifyQueue for NoQueue {
///     fn acquire(&self, _request: IdentifyRequest) -> BoxFuture<'static, Result<(), BoxError>> {
///         Box::pin(async { Ok(()) })
///     }
/// }
/// ```
pub trait IdentifyQueue: fmt::Debug + Send + Sync + 'static {
    /// Waits for the turn of a shard to identify.
    ///
    /// The returned future is dropped if the shard stops waiting, which must
    /// give its place back without consuming the 5 seconds slot.
    fn acquire(&self, request: IdentifyRequest) -> BoxFuture<'static, Result<(), BoxError>>;
}
