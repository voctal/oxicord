use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::time::{self, Instant, Interval, MissedTickBehavior};

/// The heartbeat for one voice connection.
///
/// See <https://docs.discord.com/developers/topics/voice-connections#heartbeating>
pub(crate) struct Heartbeat {
    interval: Option<Interval>,
    sent_at: Option<Instant>,
    acked: bool,
    nonce: Option<u64>,
}

impl Heartbeat {
    pub(crate) fn new() -> Self {
        Self {
            interval: None,
            sent_at: None,
            acked: true,
            nonce: None,
        }
    }

    /// Schedules the heartbeats.
    pub(crate) fn start(&mut self, period: Duration) {
        let period = period.max(Duration::from_millis(1));
        let first = Instant::now() + period;

        let mut interval = time::interval_at(first, period);
        interval.set_missed_tick_behavior(MissedTickBehavior::Delay);

        self.interval = Some(interval);
        self.sent_at = None;
        self.acked = true;
        self.nonce = None;
    }

    pub(crate) fn stop(&mut self) {
        self.interval = None;
    }

    /// Resolves when a heartbeat is due, never if none is scheduled.
    pub(crate) async fn tick(&mut self) {
        match self.interval.as_mut() {
            Some(interval) => {
                interval.tick().await;
            }
            None => std::future::pending().await,
        }
    }

    /// Marks a heartbeat as sent and returns the nonce to send with it.
    pub(crate) fn sent(&mut self) -> u64 {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        self.sent_at = Some(Instant::now());
        self.acked = false;
        self.nonce = Some(nonce);
        nonce
    }

    /// Marks the last heartbeat as acknowledged if `nonce` matches the one sent.
    pub(crate) fn ack(&mut self, nonce: u64) -> Option<Duration> {
        if self.nonce != Some(nonce) {
            return None;
        }
        self.acked = true;
        self.sent_at.map(|sent_at| sent_at.elapsed())
    }

    /// Whether the last heartbeat was acknowledged. When it wasn't by the
    /// time the next one is due, the connection is a zombie connection.
    pub(crate) fn is_acked(&self) -> bool {
        self.acked
    }
}
