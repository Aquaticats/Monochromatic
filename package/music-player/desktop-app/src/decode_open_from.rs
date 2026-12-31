//! Connect a caller-owned source to the embedded readers.
//! The host decides
//! when a drive may be accessed and which held handle to keep alive.

use super::Source;
use crate::error::PlayerError;
use monochromatic_audio_decode::{
    playback::{
        Access,
        Opened,
    },
    source::{
        MediaSource,
        prepare,
    },
};
use monochromatic_file_read_ahead::HeldFile;
use std::path::Path;

#[path = "decode_from_bytes.rs"]
mod from_bytes;

/// Read just enough of the next file to adjust its moving-picture budget.
/// No filename hint or second handle is needed.
pub(crate) fn limit_picture_room_of_held(held: &HeldFile) {
    let media = Box::new(crate::read_ahead::HeldMedia(
        held.reader_that_can_be_interrupted(),
    ));
    truepeak_core::held_container::limit_picture_room_of_held(held, media);
}

/// What:
/// Select an access policy and hand this handle to the common reader.
/// Why:
/// A held source can already answer reads at known positions while a request
/// for the file end would still wait for the drive.
/// In TypeScript,
/// `return openPrepared(path, prepare(media, !held?.isWhole()))`.
pub(super) fn open_from(
    path: &Path,
    media: Box<dyn MediaSource>,
    held: Option<&HeldFile>,
) -> Result<Box<dyn Source>, PlayerError> {
    let partial = match held {
        Some(file) => !file.is_whole(),
        None => false,
    };
    let (input, access) = prepare(media, partial);
    return open_prepared(path, input, access, held);
}

fn open_prepared(
    path: &Path,
    media: Box<dyn MediaSource>,
    access: Access,
    held: Option<&HeldFile>,
) -> Result<Box<dyn Source>, PlayerError> {
    let Opened::Ready(track) = Opened::open(media, access)? else {
        tracing::debug!(file=%path.display(),"no supported playable stream");
        return Err(PlayerError::Unsupported("no audio track".to_string()));
    };
    if let Some(file) = held {
        let duration = track.duration_secs();
        truepeak_core::held_container::set_picture_room(
            file,
            track.has_video(),
            (duration > 0.0).then_some(duration),
        );
    }
    return Ok(track);
}
