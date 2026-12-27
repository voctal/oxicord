use oxicord_api_types::voice::v8::VoiceCloseCodes;
use tokio_tungstenite::tungstenite;

/// Errors that can occur while running a voice connection.
///
/// Only [`VoiceError::Fatal`] and [`VoiceError::Closed`] mean the connection is
/// dead, see [`VoiceError::is_fatal`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum VoiceError {
    #[error("websocket error: {0}")]
    WebSocket(#[source] Box<tungstenite::Error>),

    #[error("failed to (de)serialize a voice connection payload: {0}")]
    Json(#[from] serde_json::Error),

    #[error("voice connection protocol violation: {0}")]
    Protocol(&'static str),

    #[error("timed out: {0}")]
    Timeout(&'static str),

    #[error("invalid voice connection url: {0}")]
    InvalidUrl(#[from] url::ParseError),

    #[error("the voice gateway closed the connection with the code {}: {}", u16::from(*.code), .code.description())]
    Fatal { code: VoiceCloseCodes },

    #[error("the voice connection has been closed")]
    Closed,
}

impl VoiceError {
    /// Whether the connection can never recover, so retrying is useless.
    pub fn is_fatal(&self) -> bool {
        matches!(self, Self::Fatal { .. } | Self::Closed)
    }
}

impl From<tungstenite::Error> for VoiceError {
    fn from(error: tungstenite::Error) -> Self {
        Self::WebSocket(Box::new(error))
    }
}
