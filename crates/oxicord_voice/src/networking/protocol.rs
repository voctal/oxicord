use std::time::Duration;

use oxicord_api_types::voice::v8::{VoiceReceiveFrame, VoiceReceivePayload};

use super::{VoiceConnection, VoiceConnectionEvent, VoiceConnectionState};

impl VoiceConnection {
    /// Handles one frame sent by the voice gateway.
    pub(super) fn on_frame(&mut self, frame: VoiceReceiveFrame) {
        if let Some(seq) = frame.seq {
            self.seq = seq;
        }

        match frame.payload {
            VoiceReceivePayload::Hello(data) => {
                self.heartbeat
                    .start(Duration::from_millis(data.heartbeat_interval));
            }
            VoiceReceivePayload::HeartbeatAck(data) => {
                self.heartbeat.ack(data.t);
            }
            VoiceReceivePayload::Ready(data) => {
                self.state = VoiceConnectionState::Ready;
                self.resumable = true;
                self.attempts = 0;
                self.events.push_back(VoiceConnectionEvent::Ready(data));
            }
            VoiceReceivePayload::Resumed => {
                self.state = VoiceConnectionState::Ready;
                self.attempts = 0;
            }
            _ => {}
        }
    }
}
