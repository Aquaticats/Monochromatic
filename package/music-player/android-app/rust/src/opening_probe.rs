//! Whether an opened file is one the engine can start,
//! asked before the track that plays gives way to it.
//!
//! The worker closes the old output before it reads the new file,
//! so a file that opens and does not decode would cost the person the track they were hearing.
//! This looks at the file's header on the caller's thread,
//! which in the app is a thread that only opens files.

/// A file already whole in memory,
/// read through a reader of its own.
use monochromatic_file_read_ahead::HeldFile;
/// The file the app opened.
use std::fs::File;
/// Reads and sets the position the load shares.
use std::io::Seek;
/// Names the place to go back to.
use std::io::SeekFrom;

/// An empty hint:
/// the header alone names the format,
/// as for the load.
use symphonia::core::formats::probe::Hint;

/// The reader the load itself opens a file with.
use crate::decode;
/// What an opened file reads as.
use crate::decode::Source;

/// A rate and at least one channel,
/// without which the worker starts no output.
fn has_sound(source: &dyn Source) -> bool {
    let spec = source.spec();
    return spec.rate != 0 && spec.channels != 0;
}

/// Reports whether `file` reads as audio with a rate and channels,
/// leaving its position where it was for the load that follows,
/// which shares it.
/// A file that cannot be sought (a pipe) is not looked into,
/// as reading it would take its bytes from the load,
/// and counts as one that can start.
pub(crate) fn can_start(mut file: File) -> bool {
    // The song about to be heard is read here, so measuring reads of either job wait until this returns.
    let _heard = crate::measuring_reads_take_turns::ReadingTurns::shared().raise();
    let Ok(position) = file.stream_position() else {
        return true;
    };
    let Ok(looked_at) = file.try_clone() else {
        return true;
    };
    let starts = decode::open_media_source(Box::new(looked_at), Hint::new())
        .as_deref()
        .map(has_sound)
        .unwrap_or(false);
    // Without the rewind the load would begin in the middle of the file, so report it as one that cannot start.
    return file.seek(SeekFrom::Start(position)).is_ok() && starts;
}

/// Reports whether a whole held file reads as audio with a rate and channels,
/// asking memory and no drive.
/// The next track is checked this way before the playing track gives way to it,
/// so the drive is not read again as it begins.
pub(crate) fn can_start_held(held: &HeldFile) -> bool {
    let length = held.stamp().map(|stamp| return stamp.size);
    let source = crate::read_ahead::reader_source(held, length);
    let starts =
        decode::open_media_source_with_held(Box::new(source), Hint::new(), Some(held.clone()))
            .as_deref()
            .map(has_sound)
            .unwrap_or(false);
    return starts;
}

/// The look on the host,
/// with real and broken files.
#[cfg(test)]
#[path = "opening_probe_tests.rs"]
mod tests;
