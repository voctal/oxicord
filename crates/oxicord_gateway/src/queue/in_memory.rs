use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::time::{Instant, sleep_until};

use super::{IdentifyQueue, IdentifyRequest, IDENTIFY_INTERVAL};
use crate::{BoxError, BoxFuture};

type Bucket = Arc<tokio::sync::Mutex<Instant>>;

/// An [`IdentifyQueue`] that only coordinates the shards of the current process.
///
/// Shards of the same bucket identify in the order they asked for it.
#[derive(Debug, Clone)]
pub struct InMemoryIdentifyQueue {
    interval: Duration,
    buckets: Arc<Mutex<HashMap<u32, Bucket>>>,
}

impl InMemoryIdentifyQueue {
    pub fn new() -> Self {
        Self::with_interval(IDENTIFY_INTERVAL)
    }

    fn with_interval(interval: Duration) -> Self {
        Self {
            interval,
            buckets: Arc::default(),
        }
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

        Box::pin(async move {
            // The guard is held while sleeping so waiters are served in order,
            // and the next slot is only booked once this one is granted.
            let mut next_slot = bucket.lock().await;
            sleep_until(*next_slot).await;
            *next_slot = Instant::now() + interval;

            Ok(())
        })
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
