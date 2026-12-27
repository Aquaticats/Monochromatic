//! What:
//!  Reads an index file once,
//!  keeping both trailing hashes current and walking its entries and extensions.
//! Why:
//!  A whole-index judgement needs the SHA-1 and SHA-256 of a file of any size,
//!  its structure parsed as it is read,
//!  and only a fixed buffer held.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class DigestingReader { readByte(); readExact(n); skip(n); drain(); position; tail; }
//! ```

use sha1::{
    Digest,
    Sha1,
};
use sha2::Sha256;
use std::io::Read;

/// The bytes kept back so both possible trailing hashes can be checked.
pub(crate) const TRAILER_WINDOW: usize = 32;

/// The bytes the reader takes from the file at one read.
const READ_BUFFER_LENGTH: usize = 64 * 1024;

/// What:
///  A file reader that hashes every consumed byte and keeps only its last thirty-two bytes.
/// Why:
///  Both the SHA-1 and SHA-256 checksums can then be checked from one pass over a file of any size,
///  without holding the index in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DigestingReader { readByte(); readExact(n); skip(n); drain(); position; tail; }
/// ```
pub(crate) struct DigestingReader<'a> {
    /// The open file being read.
    file: &'a mut std::fs::File,
    /// The fixed read buffer.
    buffer: Vec<u8>,
    /// Where the unread part of `buffer` starts.
    start: usize,
    /// Where the unread part of `buffer` ends.
    end: usize,
    /// How many bytes the consumer has read.
    pub(crate) position: u64,
    /// Hash over every byte older than the rolling tail.
    pub(crate) sha1: Sha1,
    /// SHA-256 over every byte older than the rolling tail.
    pub(crate) sha256: Sha256,
    /// The last bytes read,
    /// in order.
    pub(crate) tail: [u8; TRAILER_WINDOW],
    /// How many bytes of `tail` hold read bytes.
    pub(crate) tail_len: usize,
}

impl<'a> DigestingReader<'a> {
    /// A reader over `file` with an empty window.
    pub(crate) fn new(file: &'a mut std::fs::File) -> DigestingReader<'a> {
        return DigestingReader {
            file,
            buffer: vec![0u8; READ_BUFFER_LENGTH],
            start: 0,
            end: 0,
            position: 0,
            sha1: Sha1::new(),
            sha256: Sha256::new(),
            tail: [0u8; TRAILER_WINDOW],
            tail_len: 0,
        };
    }

    /// Refills the buffer,
    /// answering whether any byte was read.
    pub(crate) fn fill_buffer(&mut self) -> std::io::Result<bool> {
        loop {
            match self.file.read(&mut self.buffer) {
                Ok(0) => return Ok(false),
                Ok(read) => {
                    self.start = 0;
                    self.end = read;
                    return Ok(true);
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
    }

    /// Consumes `count` bytes from the buffer and updates the hashes and window.
    pub(crate) fn consume(
        &mut self,
        count: usize,
    ) {
        let Self {
            buffer,
            start,
            position,
            sha1,
            sha256,
            tail,
            tail_len,
            ..
        } = self;
        let bytes: &[u8] = &buffer[*start..*start + count];
        feed_tail(sha1, sha256, tail, tail_len, bytes);
        *start += count;
        *position += count as u64;
    }

    /// Reads one byte,
    /// or nothing at the end of the file.
    pub(crate) fn next_byte(&mut self) -> std::io::Result<Option<u8>> {
        if self.start == self.end && !self.fill_buffer()? {
            return Ok(None);
        }
        let byte: u8 = self.buffer[self.start];
        self.consume(1);
        return Ok(Some(byte));
    }

    /// Fills `out`,
    /// answering false when the file ended first.
    pub(crate) fn read_exact_bytes(
        &mut self,
        out: &mut [u8],
    ) -> std::io::Result<bool> {
        let mut written: usize = 0;
        while written < out.len() {
            if self.start == self.end && !self.fill_buffer()? {
                return Ok(false);
            }
            let take: usize = (self.end - self.start).min(out.len() - written);
            out[written..written + take]
                .copy_from_slice(&self.buffer[self.start..self.start + take]);
            self.consume(take);
            written += take;
        }
        return Ok(true);
    }

    /// Skips `mut count` bytes,
    /// answering false when the file ended first.
    pub(crate) fn skip(
        &mut self,
        mut count: u64,
    ) -> std::io::Result<bool> {
        while count > 0 {
            if self.start == self.end && !self.fill_buffer()? {
                return Ok(false);
            }
            let available: u64 = (self.end - self.start) as u64;
            let take: usize = usize::try_from(count.min(available)).unwrap_or(available as usize);
            self.consume(take);
            count -= take as u64;
        }
        return Ok(true);
    }

    /// Consumes through the next NUL byte and answers how many bytes stood before it.
    pub(crate) fn skip_until_nul(&mut self) -> std::io::Result<Option<u64>> {
        let mut before: u64 = 0;
        loop {
            if self.start == self.end && !self.fill_buffer()? {
                return Ok(None);
            }
            let slice: &[u8] = &self.buffer[self.start..self.end];
            if let Some(found) = slice.iter().position(|byte| return *byte == 0) {
                self.consume(found + 1);
                return Ok(Some(before + found as u64));
            }
            let take: usize = self.end - self.start;
            self.consume(take);
            before += take as u64;
        }
    }

    /// Consumes through the next NUL byte and appends every byte before it to `out`.
    pub(crate) fn read_until_nul_collect(
        &mut self,
        out: &mut Vec<u8>,
    ) -> std::io::Result<Option<u64>> {
        let mut before: u64 = 0;
        loop {
            if self.start == self.end && !self.fill_buffer()? {
                return Ok(None);
            }
            let slice: &[u8] = &self.buffer[self.start..self.end];
            if let Some(found) = slice.iter().position(|byte| return *byte == 0) {
                out.extend_from_slice(&slice[..found]);
                self.consume(found + 1);
                return Ok(Some(before + found as u64));
            }
            let take: usize = slice.len();
            out.extend_from_slice(slice);
            self.consume(take);
            before += take as u64;
        }
    }

    /// Reads the rest of the file into the hashes and window.
    pub(crate) fn drain(&mut self) -> std::io::Result<()> {
        loop {
            if self.start == self.end && !self.fill_buffer()? {
                return Ok(());
            }
            let take: usize = self.end - self.start;
            self.consume(take);
        }
    }
}

/// Feeds `bytes` into both hashes and keeps the last thirty-two bytes in `tail`.
fn feed_tail(
    sha1: &mut Sha1,
    sha256: &mut Sha256,
    tail: &mut [u8; TRAILER_WINDOW],
    tail_len: &mut usize,
    bytes: &[u8],
) {
    if bytes.is_empty() {
        return;
    }
    let mut rest: &[u8] = bytes;
    if *tail_len < TRAILER_WINDOW {
        let take: usize = (TRAILER_WINDOW - *tail_len).min(rest.len());
        tail[*tail_len..*tail_len + take].copy_from_slice(&rest[..take]);
        *tail_len += take;
        rest = &rest[take..];
        if rest.is_empty() {
            return;
        }
    }
    let count: usize = rest.len();
    if count < TRAILER_WINDOW {
        sha1.update(&tail[..count]);
        sha256.update(&tail[..count]);
        tail.copy_within(count.., 0);
        tail[TRAILER_WINDOW - count..].copy_from_slice(rest);
    } else {
        sha1.update(&tail[..]);
        sha256.update(&tail[..]);
        let middle: usize = count - TRAILER_WINDOW;
        if middle > 0 {
            sha1.update(&rest[..middle]);
            sha256.update(&rest[..middle]);
        }
        tail.copy_from_slice(&rest[middle..]);
    }
}
