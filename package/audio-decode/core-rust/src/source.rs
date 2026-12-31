//! Media handles shared by the player and its peak meter.
//! A provider may give Android a pipe.
//! Keep just the recent bytes a format
//! reader needs to revisit while inspecting headers,
//! with no seek on that pipe.

use crate::playback::Access;
use std::{
    collections::VecDeque,
    fs::File,
    io::{
        self,
        Cursor,
        ErrorKind,
        Read,
        Seek,
        SeekFrom,
    },
};

/// A player can move its owned handle between workers.
/// A provider can decline
/// random access or omit the file length independently of the other property.
pub trait MediaSource: Read + Seek + Send + Sync {
    fn is_seekable(&self) -> bool;
    fn byte_len(&self) -> Option<u64>;
}

impl MediaSource for File {
    fn is_seekable(&self) -> bool {
        return match self.metadata() {
            Ok(metadata) => metadata.is_file(),
            Err(_) => false,
        };
    }

    fn byte_len(&self) -> Option<u64> {
        let Ok(metadata) = self.metadata() else {
            return None;
        };
        if !metadata.is_file() {
            return None;
        }
        return Some(metadata.len());
    }
}

impl<T: AsRef<[u8]> + Send + Sync> MediaSource for Cursor<T> {
    fn is_seekable(&self) -> bool {
        return true;
    }

    fn byte_len(&self) -> Option<u64> {
        return Some(self.get_ref().as_ref().len() as u64);
    }
}

/// What:
/// Select the shared format reader's access mode without reading bytes.
/// Why:
/// Rewinding a prefix is essential even on an unseekable provider.
/// A held source also avoids an end seek but already has its own byte cache.
/// In TypeScript,
/// `return [seekable ? file : replayWindow(file), access]`.
pub fn prepare(
    input: Box<dyn MediaSource>,
    partial: bool,
) -> (Box<dyn MediaSource>, Access) {
    if !input.is_seekable() {
        return (Box::new(Window::new(input)), Access::Held);
    }
    let mode = if partial {
        Access::Held
    } else {
        Access::Complete
    };
    return (input, mode);
}

/// Keep the previous player's 64 KiB stream cache.
/// Its pinned
/// symphonia-core/src/io/media_source_stream.rs used this capacity for pipes.
/// The newest half of the old buffer could be occupied by one speculative
/// read.
/// Here the whole window remains available for requested bytes.
pub const REPLAY_BYTES: usize = 64 * 1024;

/// Absolute byte positions of the logical cursor and the consumed pipe prefix.
/// The deque stores [consumed - bytes.len(),
/// consumed).
struct Window {
    input: Box<dyn MediaSource>,
    bytes: VecDeque<u8>,
    position: u64,
    consumed: u64,
    end: Option<u64>,
}

impl Window {
    fn new(input: Box<dyn MediaSource>) -> Self {
        return Self {
            end: input.byte_len(),
            input,
            bytes: VecDeque::with_capacity(REPLAY_BYTES),
            position: 0,
            consumed: 0,
        };
    }

    fn receive(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        let count = self.input.read(output)?;
        if count == 0 {
            self.end = Some(self.consumed);
            return Ok(0);
        }
        let Some(next) = self.consumed.checked_add(count as u64) else {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "stream position overflow",
            ));
        };
        self.consumed = next;
        let kept = count.min(REPLAY_BYTES);
        let oldest = self.bytes.len().saturating_sub(REPLAY_BYTES - kept);
        self.bytes.drain(..oldest);
        self.bytes.extend(&output[count - kept..count]);
        return Ok(count);
    }

    /// Jumping over an unknown tag does not require reading it into memory.
    /// A short source ends naturally and a cancelled read leaves the cursor
    /// pending at the same requested position.
    fn skip_forward(&mut self) -> io::Result<bool> {
        // One eighth of the cache is enough to discard a window in eight reads.
        let mut block = [0; REPLAY_BYTES / 8];
        while self.consumed < self.position {
            let wanted = (self.position - self.consumed).min(block.len() as u64) as usize;
            if self.receive(&mut block[..wanted])? == 0 {
                return Ok(false);
            }
        }
        return Ok(true);
    }
}

impl MediaSource for Window {
    fn is_seekable(&self) -> bool {
        return false;
    }

    fn byte_len(&self) -> Option<u64> {
        return self.end;
    }
}

impl Read for Window {
    fn read(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        if output.is_empty() {
            return Ok(0);
        }
        if self.position < self.consumed {
            let offset = self.bytes.len() - (self.consumed - self.position) as usize;
            let (first, second) = self.bytes.as_slices();
            let mut cached = if offset < first.len() {
                &first[offset..]
            } else {
                &second[offset - first.len()..]
            };
            let count = cached.read(output)?;
            self.position += count as u64;
            return Ok(count);
        }
        if self.position > self.consumed && !self.skip_forward()? {
            return Ok(0);
        }
        let count = self.receive(output)?;
        self.position = self.consumed;
        return Ok(count);
    }
}

impl Seek for Window {
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> io::Result<u64> {
        let target = match to {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            SeekFrom::End(delta) => {
                let Some(end) = self.end else {
                    return Err(io::Error::new(
                        ErrorKind::Unsupported,
                        "the end of the stream is unknown",
                    ));
                };
                end.checked_add_signed(delta)
            }
        };
        let Some(target) = target else {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "seek outside the stream",
            ));
        };
        if target < self.consumed - self.bytes.len() as u64 {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "the provider cannot replay that part of the stream",
            ));
        }
        self.position = target;
        return Ok(target);
    }
}

#[cfg(test)]
#[path = "source_tests.rs"]
mod tests;
