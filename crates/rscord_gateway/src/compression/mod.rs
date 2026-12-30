#[cfg(feature = "zlib")]
mod zlib;
#[cfg(feature = "zstd")]
mod zstd;

use crate::GatewayError;

/// The transport compression of a gateway connection.
///
/// <https://docs.discord.com/developers/events/gateway#transport-compression>
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Compression {
    /// Payloads are sent uncompressed.
    None,
    /// Needs the `zlib` feature.
    #[cfg(feature = "zlib")]
    Zlib,
    /// Needs the `zstd` feature.
    #[cfg(feature = "zstd")]
    Zstd,
}

impl Compression {
    /// The best algorithm enabled by the crate features.
    pub const fn best() -> Self {
        #[cfg(feature = "zstd")]
        return Self::Zstd;
        #[cfg(all(feature = "zlib", not(feature = "zstd")))]
        return Self::Zlib;
        #[cfg(not(any(feature = "zlib", feature = "zstd")))]
        return Self::None;
    }

    /// The value of the `compress` query parameter.
    pub(crate) const fn query_value(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            #[cfg(feature = "zlib")]
            Self::Zlib => Some("zlib-stream"),
            #[cfg(feature = "zstd")]
            Self::Zstd => Some("zstd-stream"),
        }
    }
}

impl Default for Compression {
    fn default() -> Self {
        Self::best()
    }
}

/// The decompression state of one connection.
pub(crate) enum Decompressor {
    #[cfg(feature = "zlib")]
    Zlib(zlib::ZlibDecoder),
    #[cfg(feature = "zstd")]
    Zstd(zstd::ZstdDecoder),
}

impl Decompressor {
    pub(crate) fn new(compression: Compression) -> Option<Self> {
        match compression {
            Compression::None => None,
            #[cfg(feature = "zlib")]
            Compression::Zlib => Some(Self::Zlib(zlib::ZlibDecoder::new())),
            #[cfg(feature = "zstd")]
            Compression::Zstd => Some(Self::Zstd(zstd::ZstdDecoder::new())),
        }
    }

    /// Feeds a binary websocket message. Returns whether `out` holds a
    /// complete gateway payload, which replaces what it contained.
    pub(crate) fn push(&mut self, chunk: &[u8], out: &mut Vec<u8>) -> Result<bool, GatewayError> {
        #[cfg(not(any(feature = "zlib", feature = "zstd")))]
        {
            let _ = (chunk, out);
            match *self {}
        }

        #[cfg(any(feature = "zlib", feature = "zstd"))]
        match self {
            #[cfg(feature = "zlib")]
            Self::Zlib(decoder) => decoder.push(chunk, out),
            #[cfg(feature = "zstd")]
            Self::Zstd(decoder) => decoder.push(chunk, out),
        }
    }
}

/// How much size is added to the output buffer when it becomes full.
#[cfg(any(feature = "zlib", feature = "zstd"))]
const OUTPUT_GROWTH: usize = 16 * 1024;
