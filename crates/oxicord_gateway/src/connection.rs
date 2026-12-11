use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{
        Message,
        protocol::{CloseFrame, frame::coding::CloseCode},
    },
};
use url::Url;

use crate::{Compression, GATEWAY_VERSION, GatewayError, compression::Decompressor};

/// How long closing the websocket may take.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);

pub(crate) enum Received {
    /// A gateway payload was written to the buffer.
    Payload,
    /// The peer closed the connection, with this code if it gave one.
    Close(Option<u16>),
}

/// A WebSocket connection.
pub(crate) struct Connection {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
    decompressor: Option<Decompressor>,
}

impl Connection {
    pub(crate) async fn open(
        base_url: &str,
        compression: Compression,
        connect_timeout: Duration,
    ) -> Result<Self, GatewayError> {
        let url = connection_url(base_url, compression)?;

        let (ws, _) = timeout(
            connect_timeout,
            tokio_tungstenite::connect_async_with_config(url.as_str(), None, true),
        )
        .await
        .map_err(|_| GatewayError::Timeout("connecting to the gateway"))??;

        Ok(Self {
            ws,
            decompressor: Decompressor::new(compression),
        })
    }

    /// Waits for the next gateway payload and writes it to `out`, which is
    /// left untouched until a payload is complete.
    ///
    /// Cancel safe, everything pending is kept in `self`.
    pub(crate) async fn next(
        &mut self,
        out: &mut Vec<u8>,
    ) -> Option<Result<Received, GatewayError>> {
        loop {
            let message = match self.ws.next().await? {
                Ok(message) => message,
                Err(e) => return Some(Err(e.into())),
            };

            match message {
                Message::Text(text) => {
                    out.clear();
                    out.extend_from_slice(text.as_bytes());
                    return Some(Ok(Received::Payload));
                }
                Message::Binary(bytes) => {
                    let Some(decompressor) = self.decompressor.as_mut() else {
                        return Some(Err(GatewayError::Protocol("unexpected binary message")));
                    };
                    match decompressor.push(&bytes, out) {
                        Ok(true) => return Some(Ok(Received::Payload)),
                        Ok(false) => {}
                        Err(e) => return Some(Err(e)),
                    }
                }
                Message::Close(frame) => {
                    return Some(Ok(Received::Close(frame.map(|f| u16::from(f.code)))));
                }
                // Pings are answered by the websocket itself.
                Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => {}
            }
        }
    }

    pub(crate) async fn send(&mut self, payload: String) -> Result<(), GatewayError> {
        self.ws.send(Message::text(payload)).await?;
        Ok(())
    }

    pub(crate) async fn close(&mut self, code: u16) {
        let frame = CloseFrame {
            code: CloseCode::from(code),
            reason: "".into(),
        };
        let _ = timeout(CLOSE_TIMEOUT, self.ws.close(Some(frame))).await;
    }
}

/// Create a Discord gateway connection URL with
/// the version, encoding and compression.
///
/// Resuming must use the same parameters as the first connection.
pub(crate) fn connection_url(base: &str, compression: Compression) -> Result<Url, GatewayError> {
    let mut url = Url::parse(base)?;
    {
        let mut query = url.query_pairs_mut();
        query.clear();
        query.append_pair("v", &GATEWAY_VERSION.to_string());
        query.append_pair("encoding", "json");
        if let Some(value) = compression.query_value() {
            query.append_pair("compress", value);
        }
    }
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_connection_url() {
        let url = connection_url("wss://gateway.discord.gg/", Compression::None).unwrap();
        assert_eq!(url.as_str(), "wss://gateway.discord.gg/?v=10&encoding=json");
    }

    #[test]
    fn replaces_existing_parameters() {
        let url = connection_url("wss://resume.discord.gg/?v=9", Compression::None).unwrap();
        assert_eq!(url.as_str(), "wss://resume.discord.gg/?v=10&encoding=json");
    }

    #[cfg(feature = "zlib")]
    #[test]
    fn adds_the_compression() {
        let url = connection_url("wss://gateway.discord.gg", Compression::Zlib).unwrap();
        assert_eq!(
            url.as_str(),
            "wss://gateway.discord.gg/?v=10&encoding=json&compress=zlib-stream"
        );
    }
}
