//! A single gateway connection.

mod heartbeat;
mod protocol;
mod ratelimit;
pub mod sender;
pub mod shard_id;
mod state;

use std::{collections::VecDeque, sync::Arc, time::Duration};

use rscord_api_types::v10::gateway::{
    GatewayCloseCode, GatewayCommand, GatewayHeartbeat, GatewayIdentify,
};
use tokio::{
    sync::mpsc,
    time::{Instant, sleep, sleep_until, timeout},
};

pub use self::state::{CloseMode, ShardHandle, ShardState};
use self::{ratelimit::CommandRatelimiter, state::ShardInfo};
use crate::{
    BoxError, BoxFuture, GatewayConfig, GatewayError, RawGatewayEvent, Session, ShardId,
    ShardSender,
    connection::{Connection, Received},
};
use heartbeat::Heartbeat;

/// Close code that keeps the session valid, 1000 and 1001 invalidate it.
const RESUMABLE_CLOSE: u16 = 4000;
const NORMAL_CLOSE: u16 = 1000;

const HELLO_TIMEOUT: Duration = Duration::from_secs(20);
const STORE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_BACKOFF_SECS: u64 = 30;

/// What wakes a shard up.
enum Input {
    Received(Option<Result<Received, GatewayError>>),
    HeartbeatDue,
    IdentifyGranted(Result<(), BoxError>),
    Command(String),
    RatelimitOpen,
    HelloTimeout,
}

/// A connection to the gateway, with its session.
///
/// A shard doesn't run anything by itself: it is driven by [`Shard::next_event`],
/// which also takes care of heartbeating, reconnecting and resuming.
/// [`Gateway`](crate::Gateway) runs many shards on their own tasks, use it unless
/// you want to drive the shards yourself.
///
/// Don't let a shard wait for long between two calls: while it isn't polled, it
/// doesn't heartbeat, and Discord drops the connection.
pub struct Shard {
    id: ShardId,
    config: Arc<GatewayConfig>,
    info: Arc<ShardInfo>,
    state: ShardState,

    session: Option<Session>,
    /// The last sequence saved in the session store.
    last_sequence: Option<u64>,
    /// Whether the session store was asked for a session.
    restored: bool,

    connection: Option<Connection>,
    buffer: Vec<u8>,
    heartbeat: Heartbeat,
    ratelimiter: CommandRatelimiter,

    commands_tx: ShardSender,
    commands_rx: mpsc::Receiver<String>,
    identify: Option<BoxFuture<'static, Result<(), BoxError>>>,
    hello_deadline: Option<Instant>,

    events: VecDeque<RawGatewayEvent>,
    attempts: u32,
    extra_delay: Option<Duration>,
    fatal: Option<GatewayCloseCode>,
}

impl Shard {
    /// Create a new shard.
    pub fn new(id: ShardId, config: Arc<GatewayConfig>) -> Self {
        let (handle, commands_rx) = ShardHandle::channel(id, config.command_buffer);
        Self::from_handle(config, handle, commands_rx)
    }

    pub(crate) fn from_handle(
        config: Arc<GatewayConfig>,
        handle: ShardHandle,
        commands_rx: mpsc::Receiver<String>,
    ) -> Self {
        let ShardHandle { id, info, sender } = handle;

        Self {
            id,
            config,
            info,
            state: ShardState::Disconnected,
            session: None,
            last_sequence: None,
            restored: false,
            connection: None,
            buffer: Vec::with_capacity(16 * 1024),
            heartbeat: Heartbeat::new(),
            ratelimiter: CommandRatelimiter::new(Duration::from_secs(41)),
            commands_tx: sender,
            commands_rx,
            identify: None,
            hello_deadline: None,
            events: VecDeque::new(),
            attempts: 0,
            extra_delay: None,
            fatal: None,
        }
    }

    /// Get the shard id.
    pub fn id(&self) -> ShardId {
        self.id
    }

    /// Get the shard state.
    pub fn state(&self) -> ShardState {
        self.state
    }

    /// The current session, if there is one.
    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// Get a clone of the shard sender.
    pub fn sender(&self) -> ShardSender {
        self.commands_tx.clone()
    }

    /// Get an handle to this shard.
    pub fn handle(&self) -> ShardHandle {
        ShardHandle::new(self.id, Arc::clone(&self.info), self.sender())
    }

    /// Waits for the next event, connecting, reconnecting and resuming as needed.
    ///
    /// An `Err` that isn't [fatal](GatewayError::is_fatal) is only informative, the
    /// shard recovers when called again.
    pub async fn next_event(&mut self) -> Result<RawGatewayEvent, GatewayError> {
        loop {
            if let Some(event) = self.events.pop_front() {
                return Ok(event);
            }

            match self.state {
                ShardState::Closed => return Err(GatewayError::Closed),
                ShardState::Fatal => {
                    return Err(GatewayError::Fatal {
                        code: self.fatal.unwrap_or(GatewayCloseCode::UnknownError),
                    });
                }
                _ => {}
            }

            if self.connection.is_some() {
                self.step().await?;
            } else {
                self.connect().await?;
            }
        }
    }

    /// Closes the connection, the shard can't be used anymore after calling this method.
    pub async fn close(&mut self, mode: CloseMode) {
        match mode {
            CloseMode::Resumable => {
                self.persist_session().await;
                if let Some(mut conn) = self.connection.take() {
                    conn.close(RESUMABLE_CLOSE).await;
                }
            }
            CloseMode::Invalidate => {
                if let Some(mut conn) = self.connection.take() {
                    conn.close(NORMAL_CLOSE).await;
                }
                self.drop_session().await;
            }
        }

        self.heartbeat.stop();
        self.identify = None;
        self.hello_deadline = None;
        self.set_state(ShardState::Closed);
    }

    /// Updates both the shard's state and the state visible through its handle.
    fn set_state(&mut self, state: ShardState) {
        self.state = state;
        self.info.set_state(state);
    }

    /// Restores a saved session if needed, waits out backoff, and opens a connection.
    async fn connect(&mut self) -> Result<(), GatewayError> {
        if !self.restored {
            self.restore_session().await;
        }

        let delay = self.next_delay();
        if !delay.is_zero() {
            tracing::debug!(shard = %self.id, ?delay, "waiting before connecting");
            sleep(delay).await;
        }
        self.attempts += 1;

        let url = match &self.session {
            Some(session) => session.resume_url.clone(),
            None => self.config.url.to_string(),
        };

        self.set_state(ShardState::Connecting);
        tracing::debug!(shard = %self.id, %url, resuming = self.session.is_some(), "connecting");

        let result =
            Connection::open(&url, self.config.compression, self.config.connect_timeout).await;
        match result {
            Ok(conn) => {
                self.connection = Some(conn);
                self.hello_deadline = Some(Instant::now() + HELLO_TIMEOUT);
                self.set_state(ShardState::AwaitingHello);
                self.events.push_back(RawGatewayEvent::Connected);
                Ok(())
            }
            Err(e) => {
                self.set_state(ShardState::Disconnected);
                Err(e)
            }
        }
    }

    /// Exponential backoff between failed attempts, and the delay Discord asks for after an invalid session.
    fn next_delay(&mut self) -> Duration {
        let backoff = match self.attempts {
            0 => Duration::ZERO,
            attempts => {
                let secs = (1u64 << (attempts - 1).min(5)).min(MAX_BACKOFF_SECS);
                Duration::from_secs(secs) + Duration::from_millis(fastrand::u64(0..1000))
            }
        };

        backoff.max(self.extra_delay.take().unwrap_or_default())
    }

    /// Waits for and handles the next socket, heartbeat, identify, command, or timeout event.
    async fn step(&mut self) -> Result<(), GatewayError> {
        // The buffer is taken out of the shard so the payload it holds
        // can be borrowed while the shard is handling it.
        let mut buf = std::mem::take(&mut self.buffer);

        let input = {
            let ready = self.state == ShardState::Ready;
            let rate_limited_until = if ready {
                self.ratelimiter.ready_at()
            } else {
                None
            };
            let accepts_commands = ready && rate_limited_until.is_none();
            let conn = self
                .connection
                .as_mut()
                .expect("a connection is needed to step");

            tokio::select! {
                received = conn.next(&mut buf) => Input::Received(received),
                () = self.heartbeat.tick() => Input::HeartbeatDue,
                granted = wait_identify(&mut self.identify), if self.identify.is_some() => {
                    Input::IdentifyGranted(granted)
                }
                Some(command) = self.commands_rx.recv(), if accepts_commands => Input::Command(command),
                () = sleep_until_or_never(rate_limited_until), if rate_limited_until.is_some() => {
                    Input::RatelimitOpen
                }
                () = sleep_until_or_never(self.hello_deadline), if self.hello_deadline.is_some() => {
                    Input::HelloTimeout
                }
            }
        };

        let result = match input {
            Input::Received(Some(Ok(Received::Payload))) => self.on_payload(&buf).await,
            Input::Received(Some(Ok(Received::Close(code)))) => self.on_close_frame(code).await,
            Input::Received(Some(Err(e))) => {
                tracing::warn!(shard = %self.id, error = %e, "connection error");
                self.connection = None;
                self.on_disconnected(None, true);
                Err(e)
            }
            Input::Received(None) => {
                self.connection = None;
                self.on_disconnected(None, true);
                Ok(())
            }
            Input::HeartbeatDue => self.on_heartbeat_due().await,
            Input::IdentifyGranted(Ok(())) => {
                self.identify = None;
                self.send_identify().await
            }
            Input::IdentifyGranted(Err(e)) => {
                self.identify = None;
                self.disconnect(RESUMABLE_CLOSE, true).await;
                Err(GatewayError::Queue(e))
            }
            Input::Command(payload) => self.send(payload).await,
            Input::RatelimitOpen => Ok(()),
            Input::HelloTimeout => {
                tracing::warn!(shard = %self.id, "no hello received");
                self.disconnect(RESUMABLE_CLOSE, true).await;
                Err(GatewayError::Timeout("waiting for the hello"))
            }
        };

        self.buffer = buf;
        result
    }

    /// Marks a READY or RESUMED session active and persists its initial sequence.
    async fn on_session_started(&mut self, resumed: bool) {
        tracing::info!(shard = %self.id, resumed, "session started");

        self.attempts = 0;
        self.set_state(ShardState::Ready);
        self.events.push_back(RawGatewayEvent::Ready { resumed });
        self.persist_session().await;
    }

    /// Applies Discord's close-code policy to resume, identify again, or stop the shard.
    async fn on_close_frame(&mut self, code: Option<u16>) -> Result<(), GatewayError> {
        self.connection = None;

        match code.map(GatewayCloseCode::from) {
            Some(close) if !close.can_reconnect() => {
                tracing::error!(shard = %self.id, code, "fatal close code: {}", close.description());

                self.drop_session().await;
                self.on_disconnected(code, false);
                self.fatal = Some(close);
                self.set_state(ShardState::Fatal);
            }
            Some(close) if !close.can_resume() => {
                tracing::debug!(shard = %self.id, code, "the session is over: {}", close.description());

                self.drop_session().await;
                self.on_disconnected(code, false);
            }
            _ => self.on_disconnected(code, true),
        }

        Ok(())
    }

    /// Reconnects if the prior heartbeat was missed; otherwise sends one and saves progress.
    async fn on_heartbeat_due(&mut self) -> Result<(), GatewayError> {
        if !self.heartbeat.is_acked() {
            tracing::warn!(shard = %self.id, "the last heartbeat wasn't acknowledged, reconnecting");
            self.disconnect(RESUMABLE_CLOSE, true).await;
            return Ok(());
        }

        self.send_heartbeat().await?;
        self.persist_session().await;
        Ok(())
    }

    /// Sends the current sequence, if any, and records the heartbeat send time.
    async fn send_heartbeat(&mut self) -> Result<(), GatewayError> {
        let sequence = self.session.as_ref().map(|session| session.sequence);
        self.send(GatewayHeartbeat(sequence).to_payload()?).await?;
        self.heartbeat.sent();
        Ok(())
    }

    /// Builds and sends this shard's IDENTIFY payload after its queue permit is granted.
    async fn send_identify(&mut self) -> Result<(), GatewayError> {
        let identify = GatewayIdentify {
            token: self.config.token.to_string(),
            properties: self.config.properties.clone(),
            compress: None,
            large_threshold: self.config.large_threshold,
            shard: Some((self.id.number(), self.id.total())),
            presence: self.config.presence.clone(),
            intents: self.config.intents,
            capabilities: Some(self.config.capabilities).filter(|value| !value.is_empty()),
        };

        self.send(identify.to_payload()?).await
    }

    /// Sends one payload, counting it against the connection's command rate limit.
    async fn send(&mut self, payload: String) -> Result<(), GatewayError> {
        let Some(conn) = self.connection.as_mut() else {
            return Err(GatewayError::Protocol("sending without a connection"));
        };

        self.ratelimiter.record();
        if let Err(e) = conn.send(payload).await {
            self.connection = None;
            self.on_disconnected(None, true);
            return Err(e);
        }

        Ok(())
    }

    /// Closes the connection with `code`, then goes on to reconnect.
    ///
    /// Without `resume`, the session is dropped and the next connection identifies.
    async fn disconnect(&mut self, code: u16, resume: bool) {
        if let Some(mut conn) = self.connection.take() {
            conn.close(code).await;
        }

        if !resume {
            self.drop_session().await;
            // Discord asks to wait between 1 and 5 seconds before identifying again.
            self.extra_delay = Some(Duration::from_millis(1000 + fastrand::u64(0..4000)));
        }

        self.on_disconnected(Some(code), resume);
    }

    /// Resets connection-specific waits and queues a disconnection event.
    fn on_disconnected(&mut self, code: Option<u16>, resume: bool) {
        self.heartbeat.stop();
        self.identify = None;
        self.hello_deadline = None;
        self.set_state(ShardState::Disconnected);
        self.events.push_back(RawGatewayEvent::Disconnected {
            code,
            will_resume: resume && self.session.is_some(),
        });
    }

    /// Loads a stored session once; store errors and timeouts are logged and ignored.
    async fn restore_session(&mut self) {
        self.restored = true;

        let config = Arc::clone(&self.config);
        match timeout(STORE_TIMEOUT, config.session_store.load(self.id)).await {
            Ok(Ok(Some(session))) => {
                tracing::debug!(shard = %self.id, sequence = session.sequence, "restored the session");
                self.last_sequence = Some(session.sequence);
                self.session = Some(session);
            }
            Ok(Ok(None)) => {}
            Ok(Err(e)) => {
                tracing::warn!(shard = %self.id, error = %e, "failed to load the session")
            }
            Err(_) => tracing::warn!(shard = %self.id, "loading the session timed out"),
        }
    }

    /// Saves the session if its sequence moved since it was last saved.
    async fn persist_session(&mut self) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        if self.last_sequence == Some(session.sequence) {
            return;
        }

        let sequence = session.sequence;
        let config = Arc::clone(&self.config);
        match timeout(STORE_TIMEOUT, config.session_store.save(self.id, session)).await {
            Ok(Ok(())) => self.last_sequence = Some(sequence),
            Ok(Err(e)) => {
                tracing::warn!(shard = %self.id, error = %e, "failed to save the session")
            }
            Err(_) => tracing::warn!(shard = %self.id, "saving the session timed out"),
        }
    }

    /// Clears the in-memory session and deletes its stored copy.
    async fn drop_session(&mut self) {
        self.session = None;
        self.last_sequence = None;

        let config = Arc::clone(&self.config);
        match timeout(STORE_TIMEOUT, config.session_store.delete(self.id)).await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                tracing::warn!(shard = %self.id, error = %e, "failed to delete the session")
            }
            Err(_) => tracing::warn!(shard = %self.id, "deleting the session timed out"),
        }
    }
}

/// Resolves when it is the turn to identify, never if the shard isn't waiting for it.
async fn wait_identify(
    wait: &mut Option<BoxFuture<'static, Result<(), BoxError>>>,
) -> Result<(), BoxError> {
    match wait {
        Some(future) => future.await,
        None => std::future::pending().await,
    }
}

/// Waits for a deadline, or remains pending when no deadline is set.
async fn sleep_until_or_never(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

#[cfg(test)]
mod tests {
    use rscord_api_types::v10::gateway::GatewayOpcode;

    use super::protocol::Frame;

    #[test]
    fn frame_borrows_from_the_buffer() {
        let raw = br#"{"t":"MESSAGE_CREATE","s":42,"op":0,"d":{"content":"hi \"there\""}}"#;
        let frame: Frame<'_> = serde_json::from_slice(raw).unwrap();

        assert_eq!(frame.op, GatewayOpcode::Dispatch);
        assert_eq!(frame.s, Some(42));
        assert_eq!(frame.t, Some("MESSAGE_CREATE"));
        assert_eq!(frame.d.unwrap().get(), r#"{"content":"hi \"there\""}"#);
    }

    #[test]
    fn frame_without_data() {
        let frame: Frame<'_> = serde_json::from_str(r#"{"op":11}"#).unwrap();
        assert_eq!(frame.op, GatewayOpcode::HeartbeatAck);
        assert!(frame.d.is_none() && frame.s.is_none() && frame.t.is_none());
    }

    #[test]
    fn invalid_session_data_is_kept_raw() {
        let frame: Frame<'_> = serde_json::from_str(r#"{"op":9,"d":true}"#).unwrap();
        assert_eq!(frame.d.map(|d| d.get()), Some("true"));
    }
}
