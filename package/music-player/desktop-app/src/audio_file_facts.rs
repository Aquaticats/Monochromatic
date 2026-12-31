//! Opens one sound file for the shared facts package.
//!
//! What:
//! `read_from_file` opens a file as a counted drive read,
//! and hands its bytes to `monochromatic_audio_file_facts::read_facts`.
//! Why:
//! the dialog reads tags and headers away from the window thread,
//! and an eject must wait for that open read to close.

/// Imports the file type that is opened.
use std::fs::File;
/// Imports the borrowed path type that names the file.
use std::path::Path;

/// Imports the facts the shared package read.
use monochromatic_audio_file_facts::{
    AudioFileFacts,
    read_facts,
};

/// Reads every fact the shared package finds in one sound file.
/// What:
///     returns `Some` with the header,
/// tags,
/// picture descriptions and chapters,
///     or `None` when the file cannot be opened or read.
/// Why:
///     the desktop dialog must use the same read as the other app,
///     with the drive's open count kept around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFromFile(path: string): AudioFileFacts | null {
///   const file = countedOpen(path); if (!file) return null;
///   return readFacts(file, extensionOf(path));
/// }
/// ```
pub fn read_from_file(path: &Path) -> Option<AudioFileFacts> {
    // Counted keeps the drive open until the read or its failure ends.
    let file = match crate::files_on_the_drive::Counted::<File>::open(path) {
        Ok(file) => file,
        Err(error) => {
            tracing::debug!(path = %path.display(), error = %error, "file facts could not open the file");
            return None;
        }
    };
    // The extension only hints at the container; the bytes decide the rest.
    let extension = path.extension().and_then(std::ffi::OsStr::to_str);
    let facts = read_facts(crate::measure::paced_reads::source(file), extension);
    if facts.is_none() {
        tracing::debug!(path = %path.display(), "the file provided no readable audio details");
    }
    return facts;
}

/// Window tests of the File facts reader,
/// in the sidecar file `audio_file_facts_tests.rs`.
#[cfg(test)]
#[path = "audio_file_facts_tests.rs"]
mod tests;
