use oxicord_api_types::voice::v8::{VoiceCloseCodes, VoiceReadyData};

/// An event emitted by a `VoiceConnection`.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum VoiceConnectionEvent {
    /// The websocket is connected.
    Connected,
    /// The voice server is ready.
    Ready(VoiceReadyData),
    /// The connection was closed, with the close code if the server sent one.
    Closed { code: Option<VoiceCloseCodes> },
}
