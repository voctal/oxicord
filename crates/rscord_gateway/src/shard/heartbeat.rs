use std::time::Duration;

use tokio::time::{self, Instant, Interval, MissedTickBehavior};

/// The heartbeat for one shard.
///
/// See <https://docs.discord.com/developers/events/gateway#sending-heartbeats>
pub(crate) struct Heartbeat {
    interval: Option<Interval>,
    sent_at: Option<Instant>,
    acked: bool,
}

impl Heartbeat {
    pub(crate) fn new() -> Self {
        Self {
            interval: None,
            sent_at: None,
            acked: true,
        }
    }

    /// Schedules the heartbeats.
    ///
    /// The first one is delayed by `heartbeat_interval * rand(0..1)` as
    /// requested by Discord: <https://docs.discord.com/developers/events/gateway#heartbeat-interval>.
    pub(crate) fn start(&mut self, period: Duration) {
        let period = period.max(Duration::from_millis(1));
        let first = Instant::now() + period.mul_f64(fastrand::f64());

        let mut interval = time::interval_at(first, period);
        interval.set_missed_tick_behavior(MissedTickBehavior::Delay);

        self.interval = Some(interval);
        self.sent_at = None;
        self.acked = true;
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

    pub(crate) fn sent(&mut self) {
        self.sent_at = Some(Instant::now());
        self.acked = false;
    }

    /// Marks the last heartbeat as acknowledged until the next tick.
    pub(crate) fn ack(&mut self) -> Option<Duration> {
        self.acked = true;
        self.sent_at.map(|sent_at| sent_at.elapsed())
    }

    /// Whether the last heartbeat was acknowledged. When it wasn't by the
    /// time the next one is due, the connection is a zombie connection.
    pub(crate) fn is_acked(&self) -> bool {
        self.acked
    }
}
