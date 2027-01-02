//! What:
//!  The kept output of a run:
//!  a writer appends pieces of standard output and standard error to files,
//!  any number of readers take them in order with the stream each belongs to,
//!  and the end carries its status or says that the writer went before it.
//! Why:
//!  A run whose window or agent disappears must go on,
//!  and whoever comes later must read everything from the start or only what comes next.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './writer.ts';
//! export * from './reader.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The frame and end-record bytes shared by the writer and the reader.
pub(crate) mod format;
/// The private-file and private-folder calls that differ between systems.
mod platform;
/// The readers that take pieces from a position and wait for more.
mod reader;
/// The helpers the tests share.
#[cfg(test)]
mod test_support;
/// The writer that appends pieces and ends the run.
mod writer;

/// The stream one piece was written to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutputStream {
    /// Standard output of the run.
    StandardOutput,
    /// Standard error of the run.
    StandardError,
}

/// What a reader took from the kept output,
/// in the order it was written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KeptItem {
    /// One whole piece,
    /// with the stream it belongs to.
    Piece {
        /// The stream the bytes came from.
        stream: OutputStream,
        /// The exact bytes of the piece.
        bytes: Vec<u8>,
    },
    /// Output bytes omitted from the middle,
    /// at the place they are missing.
    Skipped {
        /// How many bytes are left out before the pieces after this item.
        skipped: u64,
    },
    /// The disk refused a piece at this place,
    /// once for every reader.
    DiskFull,
}

/// How a run ended.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeptEnd {
    /// The writer finished with the status its caller named.
    Finished(i32),
    /// The writer went away without finishing,
    /// so the end is missing.
    Missing,
}

/// What one reader took from the kept output.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reading {
    /// The pieces and notices in the order they were written.
    pub items: Vec<KeptItem>,
    /// The position after the last piece of this reading,
    /// for the next reading.
    pub next: u64,
    /// The end of the run,
    /// when it has ended or its writer went away.
    pub end: Option<KeptEnd>,
}

/// The writer that appends to one run's kept output.
pub struct KeptOutputWriter {
    /// The files this writer owns and writes.
    inner: writer::KeptOutputWriter,
}

impl KeptOutputWriter {
    /// What:
    ///  Appends one whole piece to `stream`.
    /// Why:
    ///  The caller hands every chunk a child wrote as one piece.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writer.append(stream, bytes);
    /// ```
    ///
    /// # Errors
    /// The system's error when a file cannot be written,
    /// and the bound's refusal when the piece is too large.
    pub fn append(
        &mut self,
        stream: OutputStream,
        bytes: &[u8],
    ) -> std::io::Result<()> {
        return self.inner.append(stream, bytes);
    }

    /// What:
    ///  Ends the run with `status`,
    ///  so readers learn the end.
    /// Why:
    ///  A reader after the end gets every piece and the status its caller names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writer.finish(status);
    /// ```
    ///
    /// # Errors
    /// The system's error when the end record cannot be written.
    pub fn finish(
        &mut self,
        status: i32,
    ) -> std::io::Result<()> {
        return self.inner.finish(status);
    }
}

/// The writer that creates one run's kept output files under `folder`.
///
/// What:
///  `bound` is the most bytes of payload the data files hold together.
/// Why:
///  The caller names the bound for what is kept on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writer = createKeptOutput(folder, bound);
/// ```
///
/// # Errors
/// The system's error when the files cannot be made or locked,
/// and the bound's refusal when it is too small.
pub fn create_kept_output(
    folder: &std::path::Path,
    bound: u64,
) -> std::io::Result<KeptOutputWriter> {
    return Ok(KeptOutputWriter {
        inner: writer::KeptOutputWriter::create(folder, bound)?,
    });
}

/// What:
///  Takes the pieces from `from` and waits up to `wait` for a piece or the end.
/// Why:
///  A reader may read from the first byte or from the position `latest_position` gave it,
///  and waits by sleeping instead of spending a processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = readKeptOutput(folder, from, wait);
/// ```
///
/// # Errors
/// The system's error when a file of the kept output cannot be read.
pub fn read_kept_output(
    folder: &std::path::Path,
    from: u64,
    wait: std::time::Duration,
) -> std::io::Result<Reading> {
    return reader::read_kept_output(folder, from, wait);
}

/// What:
///  The position after every byte written so far.
/// Why:
///  A reader starting now asks for this position and gets only what comes from now on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const now = latestPosition(folder);
/// ```
///
/// # Errors
/// The system's error when a file of the kept output cannot be read.
pub fn latest_position(folder: &std::path::Path) -> std::io::Result<u64> {
    return reader::latest_position(folder);
}

/// What:
///  Removes the files of one run's kept output,
///  leaving the folder for its caller.
/// Why:
///  Who removes the kept output and when is the caller's business.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeKeptOutput(folder);
/// ```
///
/// # Errors
/// The system's error when a file exists and cannot be removed.
pub fn remove_kept_output(folder: &std::path::Path) -> std::io::Result<()> {
    return reader::remove_kept_output(folder);
}
