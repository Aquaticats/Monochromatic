//! Moves a held reader's place and moves the leading reader's window of pieces.

/// Import the held reader whose place moves.
use super::HeldReader;
/// Import the standard I/O seeking and error types.
use std::io::{
    Error,
    ErrorKind,
    Seek,
    SeekFrom,
};

/// What:
///     `impl Seek for HeldReader` moves the place.
/// Why:
///     Parsers of file formats jump in a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// seek(to: { start: number } | { end: number } | { current: number }): number
/// ```
impl Seek for HeldReader {
    /// Moves the place;
    /// the leading reader takes what is read ahead with it.
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> std::io::Result<u64> {
        // `match` picks the branch by the variant of `to` and takes its number out.
        let target = match to {
            SeekFrom::Start(offset) => Some(offset),
            // `checked_add_signed` answers `None` instead of wrapping around.
            SeekFrom::End(offset) => self.size()?.checked_add_signed(offset),
            SeekFrom::Current(offset) => self.at.checked_add_signed(offset),
        };
        let Some(place) = target else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "seek before the start of the file",
            ));
        };
        self.at = place;
        if self.leading {
            let shared = &self.file.handle.shared;
            // `move_leading` says whether the place is now in another piece: only then is there news.
            if shared.lock().move_leading(place) {
                shared.moved.notify_all();
            }
        }
        return Ok(place);
    }
}
