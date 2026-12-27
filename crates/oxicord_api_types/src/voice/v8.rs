use bytes::{Buf, Bytes};
use oxicord_macros::{discord_bitflags, discord_enum, discord_str_enum, discord_type};
use oxicord_snowflake::{GuildId, UserId};
use serde::{Deserialize, Serialize, Serializer, ser::SerializeStruct};
use std::collections::HashMap;

/// Voice opcodes.
///
/// See <https://docs.discord.com/developers/topics/opcodes-and-status-codes#voice-voice-opcodes>
#[discord_enum(u8)]
pub enum VoiceOpcodes {
    /// Begin a voice websocket connection.
    Identify = 0,
    /// Select the voice protocol.
    SelectProtocol = 1,
    /// Complete the websocket handshake.
    Ready = 2,
    /// Keep the websocket connection alive.
    Heartbeat = 3,
    /// Describe the session.
    SessionDescription = 4,
    /// Indicate which users are speaking.
    Speaking = 5,
    /// Sent to acknowledge a received client heartbeat.
    HeartbeatAck = 6,
    /// Resume a connection.
    Resume = 7,
    /// Time to wait between sending heartbeats in milliseconds.
    Hello = 8,
    /// Acknowledge a successful session resume.
    Resumed = 9,
    /// One or more clients have connected to the voice channel.
    ClientsConnect = 11,
    /// A client has disconnected from the voice channel.
    ClientDisconnect = 13,
    /// Indicate which voice data the client wants to receive.
    MediaSinkWants = 15,
    /// A downgrade from the DAVE protocol is upcoming.
    DavePrepareTransition = 21,
    /// Execute a previously announced protocol transition.
    DaveExecuteTransition = 22,
    /// Acknowledge readiness previously announced transition.
    DaveTransitionReady = 23,
    /// A DAVE protocol version or group change is upcoming.
    DavePrepareEpoch = 24,
    /// Credential and public key for MLS external sender.
    DaveMlsExternalSender = 25,
    /// MLS Key Package for pending group member.
    DaveMlsKeyPackage = 26,
    /// MLS Proposals to be appended or revoked.
    DaveMlsProposals = 27,
    /// MLS Commit with optional MLS Welcome messages.
    DaveMlsCommitWelcome = 28,
    ///	MLS Commit to be processed for upcoming transition.
    DaveMlsAnnounceCommitTransition = 29,
    /// MLS Welcome to group for upcoming transition.
    DaveMlsWelcome = 30,
    ///	Flag invalid commit or welcome, request re-add.
    DaveMlsInvalidCommitWelcome = 31,
}

/// Voice close events codes.
///
/// See <https://docs.discord.com/developers/topics/opcodes-and-status-codes#voice-voice-close-event-codes>
#[discord_enum(u16)]
pub enum VoiceCloseCodes {
    /// You sent an invalid opcode.
    UnknownOpcode = 4_001,
    /// You sent an invalid payload in your identifying to the Gateway.
    FailedToDecode = 4_002,
    /// You sent a payload before identifying with the Gateway.
    NotAuthenticated = 4_003,
    /// The token you sent in your identify payload is incorrect.
    AuthenticationFailed = 4_004,
    /// You sent more than one identify payload. Stahp.
    AlreadyAuthenticated = 4_005,
    /// Your session is no longer valid.
    SessionNoLongerValid = 4_006,
    /// Your session has timed out.
    SessionTimeout = 4_009,
    /// We can’t find the server you’re trying to connect to.
    ServerNotFound = 4_011,
    /// We didn’t recognize the protocol you sent.
    UnknownProtocol = 4_012,
    /// Disconnect individual client (you were kicked, the main gateway session was dropped, etc.). Should not reconnect.
    Disconnected = 4_014,
    /// The server crashed. Our bad! Try resuming.
    VoiceServerCrashed = 4_015,
    /// We didn’t recognize your encryption.
    UnknownEncryptionMode = 4_016,
    /// This channel requires a client supporting E2EE via the DAVE Protocol.
    EndToEndEncryptionDaveProtocolRequired = 4_017,
    /// You sent a malformed request.
    BadRequest = 4_020,
    /// Disconnect due to rate limit exceeded. Should not reconnect.
    RateLimited = 4_021,
    /// Disconnect all clients due to call terminated (channel deleted, voice server changed, etc.). Should not reconnect.
    CallTerminated = 4_022,
}

impl VoiceCloseCodes {
    /// Whether the voice client may attempt to resume its session after this close.
    pub const fn can_resume(self) -> bool {
        matches!(
            self,
            VoiceCloseCodes::VoiceServerCrashed | Self::Unknown(..4000)
        )
    }

    /// A short, human readable description of the code.
    pub const fn description(self) -> &'static str {
        match self {
            Self::UnknownOpcode => "unknown opcode",
            Self::FailedToDecode => "failed to decode the payload",
            Self::NotAuthenticated => "not authenticated",
            Self::AuthenticationFailed => "authentication failed (invalid token)",
            Self::AlreadyAuthenticated => "already authenticated",
            Self::SessionNoLongerValid => "session no longer valid",
            Self::SessionTimeout => "session timed out",
            Self::ServerNotFound => "voice server not found",
            Self::UnknownProtocol => "unknown protocol",
            Self::Disconnected => "disconnected (kicked or main gateway session dropped)",
            Self::VoiceServerCrashed => "voice server crashed",
            Self::UnknownEncryptionMode => "unknown encryption mode",
            Self::EndToEndEncryptionDaveProtocolRequired => {
                "the channel requires a client supporting end-to-end encryption (DAVE)"
            }
            Self::BadRequest => "bad request",
            Self::RateLimited => "rate limited",
            Self::CallTerminated => "call terminated",
            Self::Unknown(_) => "unknown close code",
        }
    }
}

/// See <https://docs.discord.com/developers/topics/voice-connections#transport-encryption-and-sending-voice>
#[discord_str_enum]
pub enum VoiceEncryptionMode {
    /// AEAD AES256-GCM (RTP Size)
    #[value = "aead_aes256_gcm_rtpsize"]
    AeadAes256GcmRtpSize,
    /// AEAD XChaCha20 Poly1305 (RTP Size)
    #[value = "aead_xchacha20_poly1305_rtpsize"]
    AeadXChaCha20Poly1305RtpSize,
}

discord_bitflags!(
    /// Flags for the voice speaking state.
    ///
    /// See <https://discord.com/developers/docs/topics/voice-connections#speaking>
    pub struct VoiceSpeakingFlags: u8 {
        /// Normal transmission of voice audio.
        const MICROPHONE = 1 << 0;
        /// Transmission of context audio for video, no speaking indicator.
        const SOUNDSHARE = 1 << 1;
        /// Priority speaker, lowering audio of other speakers.
        const PRIORITY = 1 << 2;
    }
);

/// See <https://docs.discord.com/developers/topics/voice-connections#heartbeating>
#[discord_type]
pub struct VoiceHelloData {
    /// Voice gateway version.
    ///
    /// See <https://discord.com/developers/docs/topics/voice-connections#voice-gateway-versioning-gateway-versions>
    pub v: u8,
    /// See <https://docs.discord.com/developers/topics/voice-connections#heartbeating>
    pub heartbeat_interval: u64,
}

/// See <https://discord.com/developers/docs/topics/voice-connections#establishing-a-voice-websocket-connection>
#[discord_type]
pub struct VoiceReadyData {
    /// SSRC identifier.
    pub ssrc: u32,
    /// UDP IP.
    pub ip: String,
    /// UDP port.
    pub port: u16,
    /// Supported encryption modes.
    ///
    /// See <https://docs.discord.com/developers/topics/voice-connections#transport-encryption-modes>
    pub modes: Vec<VoiceEncryptionMode>,
}

/// See <https://discord.com/developers/docs/topics/voice-connections#heartbeating>
#[discord_type]
pub struct VoiceHeartbeatAckData {
    /// The integer nonce.
    pub t: u64,
}

/// See <https://docs.discord.com/developers/topics/voice-connections#transport-encryption-modes>
#[discord_type]
pub struct VoiceSessionDescriptionData {
    /// The encryption mode.
    pub mode: VoiceEncryptionMode,
    /// The secret key.
    pub secret_key: Vec<u8>,
    /// The selected DAVE protocol version.
    ///
    /// See <https://daveprotocol.com/#select_protocol_ack-4>
    pub dave_protocol_version: u8,
}

/// See <https://docs.discord.com/developers/topics/voice-connections#speaking>
#[discord_type]
pub struct VoiceSpeakingData {
    /// The speaking mode flags.
    pub speaking: VoiceSpeakingFlags,
    /// SSRC identifier.
    pub ssrc: u32,
    /// The user id.
    pub user_id: UserId,
}

/// See <https://daveprotocol.com/#clients_connect-11>
#[discord_type]
pub struct VoiceClientsConnectData {
    /// The connected user ids.
    pub user_ids: Vec<UserId>,
}

/// See <https://daveprotocol.com/#client_disconnect-13>
#[discord_type]
pub struct VoiceClientDisconnectData {
    /// The disconnected user id.
    pub user_id: UserId,
}

/// See <https://daveprotocol.com/#dave_protocol_prepare_transition-21>
#[discord_type]
pub struct VoiceDavePrepareTransitionData {
    /// The protocol version.
    pub protocol_version: u8,
    /// The transition id.
    pub transition_id: u16,
}

/// See <https://daveprotocol.com/#dave_protocol_execute_transition-22>
#[discord_type]
pub struct VoiceDaveExecuteTransitionData {
    /// The transition id.
    pub transition_id: u16,
}

/// See <https://daveprotocol.com/#dave_protocol_prepare_epoch-24>
#[discord_type]
pub struct VoiceDavePrepareEpochData {
    /// The protocol version.
    pub protocol_version: u8,
    /// The epoch id.
    pub epoch: u64,
}

/// See <https://discord.com/developers/docs/topics/voice-connections#establishing-a-voice-websocket-connection>
#[discord_type]
pub struct VoiceIdentifyData {
    /// The id of the server to connect to.
    pub server_id: GuildId,
    /// The id of the user to connect as.
    pub user_id: UserId,
    /// The session id.
    pub session_id: String,
    /// Voice connection token.
    pub token: String,
    /// The maximum DAVE protocol version supported.
    pub max_dave_protocol_version: Option<u8>,
}

/// See <https://docs.discord.com/developers/topics/voice-connections#heartbeating>
#[discord_type]
pub struct VoiceHeartbeatData {
    /// The integer nonce.
    pub t: u64,
    /// The last sequence number received.
    pub seq_ack: Option<i32>,
}

/// See <https://docs.discord.com/developers/topics/voice-connections#establishing-a-voice-udp-connection>
#[discord_type]
pub struct VoiceSelectProtocolData {
    /// The voice protocol.
    pub protocol: String,
    /// The data that goes with the protocol
    pub data: VoiceUdpProtocolData,
}

/// See <https://docs.discord.com/developers/topics/voice-connections#establishing-a-voice-udp-connection>
#[discord_type]
pub struct VoiceUdpProtocolData {
    /// External address.
    pub address: String,
    /// External UDP Port.
    pub port: u16,
    /// Selected mode.
    ///
    /// See <https://docs.discord.com/developers/topics/voice-connections#transport-encryption-modes>
    pub mode: VoiceEncryptionMode,
}

/// See <https://docs.discord.com/developers/topics/voice-connections#resuming-voice-connection>
#[discord_type]
pub struct VoiceResumeData {
    /// The id of the server to connect to.
    pub server_id: GuildId,
    /// The session id.
    pub session_id: String,
    /// Voice connection token.
    pub token: String,
    /// The last sequence number received.
    pub seq_ack: Option<i32>,
}

/// See <https://discord.com/developers/docs/topics/voice-connections#speaking>
#[discord_type]
pub struct VoiceSpeakingSendData {
    /// The speaking mode flags.
    pub speaking: VoiceSpeakingFlags,
    /// Voice delay.
    pub delay: u32,
    /// SSRC identifier.
    pub ssrc: u32,
}

/// See <https://docs.discord.com/developers/topics/voice-connections#media-sink-wants>
#[discord_type]
#[derive(Default)]
pub struct VoiceMediaSinkWantsData {
    /// The value used for every SSRC that is not in the payload.
    pub any: Option<u8>,
    /// The value for the user with this SSRC, as received in speaking payloads.
    #[serde(flatten)]
    pub ssrcs: HashMap<String, u8>,
}

/// See <https://daveprotocol.com/#dave_protocol_ready_for_transition-23>
#[discord_type]
pub struct VoiceDaveTransitionReadyData {
    /// The transition id.
    pub transition_id: u16,
}

/// See <https://daveprotocol.com/#dave_mls_invalid_commit_welcome-31>
#[discord_type]
pub struct VoiceDaveMlsInvalidCommitWelcomeData {
    /// The transition id.
    pub transition_id: u16,
}

#[derive(Debug, Clone)]
pub enum VoiceReceivePayload {
    Hello(VoiceHelloData),
    Ready(VoiceReadyData),
    HeartbeatAck(VoiceHeartbeatAckData),
    SessionDescription(VoiceSessionDescriptionData),
    Resumed,
    Speaking(VoiceSpeakingData),
    ClientsConnect(VoiceClientsConnectData),
    ClientDisconnect(VoiceClientDisconnectData),
    DavePrepareTransition(VoiceDavePrepareTransitionData),
    DaveExecuteTransition(VoiceDaveExecuteTransitionData),
    DavePrepareEpoch(VoiceDavePrepareEpochData),
    /// An opcode this crate doesn't handle, with its number.
    Unknown(u8),
}

/// A JSON frame received from the voice gateway.
#[derive(Debug, Clone)]
pub struct VoiceReceiveFrame {
    /// Sequence number, used for resuming sessions and heartbeats.
    pub seq: Option<i32>,
    pub payload: VoiceReceivePayload,
}

impl<'de> Deserialize<'de> for VoiceReceiveFrame {
    fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Raw {
            op: VoiceOpcodes,
            #[serde(default)]
            d: serde_json::Value,
            seq: Option<i32>,
        }

        fn data<T: serde::de::DeserializeOwned, E: serde::de::Error>(
            d: serde_json::Value,
        ) -> Result<T, E> {
            serde_json::from_value(d).map_err(E::custom)
        }

        let Raw { op, d, seq } = Raw::deserialize(deserializer)?;

        let payload = match op {
            VoiceOpcodes::Hello => VoiceReceivePayload::Hello(data(d)?),
            VoiceOpcodes::Ready => VoiceReceivePayload::Ready(data(d)?),
            VoiceOpcodes::HeartbeatAck => VoiceReceivePayload::HeartbeatAck(data(d)?),
            VoiceOpcodes::SessionDescription => VoiceReceivePayload::SessionDescription(data(d)?),
            VoiceOpcodes::Resumed => VoiceReceivePayload::Resumed,
            VoiceOpcodes::Speaking => VoiceReceivePayload::Speaking(data(d)?),
            VoiceOpcodes::ClientsConnect => VoiceReceivePayload::ClientsConnect(data(d)?),
            VoiceOpcodes::ClientDisconnect => VoiceReceivePayload::ClientDisconnect(data(d)?),
            VoiceOpcodes::DavePrepareTransition => {
                VoiceReceivePayload::DavePrepareTransition(data(d)?)
            }
            VoiceOpcodes::DaveExecuteTransition => {
                VoiceReceivePayload::DaveExecuteTransition(data(d)?)
            }
            VoiceOpcodes::DavePrepareEpoch => VoiceReceivePayload::DavePrepareEpoch(data(d)?),
            other => VoiceReceivePayload::Unknown(u8::from(other)),
        };

        Ok(Self { seq, payload })
    }
}

#[derive(Debug, Clone)]
pub enum VoiceSendPayload {
    Identify(VoiceIdentifyData),
    SelectProtocol(VoiceSelectProtocolData),
    Heartbeat(VoiceHeartbeatData),
    Resume(VoiceResumeData),
    Speaking(VoiceSpeakingSendData),
    MediaSinkWants(VoiceMediaSinkWantsData),
    DaveTransitionReady(VoiceDaveTransitionReadyData),
    DaveMlsInvalidCommitWelcome(VoiceDaveMlsInvalidCommitWelcomeData),
}

impl Serialize for VoiceSendPayload {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        fn frame<S: Serializer, T: Serialize>(
            serializer: S,
            op: VoiceOpcodes,
            d: &T,
        ) -> Result<S::Ok, S::Error> {
            let mut s = serializer.serialize_struct("VoiceSendPayload", 2)?;
            s.serialize_field("op", &op)?;
            s.serialize_field("d", d)?;
            s.end()
        }

        match self {
            Self::Identify(d) => frame(serializer, VoiceOpcodes::Identify, d),
            Self::SelectProtocol(d) => frame(serializer, VoiceOpcodes::SelectProtocol, d),
            Self::Heartbeat(d) => frame(serializer, VoiceOpcodes::Heartbeat, d),
            Self::Resume(d) => frame(serializer, VoiceOpcodes::Resume, d),
            Self::Speaking(d) => frame(serializer, VoiceOpcodes::Speaking, d),
            Self::MediaSinkWants(d) => frame(serializer, VoiceOpcodes::MediaSinkWants, d),
            Self::DaveTransitionReady(d) => frame(serializer, VoiceOpcodes::DaveTransitionReady, d),
            Self::DaveMlsInvalidCommitWelcome(d) => {
                frame(serializer, VoiceOpcodes::DaveMlsInvalidCommitWelcome, d)
            }
        }
    }
}

/// A binary received from the gateway(opcodes 25, 27, 29, 30).
///
/// See <https://docs.discord.com/developers/topics/opcodes-and-status-codes#voice>
#[derive(Debug, Clone)]
pub struct VoiceBinaryReceivedFrame {
    pub seq: u16,
    /// The opcode of the frame.
    pub opcode: u8,
    /// The raw content of the frame, to be read by the MLS library.
    pub payload: Bytes,
}

impl VoiceBinaryReceivedFrame {
    pub fn decode(mut bytes: Bytes) -> Option<Self> {
        if bytes.len() < 3 {
            return None;
        }
        let seq = bytes.get_u16();
        let opcode = bytes.get_u8();
        Some(Self {
            seq,
            opcode,
            payload: bytes,
        })
    }
}
