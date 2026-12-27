//! A single voice connection.

mod event;
mod heartbeat;
mod protocol;
mod state;

pub use event::VoiceConnectionEvent;
use oxicord_api_types::voice::v8::{
    VoiceCloseCodes, VoiceHeartbeatData, VoiceIdentifyData, VoiceResumeData, VoiceSendPayload,
};
pub use state::VoiceConnectionState;

use crate::{
    CONNECT_TIMEOUT, VoiceError,
    connection::{Connection, Received},
    networking::heartbeat::Heartbeat,
};
use oxicord_snowflake::{ChannelId, GuildId, UserId};
use std::{collections::VecDeque, fmt, time::Duration};
use tokio::time::sleep;

const MAX_BACKOFF_SECS: u64 = 30;

/// Details required to connect to a voice server.
#[derive(Clone)]
pub struct VoiceConnectionOptions {
    /// The id of the voice channel to connect to.
    pub channel_id: ChannelId,
    /// The voice server endpoint.
    pub endpoint: String,
    /// The id of the guild the voice channel is in.
    pub server_id: GuildId,
    /// The session id of the voice state of the user.
    pub session_id: String,
    /// The token given by the voice server update.
    pub token: String,
    /// The id of the user that connects.
    pub user_id: UserId,
}

impl fmt::Debug for VoiceConnectionOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VoiceConnectionOptions")
            .field("channel_id", &self.channel_id)
            .field("endpoint", &self.endpoint)
            .field("server_id", &self.server_id)
            .field("session_id", &self.session_id)
            .field("token", &"<redacted>")
            .field("user_id", &self.user_id)
            .finish()
    }
}

enum Input {
    Received(Option<Result<Received, VoiceError>>),
    HeartbeatDue,
}

/// A connection to a voice server.
///
/// A voice connection doesn't run anything by itself: it is driven by
/// [`VoiceConnection::next_event`], which also takes care of heartbeating.
///
/// Don't let it wait for long between two calls: while it isn't polled, it
/// doesn't heartbeat, and Discord drops the connection.
pub struct VoiceConnection {
    options: VoiceConnectionOptions,
    state: VoiceConnectionState,
    connection: Option<Connection>,
    heartbeat: Heartbeat,
    /// The last sequence number received, `-1` until a frame has one.
    seq: i32,
    /// Whether the current session can be resumed.
    resumable: bool,
    /// Connection attempts since the last started session.
    attempts: u32,
    events: VecDeque<VoiceConnectionEvent>,
    fatal: Option<VoiceCloseCodes>,
}

impl VoiceConnection {
    /// Creates a new voice connection.
    pub fn new(options: VoiceConnectionOptions) -> Self {
        Self {
            options,
            state: VoiceConnectionState::Disconnected,
            connection: None,
            heartbeat: Heartbeat::new(),
            seq: -1,
            resumable: false,
            attempts: 0,
            events: VecDeque::new(),
            fatal: None,
        }
    }

    /// Gets the connection state.
    pub fn state(&self) -> VoiceConnectionState {
        self.state
    }

    /// Opens the connection to the voice server.
    async fn connect(&mut self) -> Result<(), VoiceError> {
        let delay = self.next_delay();

        if !delay.is_zero() {
            tracing::debug!(?delay, "waiting before connecting");
            sleep(delay).await;
        }
        self.attempts += 1;

        let url = format!("wss://{}", self.options.endpoint);

        self.state = VoiceConnectionState::Connecting;
        tracing::debug!(%url, "connecting");

        let result = Connection::open(url.as_str(), CONNECT_TIMEOUT).await;
        match result {
            Ok(conn) => {
                self.connection = Some(conn);
                if self.resumable {
                    self.state = VoiceConnectionState::Resuming;
                    self.send_resume().await?;
                } else {
                    self.state = VoiceConnectionState::Identifying;
                    self.events.push_back(VoiceConnectionEvent::Connected);
                    self.send_identify().await?;
                }
                Ok(())
            }
            Err(e) => {
                self.state = VoiceConnectionState::Disconnected;
                Err(e)
            }
        }
    }

    /// Waits for the next event, connecting, reconnecting and resuming as needed.
    ///
    /// Once it returns a [fatal](VoiceError::is_fatal) `Err`, the connection
    /// can't be used anymore.
    pub async fn next_event(&mut self) -> Result<VoiceConnectionEvent, VoiceError> {
        loop {
            if let Some(event) = self.events.pop_front() {
                return Ok(event);
            }

            match self.state {
                VoiceConnectionState::Closed => return Err(VoiceError::Closed),
                VoiceConnectionState::Fatal => {
                    return Err(VoiceError::Fatal {
                        code: self.fatal.unwrap_or(VoiceCloseCodes::Unknown(0)),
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

    /// Exponential backoff between failed attempts.
    fn next_delay(&self) -> Duration {
        match self.attempts {
            0 => Duration::ZERO,
            attempts => {
                let secs = (1u64 << (attempts - 1).min(5)).min(MAX_BACKOFF_SECS);
                Duration::from_secs(secs) + Duration::from_millis(fastrand::u64(0..1000))
            }
        }
    }

    /// Waits for and handles the next websocket message or heartbeat tick.
    async fn step(&mut self) -> Result<(), VoiceError> {
        let input = {
            let Some(conn) = self.connection.as_mut() else {
                return Err(VoiceError::Protocol("no active connection"));
            };

            tokio::select! {
                biased;
                received = conn.next() => Input::Received(received),
                () = self.heartbeat.tick() => Input::HeartbeatDue,
            }
        };

        match input {
            Input::Received(Some(Ok(Received::Frame(frame)))) => {
                self.on_frame(frame);
                Ok(())
            }
            Input::Received(Some(Ok(Received::Close(code)))) => {
                self.on_closed(code);
                Ok(())
            }
            Input::Received(Some(Err(e))) => {
                tracing::warn!(error = %e, "connection error");
                self.on_closed(None);
                Err(e)
            }
            Input::Received(None) => {
                self.on_closed(None);
                Ok(())
            }
            Input::HeartbeatDue => self.on_heartbeat_due().await,
            _ => Ok(()),
        }
    }

    fn on_closed(&mut self, code: Option<u16>) {
        self.connection = None;
        self.heartbeat.stop();
        self.state = VoiceConnectionState::Closed;
        self.resumable =
            self.resumable && code.is_none_or(|c| VoiceCloseCodes::from(c).can_resume());
        if self.resumable {
            self.state = VoiceConnectionState::Disconnected;
            return;
        }
        self.events.push_back(VoiceConnectionEvent::Closed {
            code: code.map(VoiceCloseCodes::from),
        });
    }

    /// Reconnects if the prior heartbeat was missed; otherwise sends one.
    async fn on_heartbeat_due(&mut self) -> Result<(), VoiceError> {
        if !self.heartbeat.is_acked() {
            tracing::warn!("the last heartbeat wasn't acknowledged, reconnecting");
            if let Some(mut conn) = self.connection.take() {
                conn.close(4000).await;
            }
            self.on_closed(None);
            return Ok(());
        }

        self.send_heartbeat().await?;
        Ok(())
    }

    /// Sends the Identify payload.
    async fn send_identify(&mut self) -> Result<(), VoiceError> {
        self.seq = -1;

        let identify = VoiceIdentifyData {
            server_id: self.options.server_id,
            user_id: self.options.user_id,
            session_id: self.options.session_id.clone(),
            token: self.options.token.clone(),
            max_dave_protocol_version: Some(0),
        };

        self.send(VoiceSendPayload::Identify(identify)).await
    }

    /// Sends the Resume payload.
    async fn send_resume(&mut self) -> Result<(), VoiceError> {
        let resume = VoiceResumeData {
            server_id: self.options.server_id,
            session_id: self.options.session_id.clone(),
            seq_ack: Some(self.seq),
            token: self.options.token.clone(),
        };

        self.send(VoiceSendPayload::Resume(resume)).await
    }

    /// Sends a heartbeat with the last received sequence number.
    async fn send_heartbeat(&mut self) -> Result<(), VoiceError> {
        let nonce = self.heartbeat.sent();
        self.send(VoiceSendPayload::Heartbeat(VoiceHeartbeatData {
            t: nonce,
            seq_ack: Some(self.seq),
        }))
        .await
    }

    /// Sends one payload.
    async fn send(&mut self, payload: VoiceSendPayload) -> Result<(), VoiceError> {
        let Some(conn) = self.connection.as_mut() else {
            return Err(VoiceError::Protocol("sending without a connection"));
        };

        let text = serde_json::to_string(&payload)?;
        if let Err(e) = conn.send(text).await {
            self.connection = None;
            self.heartbeat.stop();
            self.state = VoiceConnectionState::Disconnected;
            return Err(e);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxicord_api_types::voice::v8::VoiceReceiveFrame;

    fn connection() -> VoiceConnection {
        VoiceConnection::new(VoiceConnectionOptions {
            channel_id: ChannelId::new(1),
            endpoint: "localhost".into(),
            server_id: GuildId::new(2),
            session_id: "session".into(),
            token: "token".into(),
            user_id: UserId::new(3),
        })
    }

    #[test]
    fn ready_makes_the_session_resumable() {
        let mut conn = connection();
        conn.attempts = 3;
        let frame: VoiceReceiveFrame =
            serde_json::from_str(r#"{"op":2,"d":{"ssrc":1,"ip":"127.0.0.1","port":1,"modes":[]}}"#)
                .unwrap();

        conn.on_frame(frame);

        assert_eq!(conn.state(), VoiceConnectionState::Ready);
        assert!(conn.resumable);
        assert_eq!(conn.attempts, 0);
        assert!(matches!(
            conn.events.front(),
            Some(VoiceConnectionEvent::Ready(_))
        ))
    }

    #[test]
    fn resumable_close_reconnects() {
        let mut conn = connection();
        conn.resumable = true;

        conn.on_closed(Some(4015));

        assert_eq!(conn.state(), VoiceConnectionState::Disconnected);
        assert!(conn.events.is_empty());
    }

    #[test]
    fn fatal_close_ends_the_connection() {
        let mut conn = connection();
        conn.resumable = true;

        conn.on_closed(Some(4014));

        assert_eq!(conn.state(), VoiceConnectionState::Closed);
        assert!(!conn.resumable);
        assert!(matches!(
            conn.events.front(),
            Some(VoiceConnectionEvent::Closed { .. })
        ))
    }

    #[test]
    fn close_before_ready_is_not_resumed() {
        let mut conn = connection();

        conn.on_closed(None);

        assert_eq!(conn.state(), VoiceConnectionState::Closed);
    }

    #[test]
    fn only_the_first_attempt_is_immediate() {
        let mut conn = connection();
        assert_eq!(conn.next_delay(), Duration::ZERO);

        conn.attempts = 1;
        let delay = conn.next_delay();

        assert!(delay >= Duration::from_secs(1));
        assert!(delay < Duration::from_secs(2));
    }
}
