use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use rscord_api_types::v10::gateway::ApiGatewaySessionStartLimit;
use tokio::time::{Instant, sleep_until};

use super::{IDENTIFY_INTERVAL, IdentifyQueue, IdentifyRequest};
use crate::{BoxError, BoxFuture};

type Bucket = Arc<tokio::sync::Mutex<Instant>>;

/// How long a session start limit lasts.
const SESSION_START_LIMIT_WINDOW: Duration = Duration::from_secs(24 * 60 * 60);

/// The number of identifies left until a reset.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SessionStartLimit {
    total: u32,
    remaining: u32,
    resets_at: Instant,
}

impl SessionStartLimit {
    /// `limit` must be recent, its reset is relative to now.
    pub(crate) fn new(limit: &ApiGatewaySessionStartLimit) -> Self {
        Self {
            total: limit.total,
            remaining: limit.remaining,
            resets_at: Instant::now() + Duration::from_millis(limit.reset_after),
        }
    }

    /// Uses one identify, or returns when to try again if there is none left.
    fn take(&mut self) -> Result<(), Instant> {
        let now = Instant::now();
        if now >= self.resets_at {
            self.remaining = self.total;
            self.resets_at = now + SESSION_START_LIMIT_WINDOW;
        }
        self.remaining = self.remaining.checked_sub(1).ok_or(self.resets_at)?;
        Ok(())
    }
}

/// An [`IdentifyQueue`] that only coordinates the shards of the current process.
///
/// Shards of the same bucket identify in the order they asked for it.
#[derive(Debug, Clone)]
pub struct InMemoryIdentifyQueue {
    interval: Duration,
    buckets: Arc<Mutex<HashMap<u32, Bucket>>>,
    limit: Option<Arc<Mutex<SessionStartLimit>>>,
}

impl InMemoryIdentifyQueue {
    pub fn new() -> Self {
        Self::with_interval(IDENTIFY_INTERVAL)
    }

    fn with_interval(interval: Duration) -> Self {
        Self {
            interval,
            buckets: Arc::default(),
            limit: None,
        }
    }

    pub(crate) fn limited(limit: Option<SessionStartLimit>) -> Self {
        Self {
            limit: limit.map(|limit| Arc::new(Mutex::new(limit))),
            ..Self::new()
        }
    }

    /// Also respects the number of identifies allowed per day, from a recent `GET /gateway/bot`.
    ///
    /// Once there is none left, the shards wait for the reset. Only the identifies of this queue
    /// and its clones are counted.
    ///
    /// The queue made by [`GatewayBuilder::bot_info`](crate::GatewayBuilder::bot_info) already
    /// does it, this is for a queue you create yourself.
    pub fn session_start_limit(mut self, limit: &ApiGatewaySessionStartLimit) -> Self {
        self.limit = Some(Arc::new(Mutex::new(SessionStartLimit::new(limit))));
        self
    }

    fn bucket(&self, key: u32) -> Bucket {
        let mut buckets = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        Arc::clone(
            buckets
                .entry(key)
                .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(Instant::now()))),
        )
    }
}

impl Default for InMemoryIdentifyQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl IdentifyQueue for InMemoryIdentifyQueue {
    fn acquire(&self, request: IdentifyRequest) -> BoxFuture<'static, Result<(), BoxError>> {
        let bucket = self.bucket(request.bucket());
        let interval = self.interval;
        let limit = self.limit.clone();

        Box::pin(async move {
            // The guard is held while sleeping so waiters are served in order,
            // and the next slot is only booked once this one is granted.
            let mut next_slot = bucket.lock().await;
            sleep_until(*next_slot).await;
            if let Some(limit) = limit {
                wait_session_start(&limit, request).await;
            }
            *next_slot = Instant::now() + interval;

            Ok(())
        })
    }
}

/// Waits for the reset of the session start limit if it is reached, then uses one identify.
async fn wait_session_start(limit: &Mutex<SessionStartLimit>, request: IdentifyRequest) {
    loop {
        let result = limit.lock().unwrap_or_else(|e| e.into_inner()).take();
        let Err(resets_at) = result else {
            return;
        };
        tracing::warn!(
            shard = %request.shard(),
            wait = ?resets_at.saturating_duration_since(Instant::now()),
            "no identify left for today, waiting for the session start limit to reset",
        );
        sleep_until(resets_at).await;
    }
}

#[cfg(test)]
mod tests {
    use tokio::time::{advance, timeout};

    use super::*;
    use crate::ShardId;

    fn request(number: u32, total: u32, max_concurrency: u32) -> IdentifyRequest {
        IdentifyRequest::new(ShardId::new(number, total), max_concurrency)
    }

    #[tokio::test(start_paused = true)]
    async fn spaces_identifies_of_a_bucket() {
        let queue = InMemoryIdentifyQueue::new();

        queue.acquire(request(0, 2, 1)).await.unwrap();

        let mut second = queue.acquire(request(1, 2, 1));
        assert!(timeout(Duration::from_secs(4), &mut second).await.is_err());
        advance(Duration::from_secs(2)).await;
        timeout(Duration::from_millis(10), second)
            .await
            .expect("granted once 5 seconds elapsed")
            .unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn buckets_are_independent() {
        let queue = InMemoryIdentifyQueue::new();

        queue.acquire(request(0, 2, 2)).await.unwrap();
        timeout(Duration::from_millis(10), queue.acquire(request(1, 2, 2)))
            .await
            .expect("another bucket does not wait")
            .unwrap();
    }

    fn limit(total: u32, remaining: u32, reset_after: Duration) -> ApiGatewaySessionStartLimit {
        ApiGatewaySessionStartLimit {
            total,
            remaining,
            reset_after: reset_after.as_millis() as u64,
            max_concurrency: 16,
        }
    }

    #[tokio::test(start_paused = true)]
    async fn waits_for_the_session_start_limit_to_reset() {
        const HOUR: Duration = Duration::from_secs(60 * 60);
        let started = Instant::now();
        // Different buckets, so only the session start limit makes them wait.
        let queue = InMemoryIdentifyQueue::new().session_start_limit(&limit(2, 1, HOUR));

        queue.acquire(request(0, 16, 16)).await.unwrap();
        assert_eq!(started.elapsed(), Duration::ZERO);

        // A shard that stops waiting doesn't use an identify.
        let abandoned = queue.acquire(request(1, 16, 16));
        assert!(timeout(HOUR / 2, abandoned).await.is_err());

        for shard in 2..4 {
            queue.acquire(request(shard, 16, 16)).await.unwrap();
            assert_eq!(started.elapsed().as_secs(), HOUR.as_secs());
        }

        // The next window lasts a day.
        queue.acquire(request(4, 16, 16)).await.unwrap();
        assert_eq!(started.elapsed().as_secs(), 25 * HOUR.as_secs());
    }

    #[tokio::test(start_paused = true)]
    async fn abandoned_requests_keep_their_slot_free() {
        let queue = InMemoryIdentifyQueue::new();

        queue.acquire(request(0, 3, 1)).await.unwrap();

        let abandoned = queue.acquire(request(1, 3, 1));
        assert!(timeout(Duration::from_secs(1), abandoned).await.is_err());

        advance(Duration::from_secs(4)).await;
        timeout(Duration::from_millis(10), queue.acquire(request(2, 3, 1)))
            .await
            .expect("the dropped request did not consume the slot")
            .unwrap();
    }
}
