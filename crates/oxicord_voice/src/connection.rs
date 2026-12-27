use crate::{VOICE_GATEWAY_VERSION, VoiceError};
use bytes::{BufMut, Bytes, BytesMut};
use futures_util::{SinkExt, StreamExt};
use oxicord_api_types::voice::v8::{VoiceBinaryReceivedFrame, VoiceOpcodes, VoiceReceiveFrame};
use std::time::Duration;
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{
        Message,
        protocol::{CloseFrame, frame::coding::CloseCode},
    },
};
use url::Url;

/// How long closing the websocket may take.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);

pub(crate) enum Received {
    /// A JSON frame.
    Frame(VoiceReceiveFrame),
    /// A DAVE binary frame.
    Binary(VoiceBinaryReceivedFrame),
    /// The peer closed the connection, with this code if it gave one.
    Close(Option<u16>),
}

/// A WebSocket connection.
pub(crate) struct Connection {
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

impl Connection {
    pub(crate) async fn open(
        endpoint: &str,
        connect_timeout: Duration,
    ) -> Result<Self, VoiceError> {
        let url = connection_url(endpoint)?;

        let (ws, _) = timeout(
            connect_timeout,
            tokio_tungstenite::connect_async_with_config(url.as_str(), None, true),
        )
        .await
        .map_err(|_| VoiceError::Timeout("connecting to the voice gateway"))??;

        Ok(Self { ws })
    }

    /// Waits for the next frame sent by the voice gateway.
    ///
    /// Cancel safe, everything pending is kept in `self`.
    pub(crate) async fn next(&mut self) -> Option<Result<Received, VoiceError>> {
        loop {
            let message = match self.ws.next().await? {
                Ok(message) => message,
                Err(e) => return Some(Err(e.into())),
            };

            match message {
                Message::Text(text) => {
                    let frame = serde_json::from_str::<VoiceReceiveFrame>(&text);
                    return Some(frame.map(Received::Frame).map_err(Into::into));
                }
                Message::Binary(bytes) => {
                    let binary = VoiceBinaryReceivedFrame::decode(bytes)
                        .ok_or(VoiceError::Protocol("binary frame too short"))
                        .map(Received::Binary);
                    return Some(binary);
                }
                Message::Close(frame) => {
                    return Some(Ok(Received::Close(frame.map(|f| u16::from(f.code)))));
                }
                // Pings are answered by the websocket itself.
                Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => {}
            }
        }
    }

    pub(crate) async fn send(&mut self, frame: String) -> Result<(), VoiceError> {
        self.ws.send(Message::text(frame)).await?;
        Ok(())
    }

    /// Sends a DAVE binary frame, only opcodes 26 and 28 are allowed.
    pub(crate) async fn send_binary(
        &mut self,
        opcode: VoiceOpcodes,
        payload: &[u8],
    ) -> Result<(), VoiceError> {
        if !matches!(
            opcode,
            VoiceOpcodes::DaveMlsKeyPackage | VoiceOpcodes::DaveMlsCommitWelcome
        ) {
            return Err(VoiceError::Protocol(
                "only opcodes 26 and 28 can be sent as binary frames",
            ));
        }

        let frame = encode_voice_binary(opcode, payload);
        self.ws.send(Message::Binary(frame)).await?;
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

/// Create a voice gateway connection URL from the endpoint Discord gave, with the version.
pub(crate) fn connection_url(endpoint: &str) -> Result<Url, VoiceError> {
    let mut url = Url::parse(endpoint)?;
    {
        let mut query = url.query_pairs_mut();
        query.clear();
        query.append_pair("v", &VOICE_GATEWAY_VERSION.to_string());
    }
    Ok(url)
}

/// Encodes a binary frame to send to the voice gateway (opcodes 26 and 28).
pub(crate) fn encode_voice_binary(opcode: VoiceOpcodes, payload: &[u8]) -> Bytes {
    let mut buf = BytesMut::with_capacity(1 + payload.len());
    buf.put_u8(u8::from(opcode));
    buf.put_slice(payload);
    buf.freeze()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_connection_url() {
        let url = connection_url("wss://sweetwater-12345.discord.media:2048").unwrap();
        assert_eq!(
            url.as_str(),
            "wss://sweetwater-12345.discord.media:2048/?v=8"
        );
    }

    #[test]
    fn replaces_existing_parameters() {
        let url = connection_url("wss://sweetwater-12345.discord.media:2048/?v=7").unwrap();
        assert_eq!(
            url.as_str(),
            "wss://sweetwater-12345.discord.media:2048/?v=8"
        );
    }

    #[test]
    fn encode_a_binary_frame() {
        let frame = encode_voice_binary(VoiceOpcodes::DaveMlsKeyPackage, &[1, 2, 3]);
        assert_eq!(&frame[..], &[26, 1, 2, 3]);
    }
}
