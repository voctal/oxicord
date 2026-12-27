use std::time::Duration;

/// Discord Voice API version this crate targets.
pub const VOICE_GATEWAY_VERSION: u8 = 8;

/// How long connecting the websocket may take.
pub(crate) const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
