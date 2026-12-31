//! Recover the FLAC sample clock when an encoder could not patch STREAMINFO.
//! RFC 9639 sections 8.2 and 9 permit a zero total sample count.
//! Each physical
//! frame still gives its absolute sample position and its own block length.

use super::{
    StreamInfo,
    header::crc16,
    metadata::{
        MAX_ENCODED,
        MAX_HEADER,
    },
};
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

impl StreamInfo {
    /// What:
    /// Read a bounded suffix of a complete FLAC file and restore its cursor.
    /// Why:
    /// FFmpeg writing a FLAC to a pipe cannot seek back and publish a total.
    /// A shorter final block contributes only its actual sample count.
    /// A frame with an invalid header or footer cannot establish a duration.
    /// The caller supplies the offset of the first compressed frame.
    ///
    /// # Errors
    /// Propagates I/O errors,
    /// including cancellation.
    /// If the device cannot
    /// seek from the end,
    /// the sample count can still be learned during playback.
    ///
    /// In TypeScript,
    /// `return header.samplePosition + header.blockLength`.
    pub fn frames_in_file(
        self,
        input: &mut (impl Read + Seek),
        first: u64,
    ) -> io::Result<Option<u64>> {
        if self.total != 0 {
            return Ok(Some(self.total));
        }
        let saved = input.stream_position()?;
        let measured = self.last_frame(input, first);
        input.seek(SeekFrom::Start(saved))?;
        return measured;
    }

    fn last_frame(
        self,
        input: &mut (impl Read + Seek),
        first: u64,
    ) -> io::Result<Option<u64>> {
        let physical = match input.seek(SeekFrom::End(0)) {
            Ok(end) => end,
            Err(error) if error.kind() == ErrorKind::Unsupported => return Ok(None),
            Err(error) => return Err(error),
        };
        let end = crate::prefix::trailing_start(input, first, physical)?;
        let limit = end.saturating_sub(first).min(MAX_ENCODED as u64) as usize;
        // Start at one uncompressed block and grow only when the last
        // frame extends beyond it. A full-size verbatim block also has a
        // frame header, one header per channel and a two-byte footer.
        let width = usize::from(self.bits_per_sample).div_ceil(8);
        let channel = usize::from(self.max_block) * width + 1;
        let raw = MAX_HEADER + usize::from(self.channels) * channel + size_of::<u16>();
        let mut length = raw.min(limit);
        let mut bytes = Vec::new();
        loop {
            bytes
                .try_reserve(length - bytes.len())
                .map_err(io::Error::other)?;
            bytes.resize(length, 0);
            input.seek(SeekFrom::Start(end - length as u64))?;
            input.read_exact(&mut bytes)?;
            // Search from the footer backwards. Every complete preceding FLAC
            // frame has zero CRC residue, so the most recent valid header wins.
            for (at, &byte) in bytes.iter().enumerate().rev() {
                if byte != 0xff {
                    continue;
                }
                let frame = &bytes[at..];
                let Ok(header) = self.checked_header(frame) else {
                    continue;
                };
                if frame.len() <= header.header_bytes + size_of::<u16>() {
                    continue;
                }
                if crc16(frame) != 0 {
                    return Ok(None);
                }
                return Ok(Some(self.position(header) + u64::from(header.samples)));
            }
            if length == limit {
                return Ok(None);
            }
            length = (length * 2).min(limit);
        }
    }
}
