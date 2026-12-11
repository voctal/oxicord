use std::time::Duration;

use tokio::time::Instant;

/// Commands a connection may send per period.
///
/// See <https://docs.discord.com/developers/events/gateway#rate-limiting>
const LIMIT: u32 = 120;
/// See <https://docs.discord.com/developers/events/gateway#rate-limiting>
const PERIOD: Duration = Duration::from_secs(60);

/// Limits the commands sent on a single connection, which is also why it is
/// not shared: the limit is reset by reconnecting.
///
/// Heartbeats, identifies and resumes are counted but never delayed, a part
/// of the limit is kept for them.
pub(crate) struct CommandRatelimiter {
    window_end: Instant,
    used: u32,
    allowed: u32,
}

impl CommandRatelimiter {
    pub(crate) fn new(heartbeat_interval: Duration) -> Self {
        let heartbeats = PERIOD
            .as_millis()
            .div_ceil(heartbeat_interval.as_millis().max(1));
        // The identify and a heartbeat requested by the gateway come on top.
        let reserved = u32::try_from(heartbeats).unwrap_or(LIMIT).saturating_add(2);

        Self {
            window_end: Instant::now(),
            used: 0,
            allowed: LIMIT.saturating_sub(reserved).max(1),
        }
    }

    /// When a command can be sent, or `None` if it can be sent right now.
    pub(crate) fn ready_at(&self) -> Option<Instant> {
        (Instant::now() < self.window_end && self.used >= self.allowed).then_some(self.window_end)
    }

    /// Counts a sent payload.
    pub(crate) fn record(&mut self) {
        let now = Instant::now();
        if now >= self.window_end {
            self.window_end = now + PERIOD;
            self.used = 0;
        }
        self.used += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn blocks_when_the_window_is_full_then_resets() {
        let mut limiter = CommandRatelimiter::new(Duration::from_secs(41));
        let allowed = limiter.allowed;
        assert!(allowed < LIMIT);

        for _ in 0..allowed {
            assert!(limiter.ready_at().is_none());
            limiter.record();
        }

        assert!(limiter.ready_at().is_some());
        tokio::time::advance(PERIOD + Duration::from_millis(1)).await;
        assert!(limiter.ready_at().is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn internal_payloads_are_never_blocked_but_counted() {
        let mut limiter = CommandRatelimiter::new(Duration::from_secs(41));
        for _ in 0..LIMIT {
            limiter.record();
        }
        assert!(limiter.ready_at().is_some());
    }
}
