//! Opens one sound file for the shared facts package.
//!
//! What:
//! `read_from_file` opens a file as a counted drive read,
//! hands its bytes to `monochromatic_audio_file_facts::read_facts`,
//! and asks FFmpeg when the player would play a refused file with it.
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

/// The cancellation of a facts read in flight.
#[path = "audio_file_facts_stop.rs"]
mod stop;
/// Pass the cancellation on at this module's path.
pub use stop::FactsStop;
/// Reads facts through the installed FFmpeg programs.
#[path = "audio_file_facts_ffmpeg.rs"]
mod through_ffmpeg;

/// What one file read gave the dialog.
#[derive(Clone, Default)]
pub struct FileFacts {
    /// The facts the shared package or FFmpeg gave,
    /// or `None` when neither could read the file.
    pub facts: Option<AudioFileFacts>,
    /// The sound track's bit rate in kbps when FFmpeg stated one.
    pub sound_bit_rate: Option<String>,
}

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
    return read_with_stop(path, &FactsStop::new()).facts;
}

/// Reads every fact of one file and ends any FFmpeg child when `stop` asks.
pub fn read_with_stop(
    path: &Path,
    stop: &FactsStop,
) -> FileFacts {
    // Counted keeps the drive open until the read or its failure ends.
    let file = match crate::files_on_the_drive::Counted::<File>::open(path) {
        Ok(file) => file,
        Err(error) => {
            tracing::debug!(path = %path.display(), error = %error, "file facts could not open the file");
            return FileFacts::default();
        }
    };
    // The extension only hints at the container; the bytes decide the rest.
    let extension = path.extension().and_then(std::ffi::OsStr::to_str);
    if let Some(facts) = read_facts(crate::measure::paced_reads::source(file), extension) {
        return FileFacts {
            facts: Some(facts),
            sound_bit_rate: None,
        };
    }
    if stop.is_cancelled() {
        return FileFacts::default();
    }
    if !crate::decode::path_goes_to_ffmpeg(path) {
        return FileFacts::default();
    }
    if stop.is_cancelled() {
        return FileFacts::default();
    }
    let Some(ffmpeg_program) = crate::decode::installed_ffmpeg() else {
        return FileFacts::default();
    };
    let ffprobe_program = crate::decode::installed_ffprobe();
    tracing::info!(
        path = %path.display(),
        program = %ffmpeg_program.display(),
        "Symphonia refused a listed file for File details; asking installed FFmpeg"
    );
    let Some(ffmpeg_facts) = through_ffmpeg::read_facts_with_programs(
        path,
        extension,
        &ffmpeg_program,
        ffprobe_program.as_deref(),
        stop,
    ) else {
        return FileFacts::default();
    };
    return FileFacts {
        facts: Some(ffmpeg_facts.facts),
        sound_bit_rate: ffmpeg_facts.sound_bit_rate,
    };
}

/// Window tests of the File facts reader,
/// in the sidecar file `audio_file_facts_tests.rs`.
#[cfg(test)]
#[path = "audio_file_facts_tests.rs"]
mod tests;
