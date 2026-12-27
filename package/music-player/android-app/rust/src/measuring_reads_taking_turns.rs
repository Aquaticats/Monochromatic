//! A file whose reads take a turn first and keep it while the reader keeps asking:
//! the reader-side wrapper of the measuring reads.
//! The order itself lives in the sibling file `measuring_reads_take_turns.rs`.

/// Import the turns whose methods this wrapper calls.
/// What:
///     `ReadingTurns` is the shared order of the measuring reads;
///     `Turn` is the guard one reader holds.
///     Their siblings are `Heard`,
/// the sign that a playing song is read,
/// and `TakingTurns`,
/// this wrapper.
/// Why:
///     A read asks the turns to begin,
/// keeps the turn while it keeps asking,
/// and marks its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadingTurns, Turn } from './measuring_reads_take_turns';
/// ```
use super::{
    ReadingTurns,
    Turn,
};
/// Import the drive a held file reads pieces through and its stamp.
/// What:
///     `Drive` is what a held file reads pieces through;
///     `Stamp` is a file's size and time of change.
///     Their sibling is `HeldFile`,
/// which reads a file ahead through a `Drive`.
/// Why:
///     This wrapper forwards `stamp` and reads pieces at a place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Drive, Stamp } from 'monochromatic-file-read-ahead';
/// ```
use monochromatic_file_read_ahead::{
    Drive,
    Stamp,
};
/// Import Rust's reading and seeking interfaces.
/// What:
///     `Read` reads bytes into a buffer;
///     `Seek` moves the place;
///     `SeekFrom` names where to move from.
///     Their sibling is `BufRead`,
/// which reads lines.
/// Why:
///     The wrapper forwards both a decoder's reads and its seeks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.readSync and fs.readSync with a position
/// ```
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Import shared ownership.
/// What:
///     `Arc` shares the one turns value between the reader threads.
///     Its sibling is `Rc`,
/// which stays on one thread.
/// Why:
///     Every wrapped file of the process takes turns from the same shared value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared object references
/// ```
use std::sync::Arc;
/// Import the decoder library's view of a byte stream.
/// What:
///     `MediaSource` is what the decoder reads and seeks in and asks its length.
///     Its sibling is `Read`,
/// which reads bytes without a length.
/// Why:
///     The wrapped file must still be accepted by the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.FileHandle combines reading, seeking and stat
/// ```
use symphonia::core::io::MediaSource;

/// A file whose reads take a turn first and keep it while the reader keeps asking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TakingTurns<F> {
///   file: F;
///   turns: ReadingTurns;
///   held: Turn | undefined;
/// }
/// ```
pub(crate) struct TakingTurns<F> {
    /// The file that is read.
    file: F,
    /// The turns its reads take.
    turns: Arc<ReadingTurns>,
    /// The turn this reader holds between its reads.
    held: Option<Turn>,
}

/// Making one.
impl<F> TakingTurns<F> {
    /// `file`,
    /// read in `turns`,
    /// with no turn held yet.
    pub(crate) fn new(
        file: F,
        turns: Arc<ReadingTurns>,
    ) -> Self {
        return Self {
            file,
            turns,
            held: None,
        };
    }
}

/// The reading of a file that a decoder reads directly.
impl<F: Read> Read for TakingTurns<F> {
    /// One read of the file,
    /// in a turn.
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        // What:     `begin_read` takes or renews the shared turn before the bytes are read.
        // Why:      what is heard goes first and one measuring song asks the drive at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.turns.beginRead(this.held);
        // ```
        self.turns.begin_read(&mut self.held);
        let result = self.file.read(into);
        self.turns.end_read(&self.held);
        return result;
    }
}

/// Seeking asks the drive for nothing,
/// so it takes no turn.
impl<F: Seek> Seek for TakingTurns<F> {
    /// Moves the place.
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> std::io::Result<u64> {
        return self.file.seek(to);
    }
}

/// What the decoder asks of a stream beyond reading and seeking.
impl<F: MediaSource> MediaSource for TakingTurns<F> {
    /// Whether the file can be jumped in.
    fn is_seekable(&self) -> bool {
        return self.file.is_seekable();
    }

    /// The file's length.
    fn byte_len(&self) -> Option<u64> {
        return self.file.byte_len();
    }
}

/// The reading of a file that is read ahead into memory.
impl<F: Drive> Drive for TakingTurns<F> {
    /// The file's size and time of change,
    /// which is not a read of its bytes.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return self.file.stamp();
    }

    /// One read at a place,
    /// in a turn.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        self.turns.begin_read(&mut self.held);
        let result = self.file.read_at(offset, into);
        self.turns.end_read(&self.held);
        self.held = None;
        return result;
    }
}
