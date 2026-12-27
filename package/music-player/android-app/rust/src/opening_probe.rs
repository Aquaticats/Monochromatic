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
/// The cause a refusal carries to Kotlin.
use crate::error::PlayerErrorCause;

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
#[cfg(test)]
pub(crate) fn can_start(file: File) -> bool {
    return start_failure(file).is_none();
}

/// Answers why `file` cannot start,
/// or `None` when it can.
pub(crate) fn start_failure(mut file: File) -> Option<PlayerErrorCause> {
    // The song about to be heard is read here, so measuring reads of either job wait until this returns.
    let _heard = crate::measuring_reads_take_turns::ReadingTurns::shared().raise();
    let Ok(position) = file.stream_position() else {
        return None;
    };
    let Ok(looked_at) = file.try_clone() else {
        return None;
    };
    let refusal = match decode::open_media_source(Box::new(looked_at), Hint::new()) {
        Ok(source) if has_sound(source.as_ref()) => None,
        Ok(_) => Some(PlayerErrorCause::Other),
        Err(error) => Some(error.cause()),
    };
    // Without the rewind the load would begin in the middle of the file, so report it as one that cannot start.
    if file.seek(SeekFrom::Start(position)).is_err() {
        return Some(PlayerErrorCause::Other);
    }
    return refusal;
}

/// Answers why a whole held file cannot start,
/// or `None` when it can.
/// The next track is checked this way before the playing track gives way to it,
/// so the drive is not read again as it begins.
pub(crate) fn held_start_failure(held: &HeldFile) -> Option<PlayerErrorCause> {
    let length = held.stamp().map(|stamp| return stamp.size);
    let source = crate::read_ahead::reader_source(held, length);
    return match decode::open_media_source_with_held(
        Box::new(source),
        Hint::new(),
        Some(held.clone()),
    ) {
        Ok(source) if has_sound(source.as_ref()) => None,
        Ok(_) => Some(PlayerErrorCause::Other),
        Err(error) => Some(error.cause()),
    };
}

/// The look on the host,
/// with real and broken files.
#[cfg(test)]
#[path = "opening_probe_tests.rs"]
mod tests;
