//! Whether an opened file is one the engine can start,
//! asked before the track that plays gives way to it.
//!
//! The worker closes the old output before it reads the new file,
//! so a file that opens and does not decode would cost the person the track they were hearing.
//! This looks at the file's header on the caller's thread,
//! which in the app is a thread that only opens files.

use std::fs::File;
use std::io::Seek;
use std::io::SeekFrom;

use symphonia::core::formats::probe::Hint;

use crate::decode;

/// Reports whether `file` reads as audio with a rate and channels,
/// leaving its position where it was for the load that follows,
/// which shares it.
/// A file that cannot be sought (a pipe) is not looked into,
/// as reading it would take its bytes from the load,
/// and counts as one that can start.
pub(crate) fn can_start(mut file: File) -> bool {
    let Ok(position) = file.stream_position() else {
        return true;
    };
    let Ok(looked_at) = file.try_clone() else {
        return true;
    };
    let starts = decode::open_media_source(Box::new(looked_at), Hint::new())
        .map(|source| {
            let spec = source.spec();
            return spec.rate != 0 && spec.channels != 0;
        })
        .unwrap_or(false);
    // Without the rewind the load would begin in the middle of the file, so report it as one that cannot start.
    return file.seek(SeekFrom::Start(position)).is_ok() && starts;
}

#[cfg(test)]
#[path = "opening_probe_tests.rs"]
mod tests;
