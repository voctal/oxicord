use oxicord_api_types::v10::gateway::GatewayCloseCode;
use tokio_tungstenite::tungstenite;

use crate::{BoxError, MAX_PAYLOAD_SIZE};

/// Errors that can occur while running a shard.
///
/// Only [`GatewayError::Fatal`] and [`GatewayError::Closed`] mean the shard is
/// dead, see [`GatewayError::is_fatal`]. For any other error, calling
/// [`Shard::next_event`](crate::Shard::next_event) again lets the shard recover.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GatewayError {
    #[error("websocket error: {0}")]
    WebSocket(#[source] Box<tungstenite::Error>),

    #[error("failed to (de)serialize a gateway payload: {0}")]
    Json(#[from] serde_json::Error),

    #[error("failed to decompress a gateway payload: {0}")]
    Decompress(String),

    #[error("gateway protocol violation: {0}")]
    Protocol(&'static str),

    #[error("timed out: {0}")]
    Timeout(&'static str),

    #[error("invalid gateway url: {0}")]
    InvalidUrl(#[from] url::ParseError),

    #[error("the gateway closed the connection with the code {}: {}", u16::from(*.code), .code.description())]
    Fatal { code: GatewayCloseCode },

    #[error("the shard has been closed")]
    Closed,

    #[error("the shard is not running anymore")]
    SenderClosed,

    #[error("the command queue of the shard is full")]
    CommandQueueFull,

    #[error("payload of {len} bytes exceeds the {MAX_PAYLOAD_SIZE} bytes the gateway accepts")]
    PayloadTooLarge { len: usize },

    #[error("invalid configuration: {0}")]
    InvalidConfig(&'static str),

    #[error("the identify queue failed: {0}")]
    Queue(#[source] BoxError),

    #[error("a gateway must be started from within a tokio runtime")]
    NoRuntime,

    #[error("the gateway has already been started")]
    AlreadyStarted,

    #[error("the gateway has not been started")]
    NotStarted,

    #[error("the gateway does not run the shard for this guild")]
    ShardNotFound,
}

impl GatewayError {
    /// Whether the shard can never recover, so retrying is useless.
    pub fn is_fatal(&self) -> bool {
        matches!(self, Self::Fatal { .. } | Self::Closed)
    }
}

impl From<tungstenite::Error> for GatewayError {
    fn from(error: tungstenite::Error) -> Self {
        Self::WebSocket(Box::new(error))
    }
}
