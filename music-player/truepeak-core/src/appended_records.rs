//! A versioned file of appended records shared by the two music players (behind `service`).
//!
//! One format carries two kinds of file:
//!  facts about the tracks and the listening state.
//!  The start holds the format's magic and version;
//!  every record starts with a fixed mark and its length,
//!  ends with an XXH3-64 checksum,
//!  and is escaped so no encoded payload contains the mark's first byte.
//!  The reader streams through an open file with bounded memory and linear work,
//!  resynchronizing at the next mark whose record holds after damage.
//!  The writer appends through an open file or writes a new file,
//!  forces it to disk unless asked not to,
//!  and reads it back whole before reporting success.
//!
//! File names are exact lower-case hexadecimal forms made from the file kind,
//!  the installation's random number,
//!  and the file's number.
//!  Making,
//!  renaming,
//!  listing,
//!  and deleting files remain the apps' work.

/// The payload decoders and bounds-checked field cursor.
mod decoding;
/// The byte layout,
/// escaping,
/// checksums,
/// and payload codecs.
mod encoding;
/// Positioned writes across Unix and Windows.
mod file_io;
/// Exact file names and their parser.
mod file_name;
/// Streaming reader with linear resynchronization.
mod reader;
/// The small positioned file trait the format reads and writes through.
mod record_file;
/// The strictly-more-than-half rewrite rule.
mod rewrite;
/// The plain record content types and read statistics.
mod types;
/// Appending,
/// writing anew,
/// and read-back verification.
mod writer;

/// Re-exports the format constants.
/// What:
///     `FORMAT_VERSION`,
/// `MAX_RECORD_PAYLOAD_BYTES`,
/// and `MAX_FRAME_BYTES` are the on-disk version and greatest record length.
/// Why:
///     Callers and reports name the format version and the bound the reader enforces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FORMAT_VERSION, MAX_RECORD_PAYLOAD_BYTES, MAX_FRAME_BYTES } from "./appended_records/encoding";
/// ```
pub use self::encoding::{
    FORMAT_VERSION,
    HEADER_LEN,
    MARK,
    MAX_FRAME_BYTES,
    MAX_RECORD_PAYLOAD_BYTES,
    encode_frame,
};
/// Re-exports the exact file-name functions and the parsed-name type.
/// What:
///     `file_name` builds the final name and `parse_file_name` accepts only that exact form.
/// Why:
///     Both apps create and list files through the one shared spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { file_name, parse_file_name, ParsedFileName } from "./appended_records/file_name";
/// ```
pub use self::file_name::{
    file_name,
    parse_file_name,
};
/// Re-exports the streaming reader and its outcome types.
/// What:
///     `read_records` delivers records through a callback without buffering the whole file.
/// Why:
///     Apps and tests use one streaming entry point for both file kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { read_records } from "./appended_records/reader";
/// ```
pub use self::reader::read_records;
/// Re-exports the positioned-file trait the format reads and writes through.
/// What:
///     `RecordFile` is the small trait with `len`,
/// `read_exact_at`,
/// `write_all_at`,
/// `set_len` and `sync_all` that an app implements over one open file.
/// Why:
///     Apps hand the reader and writer an open file through this trait,
/// so the format never needs a path of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { RecordFile } from "./appended_records/record_file";
/// ```
pub use self::record_file::RecordFile;
/// Re-exports the rewrite-threshold functions.
/// What:
///     `rewrite_is_due` and `rewrite_is_due_for_counts` say when more than half the records were replaced.
/// Why:
///     The app asks the shared rule after reading or while holding its records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { rewrite_is_due, rewrite_is_due_for_counts } from "./appended_records/rewrite";
/// ```
pub use self::rewrite::{
    rewrite_is_due,
    rewrite_is_due_for_counts,
};
/// Re-exports the plain content types.
/// What:
///     `FileKind`,
/// `ParsedFileName`,
/// `TrackFact`,
/// `ListeningState`,
/// `Record`,
///     `ReadStats`,
/// and `ReadOutcome` are the module's public data shapes.
/// Why:
///     Apps construct records and match read outcomes through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { FileKind, ParsedFileName, TrackFact, ListeningState, Record, ReadStats, ReadOutcome } from "./appended_records/types";
/// ```
pub use self::types::{
    FileKind,
    ListeningState,
    ParsedFileName,
    ReadOutcome,
    ReadStats,
    Record,
    TrackFact,
};
/// The size of one write.
/// What:
///     `BYTES_IN_ONE_WRITE` is how many bytes the writer gathers before it writes.
/// Why:
///     The test that counts the writes of the waiting levels then holds no number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { BYTES_IN_ONE_WRITE } from "./appended_records/writer";
/// ```
#[cfg(test)]
pub(crate) use self::writer::BYTES_IN_ONE_WRITE;
/// Re-exports the writer entry points.
/// What:
///     `append_records` adds records to an open file and `write_new_file` writes,
///     syncs,
///     and verifies a complete new file.
/// Why:
///     Callers never need to touch the framing or checksum code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { append_records, write_new_file } from "./appended_records/writer";
/// ```
pub use self::writer::{
    append_records,
    verify_read_back,
    write_new_file,
    write_new_file_unforced,
    write_new_file_without_reading_it_back,
};

/// What:
///     `start_is_current` reads only a file's start and says whether this version wrote its format.
///     `&dyn RecordFile` is any file behind the record interface;
///     `io::Result<bool>` is yes,
///     no,
///     or why the start could not be read.
/// Why:
///     A file of a newer version,
///     or with a damaged start,
///     is one this app must not delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startIsCurrent(file: RecordFile): boolean
/// ```
pub(crate) fn start_is_current(file: &dyn RecordFile) -> std::io::Result<bool> {
    // What:     `matches!` answers whether a value has the named shape; `?` returns the read error.
    return Ok(matches!(
        self::reader::start_status(file)?,
        self::encoding::StartStatus::Current
    ));
}

/// The unit tests of the appended-record file.
#[cfg(test)]
#[path = "appended_records_tests.rs"]
mod tests;
