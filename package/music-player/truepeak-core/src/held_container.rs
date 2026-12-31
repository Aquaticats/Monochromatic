//! Apply the moving-picture read-ahead policy to audio sources shared by the players.
//! The background probe needs only box and track headers,
//! independent of decoding.

use monochromatic_audio_decode::{
    matroska,
    mp4,
    source::MediaSource,
};
use monochromatic_file_read_ahead::{
    HeldFile,
    picture_room,
};
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
/// Apply the same read-ahead budget to every reader,
/// independent of the container library.
/// Why:
/// A Matroska file may have high-bandwidth video even when only its audio plays.
/// In TypeScript,
/// `setPictureRoom(file, hasVideo, durationSeconds)`.
pub fn set_picture_room(
    file: &HeldFile,
    has_picture: bool,
    length_secs: Option<f64>,
) {
    let full_room = file.full_room_bytes();
    let stamp = file.stamp();
    let room = match (has_picture, length_secs, stamp) {
        (true, Some(length), Some(opened)) => picture_room(opened.size, length, full_room),
        _ => full_room,
    };
    file.set_room_bytes(room);
}

/// What:
///     Inspect only containers that may carry a moving picture in the player.
/// Why:
///     A background read on a held source must not start a decoder,
///     scan the
///     file tail or request samples.
///     Unknown formats keep their full budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return hasMovieHeader(input) ? inspectHeader(input) : undefined;
/// ```
fn picture_duration(media: &mut (impl Read + Seek)) -> io::Result<Option<f64>> {
    let mut bytes = [0; 8];
    media.read_exact(&mut bytes)?;
    if bytes.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) {
        media.seek(SeekFrom::Start(0))?;
        return matroska::moving_picture_duration(media);
    }
    if matches!(&bytes[4..], b"ftyp" | b"moov" | b"wide" | b"free") {
        return mp4::moving_picture_duration(media);
    }
    return Ok(None);
}

/// Set the held file's room according to its header.
/// Interrupted reads or files released during the probe must leave the room unchanged.
pub fn limit_picture_room_of_held(
    held: &HeldFile,
    mut media: Box<dyn MediaSource>,
) {
    if held.is_spent() {
        return;
    }
    let answer = picture_duration(&mut media);
    if held.is_spent() {
        return;
    }
    let duration = match answer {
        Ok(value) => value,
        Err(error) if error.kind() == ErrorKind::WouldBlock => return,
        Err(error) => {
            tracing::debug!(error=%error,"the next track's header could not be read");
            None
        }
    };
    set_picture_room(held, duration.is_some(), duration);
}
