//! Makes the reads of a measuring thread wait their turn,
//! one small piece at a time.
//!
//! `decode::open` and the length probe wrap every file with [`source`].
//! On a thread that measures,
//! each read first waits;
//! on every other thread the file is handed back unchanged.

/// The turns a measuring thread waits for.
use super::reading_turns::{
    ReadingTurns,
    Turn,
};
/// Import the trait a byte source of the decoder library implements.
/// What:
///     `symphonia` is the pure Rust audio decoding library the player decodes with;
///     `MediaSource` is its interface for something bytes can be read and sought in.
/// Why:
///     The wrapper must be accepted wherever a file is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RandomAccessSource } from './decoder-library';
/// ```
use monochromatic_audio_decode::source::MediaSource;
/// Import per-thread storage.
/// What:
///     `RefCell` lets a value be changed through a shared handle,
/// checked while running.
/// Why:
///     Each thread has its own slot saying whether it measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: AsyncLocalStorage is the nearest thing.
/// ```
use std::cell::RefCell;
/// Import the reading and seeking traits.
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Import shared ownership.
use std::sync::Arc;

/// What a measuring thread waits for.
#[derive(Clone)]
enum Pace {
    /// Only the sign that what is heard goes first:
    /// the thread that looks up lengths.
    /// The turns,
    /// asked only for their sign.
    StepAside(
        /// The value this variant carries.
        Arc<ReadingTurns>,
    ),
    /// The sign and its own turn:
    /// a reader.
    /// The reader's own turn.
    Reader(
        /// The value this variant carries.
        Arc<Turn>,
    ),
}

// What:     `thread_local!` declares one variable per thread; `RefCell<Option<Pace>>` is empty or a pace.
// Why:      The decoder is opened far from the sweep, and only measuring threads must wait.
thread_local! {
    static PACE: RefCell<Option<Pace>> = const { RefCell::new(None) };
}

/// From now on this thread's files wait while something is to be heard.
pub(super) fn step_aside(turns: Arc<ReadingTurns>) {
    PACE.set(Some(Pace::StepAside(turns)));
}

/// From now on this thread's files also wait for `turn`;
/// returns the turn to use before other requests.
pub(super) fn read_in_turn(turn: Turn) -> Arc<Turn> {
    let held: Arc<Turn> = Arc::new(turn);
    PACE.set(Some(Pace::Reader(Arc::clone(&held))));
    return held;
}

/// Ends this thread's pace,
/// which gives its turn back.
pub(super) fn leave() {
    PACE.set(None);
}

/// Wraps a file so that a measuring thread's reads wait.
pub(crate) fn source<File: MediaSource + 'static>(file: File) -> Box<dyn MediaSource> {
    // What:     `with_borrow` lends the thread's slot to the closure; `.clone()` copies the handle out.
    // Why:      Only a thread with a pace needs the wrapper.
    let found: Option<Pace> = PACE.with_borrow(Clone::clone);
    // What:     `let Some(..) = .. else` takes the value out or leaves early.
    // Why:      Playback gets the plain file.
    let Some(pace) = found else {
        return Box::new(file);
    };
    return Box::new(PacedFile {
        file,
        pace,
    });
}

/// A file whose reads wait.
struct PacedFile<File> {
    /// The file itself.
    file: File,
    /// What it waits for.
    pace: Pace,
}

/// Every read waits first and is counted after.
impl<File: Read> Read for PacedFile<File> {
    /// Waits,
    /// reads one piece and counts it,
    /// and refuses once a quit was asked for.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        // What: return the same refusal a quit gives every measuring read.
        // Why: no piece of the file may start after the quit was asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (SweepGate.shared().isQuitting()) throw new Error("the player is quitting");
        // ```
        if crate::sweep_gate::SweepGate::shared().is_quitting() {
            return Err(std::io::Error::other("the player is quitting"));
        }
        match &self.pace {
            Pace::StepAside(turns) => {
                turns.heard.wait_until_lowered();
                // What: check the quit after the wait a quit can end.
                // Why: the header read must not start after the quit was asked for.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (SweepGate.shared().isQuitting()) throw new Error("the player is quitting");
                // ```
                if crate::sweep_gate::SweepGate::shared().is_quitting() {
                    return Err(std::io::Error::other("the player is quitting"));
                }
                return self.file.read(buffer);
            }
            Pace::Reader(turn) => {
                // What: `wait_to_read` answers false once a quit was asked for.
                // Why: a false answer returns the read error before the file's next piece starts.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!turn.waitToRead()) throw new Error("the player is quitting");
                // ```
                if !turn.wait_to_read() {
                    return Err(std::io::Error::other("the player is quitting"));
                }
                // What:     `?` returns the error early.
                // Why:      A failed read counts no bytes.
                let read: usize = self.file.read(buffer)?;
                turn.has_read(read);
                return Ok(read);
            }
        }
    }
}

/// Seeking asks the drive for nothing,
/// so it passes through.
impl<File: Seek> Seek for PacedFile<File> {
    /// Passes the seek to the file.
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> std::io::Result<u64> {
        return self.file.seek(position);
    }
}

/// What the decoder library asks of a source,
/// answered by the file.
impl<File: MediaSource> MediaSource for PacedFile<File> {
    /// As the file says.
    fn is_seekable(&self) -> bool {
        return self.file.is_seekable();
    }

    /// As the file says.
    fn byte_len(&self) -> Option<u64> {
        return self.file.byte_len();
    }
}
