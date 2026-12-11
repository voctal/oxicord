use zstd::stream::raw::{Decoder, InBuffer, Operation, OutBuffer};

use super::OUTPUT_GROWTH;
use crate::GatewayError;

pub(crate) struct ZstdDecoder {
    decoder: Decoder<'static>,
}

impl ZstdDecoder {
    pub(crate) fn new() -> Self {
        Self {
            decoder: Decoder::new().expect("failed to create the zstd decoder"),
        }
    }

    /// Every websocket message is a whole gateway payload, but the
    /// stream itself is never ended, so the decoder is kept between messages.
    pub(crate) fn push(&mut self, chunk: &[u8], out: &mut Vec<u8>) -> Result<bool, GatewayError> {
        out.clear();
        let mut input = InBuffer::around(chunk);

        loop {
            if out.len() == out.capacity() {
                out.reserve(OUTPUT_GROWTH);
            }

            let position = out.len();
            let mut output = OutBuffer::around_pos(out, position);
            self.decoder
                .run(&mut input, &mut output)
                .map_err(|e| GatewayError::Decompress(e.to_string()))?;
            let full = output.pos() == output.capacity();

            if input.pos() == chunk.len() && !full {
                return Ok(true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zstd::stream::write::Encoder;

    use super::*;

    #[test]
    fn messages_share_one_context() {
        let mut encoder = Encoder::new(Vec::new(), 3).unwrap();
        let mut decoder = ZstdDecoder::new();
        let mut out = Vec::new();

        for i in 0..5 {
            let message = format!(r#"{{"op":0,"s":{i},"d":{{"content":"hello hello hello"}}}}"#);
            encoder.write_all(message.as_bytes()).unwrap();
            encoder.flush().unwrap();
            let compressed = std::mem::take(encoder.get_mut());

            assert!(decoder.push(&compressed, &mut out).unwrap());
            assert_eq!(out, message.as_bytes());
        }
    }

    #[test]
    fn large_message() {
        let mut encoder = Encoder::new(Vec::new(), 3).unwrap();
        let mut decoder = ZstdDecoder::new();
        let mut out = Vec::new();

        let mut state = 0x2545_f491_4f6c_dd1du64;
        let message: String = (0..400_000)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                char::from(b'a' + (state % 26) as u8)
            })
            .collect();
        encoder.write_all(message.as_bytes()).unwrap();
        encoder.flush().unwrap();
        let compressed = std::mem::take(encoder.get_mut());

        assert!(decoder.push(&compressed, &mut out).unwrap());
        assert_eq!(out, message.as_bytes());
    }
}
