//! Discord's `zlib-stream` transport compression.

use flate2::{Decompress, FlushDecompress, Status};

/// Each payload ends with these bytes, which a flush writes.
const SUFFIX: [u8; 4] = [0, 0, 0xff, 0xff];

/// One connection's stream. A payload may refer back to the ones before it.
pub(crate) struct Inflater {
    stream: Decompress,
    pending: Vec<u8>,
    limit: usize,
}

pub(crate) enum Inflated {
    /// The payload goes on in the next frame.
    Partial,
    Payload(Vec<u8>),
    /// It is over the limit, and has this many bytes.
    TooLarge(usize),
}

impl Inflater {
    pub fn new(limit: usize) -> Inflater {
        Inflater { stream: Decompress::new(true), pending: Vec::new(), limit }
    }

    /// Takes one binary frame. After an error, the stream can't go on.
    pub fn push(&mut self, frame: &[u8]) -> Result<Inflated, &'static str> {
        if self.pending.len() + frame.len() > self.limit {
            return Err("a compressed payload is too large");
        }
        self.pending.extend_from_slice(frame);
        if !self.pending.ends_with(&SUFFIX) {
            return Ok(Inflated::Partial);
        }

        let (mut payload, mut size, mut input) = (Vec::new(), 0, &self.pending[..]);
        let mut chunk = vec![0; 32 * 1024];
        loop {
            let (read_before, written_before) = (self.stream.total_in(), self.stream.total_out());
            let status = self
                .stream
                .decompress(input, &mut chunk, FlushDecompress::Sync)
                .map_err(|_| "a compressed payload is damaged")?;
            let read = (self.stream.total_in() - read_before) as usize;
            let written = (self.stream.total_out() - written_before) as usize;
            input = &input[read..];
            size += written;
            // What is too large is still read, since later payloads may refer to it. But it isn't kept.
            if size <= self.limit {
                payload.extend_from_slice(&chunk[..written]);
            } else {
                payload = Vec::new();
            }
            match status {
                Status::StreamEnd => return Err("the compressed stream ended"),
                _ if input.is_empty() && written < chunk.len() => break,
                _ if read == 0 && written == 0 => return Err("a compressed payload is damaged"),
                _ => {}
            }
        }
        self.pending.clear();
        Ok(if size > self.limit { Inflated::TooLarge(size) } else { Inflated::Payload(payload) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compress, Compression, FlushCompress};

    fn deflate(stream: &mut Compress, text: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(text.len() + 1024);
        stream.compress_vec(text, &mut out, FlushCompress::Sync).unwrap();
        out
    }

    fn payload(result: Result<Inflated, &str>) -> Vec<u8> {
        match result {
            Ok(Inflated::Payload(payload)) => payload,
            _ => panic!("there is no payload"),
        }
    }

    #[test]
    fn shares_one_stream_and_joins_frames() {
        let (mut deflater, mut inflater) = (Compress::new(Compression::default(), true), Inflater::new(1 << 20));
        let large: Vec<u8> = (0..200_000u32).flat_map(|n| (n.wrapping_mul(2_654_435_761) >> 20).to_string().into_bytes()).collect();
        for text in [&b"{\"op\":10}"[..], b"{\"op\":10}", b"", &large[..], b"{\"op\":11}"] {
            let bytes = deflate(&mut deflater, text);
            let (first, second) = bytes.split_at(bytes.len() / 2);
            if !first.is_empty() && !first.ends_with(&SUFFIX) {
                assert!(matches!(inflater.push(first), Ok(Inflated::Partial)));
                assert!(payload(inflater.push(second)) == text);
            } else {
                assert!(payload(inflater.push(&bytes)) == text);
            }
        }
    }

    #[test]
    fn a_bomb_is_dropped_and_the_stream_goes_on() {
        let (mut deflater, mut inflater) = (Compress::new(Compression::best(), true), Inflater::new(100_000));
        let bomb = deflate(&mut deflater, &vec![b' '; 50_000_000]);
        assert!(bomb.len() < 100_000);
        assert!(matches!(inflater.push(&bomb), Ok(Inflated::TooLarge(50_000_000))));
        assert!(payload(inflater.push(&deflate(&mut deflater, b"{}"))) == b"{}");
    }

    #[test]
    fn damage_is_an_error() {
        assert!(Inflater::new(1000).push(b"not zlib\x00\x00\xff\xff").is_err());
        assert!(Inflater::new(10).push(&[0; 11]).is_err());
    }
}
