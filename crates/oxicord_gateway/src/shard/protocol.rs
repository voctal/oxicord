use std::time::Duration;

use oxicord_api_types::v10::gateway::{
    GatewayCommand, GatewayDispatchEvent, GatewayHello, GatewayOpcode, GatewayResume,
};
use serde::Deserialize;
use serde_json::value::RawValue;

use super::{NORMAL_CLOSE, RESUMABLE_CLOSE, Shard, ShardState, ratelimit::CommandRatelimiter};
use crate::{GatewayError, IdentifyRequest, RawGatewayEvent, Session, event::Dispatch};

/// A gateway payload, borrowing from the receive buffer.
#[derive(Deserialize)]
pub(super) struct Frame<'a> {
    pub(super) op: GatewayOpcode,
    #[serde(default)]
    pub(super) s: Option<u64>,
    /// Event names never contain escape sequences, so this can borrow.
    #[serde(default)]
    pub(super) t: Option<&'a str>,
    #[serde(default)]
    pub(super) d: Option<&'a RawValue>,
}

/// The parts of `READY` the shard needs, the rest is left to the consumer.
#[derive(Deserialize)]
struct ReadyHeader {
    session_id: String,
    resume_gateway_url: String,
}

impl Shard {
    /// Parses one gateway frame and routes it to its opcode-specific handler.
    pub(super) async fn on_payload(&mut self, payload: &[u8]) -> Result<(), GatewayError> {
        let frame: Frame<'_> = serde_json::from_slice(payload)?;

        match frame.op {
            GatewayOpcode::Dispatch => self.on_dispatch(&frame).await,
            GatewayOpcode::Hello => {
                let data = frame
                    .d
                    .ok_or(GatewayError::Protocol("hello without data"))?;
                let hello: GatewayHello = serde_json::from_str(data.get())?;
                self.on_hello(hello).await
            }
            GatewayOpcode::Heartbeat => self.send_heartbeat().await,
            GatewayOpcode::HeartbeatAck => {
                let latency = self.heartbeat.ack();
                self.info.set_latency(latency);
                Ok(())
            }
            GatewayOpcode::Reconnect => {
                tracing::debug!(shard = %self.id, "the gateway asked to reconnect");
                self.disconnect(RESUMABLE_CLOSE, true).await;
                Ok(())
            }
            GatewayOpcode::InvalidSession => {
                let resumable =
                    frame.d.is_some_and(|d| d.get() == "true") && self.session.is_some();
                tracing::debug!(shard = %self.id, resumable, "invalid session");

                if resumable {
                    self.disconnect(RESUMABLE_CLOSE, true).await;
                } else {
                    self.disconnect(NORMAL_CLOSE, false).await;
                }
                Ok(())
            }
            op => {
                tracing::debug!(shard = %self.id, ?op, "ignoring opcode");
                Ok(())
            }
        }
    }

    /// Updates session progress and queues the dispatch when it passes the event filter.
    async fn on_dispatch(&mut self, frame: &Frame<'_>) -> Result<(), GatewayError> {
        let name = frame.t.unwrap_or_default();
        let event = GatewayDispatchEvent::from_name(name);

        if let (Some(sequence), Some(session)) = (frame.s, self.session.as_mut()) {
            session.sequence = sequence;
        }

        match event {
            GatewayDispatchEvent::Ready => {
                let data = frame
                    .d
                    .ok_or(GatewayError::Protocol("ready without data"))?;
                let ready: ReadyHeader = serde_json::from_str(data.get())?;

                self.session = Some(Session {
                    id: ready.session_id.into(),
                    resume_url: ready.resume_gateway_url.into(),
                    sequence: frame.s.unwrap_or(0),
                });
                self.last_sequence = None;
                self.on_session_started(false).await;
            }
            GatewayDispatchEvent::Resumed => self.on_session_started(true).await,
            _ => {}
        }

        if self.config.event_filter.contains(event)
            || matches!(
                event,
                GatewayDispatchEvent::GuildMembersChunk | GatewayDispatchEvent::SoundboardSounds
            )
        {
            let data = match frame.d {
                Some(data) => data.to_owned(),
                None => RawValue::from_string("null".to_owned())?,
            };
            self.events
                .push_back(RawGatewayEvent::Dispatch(Dispatch::new(
                    name,
                    frame.s.unwrap_or(0),
                    data,
                )));
        }

        Ok(())
    }

    /// Starts heartbeat scheduling, then resumes or queues this shard's IDENTIFY.
    async fn on_hello(&mut self, hello: GatewayHello) -> Result<(), GatewayError> {
        let period = Duration::from_millis(hello.heartbeat_interval);

        self.hello_deadline = None;
        self.heartbeat.start(period);
        self.ratelimiter = CommandRatelimiter::new(period);

        let resume = self.session.as_ref().map(|session| GatewayResume {
            token: self.config.token.to_string(),
            session_id: session.id.clone().into(),
            seq: session.sequence,
        });

        match resume {
            // Resuming doesn't count towards the identify limit, so it skips the queue.
            Some(resume) => {
                self.set_state(ShardState::Resuming);
                self.send(resume.to_payload()?).await
            }
            // Heartbeats go on while waiting for the turn to identify.
            None => {
                self.set_state(ShardState::Identifying);
                let request = IdentifyRequest::new(self.id, self.config.max_concurrency);
                self.identify = Some(self.config.queue.acquire(request));
                Ok(())
            }
        }
    }
}
