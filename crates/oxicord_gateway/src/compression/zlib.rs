use flate2::{Decompress, FlushDecompress};

use super::OUTPUT_GROWTH;
use crate::GatewayError;

/// Marker of the end of a payload, the `Z_SYNC_FLUSH`.
const SUFFIX: [u8; 4] = [0x00, 0x00, 0xff, 0xff];

pub(crate) struct ZlibDecoder {
    inflate: Decompress,
    /// Compressed bytes of a payload split over several messages.
    pending: Vec<u8>,
}

impl ZlibDecoder {
    pub(crate) fn new() -> Self {
        Self {
            inflate: Decompress::new(true),
            pending: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, chunk: &[u8], out: &mut Vec<u8>) -> Result<bool, GatewayError> {
        if self.pending.is_empty() {
            if !chunk.ends_with(&SUFFIX) {
                self.pending.extend_from_slice(chunk);
                return Ok(false);
            }
            inflate(&mut self.inflate, chunk, out)?;
            return Ok(true);
        }

        self.pending.extend_from_slice(chunk);
        if !self.pending.ends_with(&SUFFIX) {
            return Ok(false);
        }
        inflate(&mut self.inflate, &self.pending, out)?;
        self.pending.clear();
        Ok(true)
    }
}

fn inflate(
    inflate: &mut Decompress,
    mut input: &[u8],
    out: &mut Vec<u8>,
) -> Result<(), GatewayError> {
    out.clear();

    loop {
        if out.len() == out.capacity() {
            out.reserve(OUTPUT_GROWTH);
        }

        let (read_before, written_before) = (inflate.total_in(), out.len());
        inflate
            .decompress_vec(input, out, FlushDecompress::Sync)
            .map_err(|e| GatewayError::Decompress(e.to_string()))?;

        let read = (inflate.total_in() - read_before) as usize;
        input = &input[read..];

        // When the output buffer isn't full, everything has been flushed.
        let flushed = out.len() < out.capacity();
        if (input.is_empty() && flushed) || (read == 0 && out.len() == written_before) {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use flate2::{Compress, Compression, FlushCompress};

    use super::*;

    fn compress(compressor: &mut Compress, message: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(message.len() + 64);
        compressor
            .compress_vec(message, &mut out, FlushCompress::Sync)
            .unwrap();
        assert!(out.ends_with(&SUFFIX));
        out
    }

    #[test]
    fn messages_share_one_context() {
        let mut compressor = Compress::new(Compression::default(), true);
        let mut decoder = ZlibDecoder::new();
        let mut out = Vec::new();

        for i in 0..5 {
            let message = format!(r#"{{"op":0,"s":{i},"d":{{"content":"hello hello hello"}}}}"#);
            let compressed = compress(&mut compressor, message.as_bytes());

            assert!(decoder.push(&compressed, &mut out).unwrap());
            assert_eq!(out, message.as_bytes());
        }
    }

    #[test]
    fn message_split_over_several_frames() {
        let mut compressor = Compress::new(Compression::default(), true);
        let mut decoder = ZlibDecoder::new();
        let mut out = Vec::new();

        let message = "x".repeat(200_000) + " tail";
        let compressed = compress(&mut compressor, message.as_bytes());
        let (head, tail) = compressed.split_at(compressed.len() / 2);

        assert!(!decoder.push(head, &mut out).unwrap());
        assert!(decoder.push(tail, &mut out).unwrap());
        assert_eq!(out, message.as_bytes());
    }

    #[test]
    fn large_incompressible_message() {
        let mut compressor = Compress::new(Compression::default(), true);
        let mut decoder = ZlibDecoder::new();
        let mut out = Vec::new();

        let mut state = 0x2545_f491_4f6c_dd1du64;
        let message: String = (0..300_000)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                char::from(b'a' + (state % 26) as u8)
            })
            .collect();
        let compressed = compress(&mut compressor, message.as_bytes());

        assert!(decoder.push(&compressed, &mut out).unwrap());
        assert_eq!(out, message.as_bytes());
    }
}
