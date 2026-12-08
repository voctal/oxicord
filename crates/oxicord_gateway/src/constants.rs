/// Gateway version this crate targets.
pub const GATEWAY_VERSION: u8 = 10;

/// URL of the Discord gateway, used when none is fetched from `GET /gateway/bot`.
pub const GATEWAY_URL: &str = "wss://gateway.discord.gg";

/// Largest payload, in bytes, Discord accepts from a client.
///
/// See: <https://docs.discord.com/developers/events/gateway#sending-events>
pub const MAX_PAYLOAD_SIZE: usize = 4096;

/// Library name, shared with Discord.
pub(crate) const LIBRARY_NAME: &'static str = "oxicord";
