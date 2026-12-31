//! Apply the moving-picture read-ahead policy to audio sources shared by the players.
//! The background probe needs only box and track headers,
//! independent of decoding.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function setPictureRoom(file: HeldFile, hasPicture: boolean, lengthSecs?: number): void;
//! export function limitPictureRoomOfHeld(held: HeldFile, media: MediaSource): void;
//! ```

/// What:
///     `monochromatic_audio_decode` is the shared in-process audio library both players link.
///     `matroska` is its Matroska and WebM reader module,
///     which can inspect EBML headers without decoding audio.
///     `mp4` is its MP4 and QuickTime reader module,
///     which can inspect movie headers without decoding audio.
///     `source::MediaSource` is its byte-source trait over `Read` and `Seek`,
///     with seekability and byte-length questions.
///     Their siblings are the per-format playback readers,
///     which would start a decoder and read sample data.
/// Why:
///     The background probe needs only the box and track headers of a held file,
///     and asking the container modules directly avoids decoding or requesting audio samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { matroska, mp4, type MediaSource } from "../../../audio-decode/core-rust/src/lib.ts";
/// ```
use monochromatic_audio_decode::{
    matroska,
    mp4,
    source::MediaSource,
};
/// What:
///     `monochromatic_file_read_ahead::HeldFile` is one file whose bytes are held ahead in memory,
///     with a room limit that says how many bytes it may keep.
///     `picture_room` is the shared function that computes a film's smaller room from its size,
///     duration and full room.
///     Their siblings are the held file's reader and its size-and-time stamp,
///     which this file queries but does not modify.
/// Why:
///     A moving-picture file keeps only a short stretch ahead of the place heard,
///     while an audio-only song or a still cover may keep the whole room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type HeldFile, pictureRoom } from "../../../file-read-ahead/core-rust/src/lib.ts";
/// ```
use monochromatic_file_read_ahead::{
    HeldFile,
    picture_room,
};
/// What:
///     `std::io` is Rust's standard input/output module,
///     holding `io::Result`,
///     `io::Error` and the `ErrorKind` enum of broad error categories.
///     Its sibling `std::io::Error` keeps both the category and the operating system's message,
///     while this file only compares categories such as `WouldBlock`.
///     `Read` is the trait whose `read_exact` fills a byte buffer,
///     `Seek` is the trait whose `seek` moves a source to a byte position,
///     and `SeekFrom` is the enum naming an absolute or relative position.
///     Their siblings are the async `AsyncRead` and `AsyncSeek` traits,
///     which the shared decoder does not use.
/// Why:
///     The header probe reads one signature block,
///     rewinds for Matroska and passes a seekable source to the container modules,
///     and it must treat a cancelled `WouldBlock` read as "try later" without logging a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from "node:stream";
/// // Built in: Error and its `code`/`kind` property, and a Readable with `seek` stands for Rust's Seek.
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `set_picture_room` sets a held file's read-ahead room from whether it has a moving picture,
///     its playback length in seconds and the room it had before any limit.
///     `file` is the held file to adjust,
///     `has_picture` means a moving video track is present (a still cover is not),
///     and `length_secs` is the known duration or `None` when unknown.
///     `picture_room(opened.size, length, full_room)` computes the capped room from the file size at open,
///     the length and the full room;
///     any case with no picture,
///     no known length or no open stamp keeps `full_room`.
/// Why:
///     A Matroska file may have high-bandwidth video even when only its audio plays,
///     so a film's held room must shrink to a short stretch ahead of playback,
///     while an audio-only song or a file whose length is unknown keeps its whole budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setPictureRoom(file: HeldFile, hasPicture: boolean, lengthSecs?: number): void {
///   const fullRoom = file.fullRoomBytes();
///   const stamp = file.stamp();
///   const room = hasPicture && lengthSecs !== undefined && stamp !== undefined
///     ? pictureRoom(stamp.size, lengthSecs, fullRoom)
///     : fullRoom;
///   file.setRoomBytes(room);
/// }
/// ```
pub fn set_picture_room(
    file: &HeldFile,
    has_picture: bool,
    length_secs: Option<f64>,
) {
    // What:
    //     `file.full_room_bytes()` reads the uncapped room the held file had before a container limit.
    //     `file.stamp()` returns the optional size-and-time stamp captured when the file was opened,
    //     with `Some(opened)` carrying the opened size and time.
    // Why:
    //     The picture room is a fraction of the file's average bytes per second,
    //     which needs the file's original size and the full room it may never exceed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fullRoom = file.fullRoomBytes();
    // const stamp = file.stamp();
    // ```
    let full_room = file.full_room_bytes();
    let stamp = file.stamp();
    // What:
    //     `match (has_picture, length_secs, stamp)` matches the three inputs together:
    //     `(true, Some(length), Some(opened))` runs `picture_room(opened.size, length, full_room)`,
    //     and `_` matches every other combination and keeps `full_room`.
    //     `opened.size` is the file size recorded at open, and `length` is borrowed from `Some`.
    // Why:
    //     Only a moving picture with both a known positive length and an opened size can have its room limited;
    //     a still cover, unknown length or missing stamp must keep the full room rather than guess.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const room = hasPicture && lengthSecs !== undefined && stamp !== undefined
    //   ? pictureRoom(stamp.size, lengthSecs, fullRoom)
    //   : fullRoom;
    // ```
    let room = match (has_picture, length_secs, stamp) {
        (true, Some(length), Some(opened)) => picture_room(opened.size, length, full_room),
        _ => full_room,
    };
    // What:
    //     `file.set_room_bytes(room)` writes the chosen room into the held file and wakes waiting readers.
    // Why:
    //     The read-ahead layer caps how much more of this file it keeps, so the new room takes effect for the next reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // file.setRoomBytes(room);
    // ```
    file.set_room_bytes(room);
}

/// What:
///     `picture_duration` looks only at the first bytes of a source to find whether its container can carry a moving picture,
///     and returns the duration in seconds when it can and the header declares one.
///     `media` is a seekable byte source borrowed mutably for the reads and seeks;
///     `bytes` is an eight-byte signature buffer.
///     A Matroska/WebM header begins with the EBML magic `0x1a, 0x45, 0xdf, 0xa3`,
///     and an MP4/QuickTime header has one of `ftyp`,
///     `moov`,
///     `wide` or `free` in bytes 4..8.
///     Any other signature returns `Ok(None)`,
///     meaning unknown formats keep their full budget.
/// Why:
///     A background read on a held source must not start a decoder,
///     scan the file tail or request samples,
///     so this probe reads only the container header and does not even rewind for MP4 because the MP4 box walker seeks by absolute offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pictureDuration(media: MediaSource): number | undefined {
///   const bytes = readExact(media, 8);
///   if (bytes starts with [0x1a, 0x45, 0xdf, 0xa3]) {
///     media.seek(0);
///     return matroska.movingPictureDuration(media);
///   }
///   if (["ftyp", "moov", "wide", "free"].includes(ascii(bytes.slice(4)))) {
///     return mp4.movingPictureDuration(media);
///   }
///   return undefined;
/// }
/// ```
fn picture_duration(media: &mut (impl Read + Seek)) -> io::Result<Option<f64>> {
    // What:
    //     `let mut bytes = [0; 8]` allocates an eight-byte fixed array on the stack for the signature,
    //     and `media.read_exact(&mut bytes)?` fills it from the current position, returning an `io::Error` with `?` on a short or failed read.
    // Why:
    //     The Matroska magic is four bytes at offset zero and MP4's box type is four bytes at offset four,
    //     so one eight-byte read identifies both families without reading further.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readExact(media, 8);
    // ```
    let mut bytes = [0; 8];
    media.read_exact(&mut bytes)?;
    // What:
    //     `bytes.starts_with(&[0x1a, 0x45, 0xdf, 0xa3])` compares the first four bytes with the EBML header identifier;
    //     `&[...]` borrows the literal array as a slice for `starts_with`.
    //     When it matches, `media.seek(SeekFrom::Start(0))?` rewinds to byte zero
    //     and `matroska::moving_picture_duration(media)` asks the shared Matroska header probe for its answer.
    // Why:
    //     The Matroska probe begins by reading from byte zero,
    //     so the eight signature bytes read above must be rewound before handing the source over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (startsWith(bytes, [0x1a, 0x45, 0xdf, 0xa3])) {
    //   media.seek(0);
    //   return matroska.movingPictureDuration(media);
    // }
    // ```
    if bytes.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) {
        media.seek(SeekFrom::Start(0))?;
        return matroska::moving_picture_duration(media);
    }
    // What:
    //     `matches!(&bytes[4..], b"ftyp" | b"moov" | b"wide" | b"free")` checks the second four-byte word
    //     against the MP4 box types that can start a QuickTime or MP4 file.
    //     On a match, `mp4::moving_picture_duration(media)` runs the shared MP4 header probe on the same source.
    // Why:
    //     The MP4 header walker reads boxes by absolute offsets,
    //     so it does not need the source rewound after the signature read,
    //     and a leading `wide` or `free` box is valid before the movie metadata.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (["ftyp", "moov", "wide", "free"].includes(ascii(bytes.slice(4)))) {
    //   return mp4.movingPictureDuration(media);
    // }
    // ```
    if matches!(&bytes[4..], b"ftyp" | b"moov" | b"wide" | b"free") {
        return mp4::moving_picture_duration(media);
    }
    // What:
    //     `Ok(None)` returns the absent `Option<f64>` success value,
    //     meaning this signature is not a container that can carry a moving picture.
    // Why:
    //     An unknown format keeps its full read-ahead budget rather than being treated as a film.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return Ok(None);
}

/// What:
///     `limit_picture_room_of_held` inspects a held file's header and sets its room according to the result.
///     `held` is the held file whose room may shrink,
///     and `media` is the boxed byte source the probe reads.
///     It returns without changing the room when the file is already spent,
///     when a read was interrupted or cancelled (`ErrorKind::WouldBlock`),
///     or when the probe could not read a header (logged at debug and treated as unknown).
///     Otherwise it calls `set_picture_room` with whether a duration was found and that duration.
/// Why:
///     Interrupted reads or files released during the probe must leave the room unchanged,
///     because their header is not known and a partial read must not be mistaken for an audio-only file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limitPictureRoomOfHeld(held: HeldFile, media: MediaSource): void {
///   if (held.isSpent()) return;
///   const answer = pictureDuration(media);
///   if (held.isSpent()) return;
///   let duration;
///   if (answer.ok) duration = answer.value;
///   else if (answer.error.kind === "WouldBlock") return;
///   else { log.debug({ error: answer.error }, "the next track's header could not be read"); duration = undefined; }
///   setPictureRoom(held, duration !== undefined, duration);
/// }
/// ```
pub fn limit_picture_room_of_held(
    held: &HeldFile,
    mut media: Box<dyn MediaSource>,
) {
    // What:
    //     `held.is_spent()` asks whether this held file can never be completed,
    //     either because it never opened or because it changed on the drive.
    //     Calling it before the probe avoids reading a file that is already finished with.
    // Why:
    //     A released or changed held file has no stable header to limit its room from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held.isSpent()) return;
    // ```
    if held.is_spent() {
        return;
    }
    // What:
    //     `let answer = picture_duration(&mut media)` runs the header probe,
    //     borrowing the boxed source mutably through `&mut media`;
    //     `answer` holds `io::Result<Option<f64>>` until the checks below.
    // Why:
    //     The result is inspected after checking whether the file became spent during the read,
    //     so the probe does not write the room while the file is being released.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = pictureDuration(media);
    // ```
    let answer = picture_duration(&mut media);
    // What:
    //     `held.is_spent()` is checked again after the probe;
    //     if the file was released or changed while reading, the function returns without setting any room.
    // Why:
    //     A concurrent release must win over a header read that finished beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held.isSpent()) return;
    // ```
    if held.is_spent() {
        return;
    }
    // What:
    //     `let duration = match answer { ... }` handles the probe result:
    //     `Ok(value)` binds the optional duration,
    //     `Err(error) if error.kind() == ErrorKind::WouldBlock` returns immediately because a cancelled read is not a header answer,
    //     and any other `Err(error)` logs at debug level and yields `None`.
    //     `tracing::debug!` writes the error under the fixed message; `None` means unknown length.
    // Why:
    //     Cancellation of a held read must leave the room unchanged and must not be logged as a file failure,
    //     while a malformed header also keeps the full room and may be worth seeing in a debug log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let duration;
    // if (answer.ok) duration = answer.value;
    // else if (answer.error.kind === "WouldBlock") return;
    // else { log.debug({ error: answer.error }, "the next track's header could not be read"); duration = undefined; }
    // ```
    let duration = match answer {
        Ok(value) => value,
        Err(error) if error.kind() == ErrorKind::WouldBlock => return,
        Err(error) => {
            tracing::debug!(error=%error,"the next track's header could not be read");
            None
        }
    };
    // What:
    //     `set_picture_room(held, duration.is_some(), duration)` treats a found duration as evidence of a
    //     moving-picture container with a known length and passes the optional value itself.
    // Why:
    //     Only a positive duration from the container probe shrinks the room;
    //     an unknown or malformed header keeps the full room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setPictureRoom(held, duration !== undefined, duration);
    // ```
    set_picture_room(held, duration.is_some(), duration);
}
