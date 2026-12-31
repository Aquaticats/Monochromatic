//! Keep short header reads and backwards steps inside one buffer.
//! File details owns the handle for one query.
//! The file can be revisited,
//! but its offsets and length belong only to that query.

use std::io::{
    self,
    BufReader,
    Read,
    Seek,
    SeekFrom,
};

/// The previous MP3 reader fetched 1,196 bytes from each player fixture.
/// Two 512-byte reads fit with the 160-byte ID3v1 and APE footer probe.
/// A larger request can bypass the buffer.
const HEADER_BYTES: usize = 512;

/// Track the logical position so the container readers can ask where
/// they are without a system call.
/// BufReader owns and refills the bytes.
pub(super) struct HeaderInput<R> {
    input: BufReader<R>,
    position: u64,
    length: Option<u64>,
}

impl<R: Read + Seek> HeaderInput<R> {
    /// Use the file start even when the caller lends a previously used handle.
    pub(super) fn open(mut source: R) -> io::Result<Self> {
        source.rewind()?;
        return Ok(Self {
            input: BufReader::with_capacity(HEADER_BYTES, source),
            position: 0,
            length: None,
        });
    }
}

impl<R: Read> Read for HeaderInput<R> {
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> io::Result<usize> {
        let count = self.input.read(bytes)?;
        self.position = self
            .position
            .checked_add(count as u64)
            .ok_or(io::ErrorKind::InvalidData)?;
        return Ok(count);
    }
}

impl<R: Read + Seek> Seek for HeaderInput<R> {
    /// What:
    /// Convert a seek into a relative step when the distance fits.
    /// Why:
    /// An ordinary BufReader seek discards even the bytes just read by
    /// the signature probe.
    /// Its relative operation retains nearby bytes.
    /// In TypeScript,
    /// `if (target !== position) moveBy(target - position)`.
    fn seek(
        &mut self,
        request: SeekFrom,
    ) -> io::Result<u64> {
        let target = match request {
            SeekFrom::Start(pos) => Some(pos),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            SeekFrom::End(delta) => self
                .length
                .and_then(|len| return len.checked_add_signed(delta)),
        };
        if let Some(position) = target {
            if position == self.position {
                return Ok(position);
            }
            let distance = i128::from(position) - i128::from(self.position);
            if let Ok(delta) = i64::try_from(distance) {
                self.input.seek_relative(delta)?;
                self.position = position;
                return Ok(position);
            }
        }
        let position = self.input.seek(request)?;
        if let SeekFrom::End(delta) = request {
            self.length = u64::try_from(i128::from(position) - i128::from(delta)).ok();
        }
        self.position = position;
        return Ok(position);
    }
}

#[cfg(test)]
#[path = "header_input_tests.rs"]
mod tests;
