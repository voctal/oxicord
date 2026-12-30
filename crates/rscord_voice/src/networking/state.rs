/// Where a voice connection is in its lifecycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VoiceConnectionState {
    /// There is no connection.
    Disconnected = 0,
    /// Opening the websocket.
    Connecting = 1,
    /// Waiting for `Ready` after sending Identify.
    Identifying = 2,
    /// Opening the UDP socket given by `Ready`, and discovering our external address.
    UdpHandshaking = 3,
    /// Selecting an encryption protocol for audio packets.
    SelectingProtocol = 4,
    /// Waiting for `Resumed`.
    Resuming = 5,
    /// The session is active.
    Ready = 6,
    /// Discord closed the connection with a code that makes reconnecting pointless.
    Fatal = 7,
    /// The voice connection was closed.
    Closed = 8,
}
