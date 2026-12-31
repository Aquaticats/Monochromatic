//! Connect a caller-owned source to the embedded readers.
//! The host decides
//! when a drive may be accessed and which held handle to keep alive.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function openFrom(path: string, media: MediaSource, held?: HeldFile): Source;
//! export function limitPictureRoomOfHeld(held: HeldFile): void;
//! ```

/// What:
///     `super::Source` is the desktop player's trait for pulling decoded audio from one open track.
///     Its sibling is the shared library's `Track`,
///     which `open_prepared` returns boxed as a `Source`.
/// Why:
///     Both opening functions in this module return `Result<Box<dyn Source>, PlayerError>`,
///     so callers receive the same trait object the engine plays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Source } from "./decode.ts";
/// ```
use super::Source;
/// What:
///     `crate::error::PlayerError` is the desktop player's one error type across decoding and playback.
///     Its siblings are `io::Error`,
///     which the shared reader returns,
///     and `anyhow::Error`,
///     which the app uses only for startup.
/// Why:
///     A missing or unsupported track must become a player error the UI understands,
///     and a shared-reader error must propagate through `?` into this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error.ts";
/// ```
use crate::error::PlayerError;
/// What:
///     `monochromatic_audio_decode` is the shared in-process audio library both music players link.
///     `playback::Access` is its enum of read policies:
///     `ForwardOnly` for an unseekable stream,
///     `Held` for a partial source whose end may wait for the drive,
///     and `Complete` for a whole seekable file.
///     `playback::Opened` is its probe result:
///     either a ready `Track` or the unclaimed source.
///     `source::MediaSource` is its byte-source trait over `Read` and `Seek` with seekability and length questions,
///     and `source::prepare` selects an input wrapper and the matching `Access` value.
///     Their siblings are a plain `File` or `Cursor`,
///     which implement `MediaSource` directly but carry no access choice.
/// Why:
///     The desktop host wraps held files,
///     counted drive files and paced measuring files before decoding,
///     and `prepare` is the one place that decides how the shared reader may read that wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Access, Opened } from "../../../audio-decode/core-rust/src/playback.ts";
/// import { type MediaSource, prepare } from "../../../audio-decode/core-rust/src/source.ts";
/// ```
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
/// What:
///     `monochromatic_file_read_ahead::HeldFile` is one file whose bytes are held ahead in memory.
///     Its sibling `HeldReader` is a cursor into those bytes,
///     and `File` is a plain operating-system handle.
/// Why:
///     When a held file is opened,
///     this module passes its reader to the shared decoder
///     and adjusts its read-ahead room from the track's length and whether it has moving video.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HeldFile } from "../../../file-read-ahead/core-rust/src/lib.ts";
/// ```
use monochromatic_file_read_ahead::HeldFile;
/// What:
///     `std::path::Path` is a borrowed filesystem path used only for the debug log line when no track opens.
///     Its sibling `PathBuf` owns a path and would allocate here,
///     while `String` would assume UTF-8 that paths need not be.
/// Why:
///     `open_from` receives the caller's path for a diagnostic without needing to own or copy it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from "node:fs";
/// ```
use std::path::Path;

/// What:
///     `#[path = "decode_from_bytes.rs"] mod from_bytes;` declares the private child module
///     that implements the size and seek operations of this crate's `Source` trait on the shared `Track`.
/// Why:
///     The shared track becomes a desktop `Source` in its own file,
///     and this module only connects sources and opens them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./decode_from_bytes";
/// ```
#[path = "decode_from_bytes.rs"]
mod from_bytes;

/// What:
///     `limit_picture_room_of_held` reads just enough of the next held file's header to adjust its moving-picture budget.
///     `held` is the file whose room may shrink,
///     and the boxed `HeldMedia` source reads through a reader whose wait can be interrupted.
///     No filename hint or second handle is needed because the probe reads the bytes themselves.
/// Why:
///     A waiting background probe must not keep a newer command waiting:
///     the interruptible held reader lets the wait end when the file is released or replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limitPictureRoomOfHeld(held: HeldFile): void {
///   const media = new HeldMedia(held.readerThatCanBeInterrupted());
///   truepeakCore.heldContainer.limitPictureRoomOfHeld(held, media);
/// }
/// ```
pub(crate) fn limit_picture_room_of_held(held: &HeldFile) {
    // What:
    //     `crate::read_ahead::HeldMedia(held.reader_that_can_be_interrupted())` builds a byte source
    //     over an interruptible reader of the held bytes;
    //     `Box::new(...)` puts it behind the trait-object pointer `Box<dyn MediaSource>`.
    // Why:
    //     The header probe needs to read the container from the start without touching the drive
    //     and without ignoring a newer command that ends the held file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const media = box(new HeldMedia(held.readerThatCanBeInterrupted()));
    // ```
    let media = Box::new(crate::read_ahead::HeldMedia(
        held.reader_that_can_be_interrupted(),
    ));
    // What:
    //     `truepeak_core::held_container::limit_picture_room_of_held(held, media)` moves the boxed source
    //     into the shared header probe, which sets the room on `held` from what it finds.
    // Why:
    //     The read-ahead policy lives in the shared true-peak crate so desktop and Android apply the same budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // truepeakCore.heldContainer.limitPictureRoomOfHeld(held, media);
    // ```
    truepeak_core::held_container::limit_picture_room_of_held(held, media);
}

/// What:
///     `open_from` selects an access policy and hands one caller-owned source to the shared format reader.
///     `path` is used only for a debug log,
///     `media` is the boxed byte source already wrapped by the caller,
///     and `held` is the held file when the source reads held bytes.
///     It returns the opened player `Source` or a `PlayerError`.
/// Why:
///     A held source can already answer reads at known positions while a request for the file end would still wait for the drive,
///     so `prepare` must know whether the held copy is partial before choosing the access mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFrom(path: string, media: MediaSource, held?: HeldFile): Source {
///   const partial = held !== undefined && !held.isWhole();
///   const [input, access] = prepare(media, partial);
///   return openPrepared(path, input, access, held);
/// }
/// ```
pub(super) fn open_from(
    path: &Path,
    media: Box<dyn MediaSource>,
    held: Option<&HeldFile>,
) -> Result<Box<dyn Source>, PlayerError> {
    // What:
    //     `let partial = match held { Some(file) => !file.is_whole(), None => false };`
    //     matches the optional held file: an existing held file contributes the negated `is_whole` answer,
    //     and an absent one contributes false.
    // Why:
    //     Only a held file that is not wholly in memory needs the access policy that avoids waiting for the file end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const partial = held !== undefined ? !held.isWhole() : false;
    // ```
    let partial = match held {
        Some(file) => !file.is_whole(),
        None => false,
    };
    // What:
    //     `let (input, access) = prepare(media, partial)` moves the boxed source into `prepare`,
    //     which returns a possibly wrapped input and the matching `Access` value.
    // Why:
    //     The shared library decides whether to add a replay window and whether the reader may seek to the file end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [input, access] = prepare(media, partial);
    // ```
    let (input, access) = prepare(media, partial);
    // What:
    //     `open_prepared(path, input, access, held)` finishes the open with the selected access mode.
    // Why:
    //     The preparation and the probe must see the same access value and held bookkeeping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openPrepared(path, input, access, held);
    // ```
    return open_prepared(path, input, access, held);
}

/// What:
///     `open_prepared` probes the prepared source as a playable track,
///     reports a refusal as an unsupported error with a debug log,
///     and adjusts the held file's room from the opened track.
///     `path` only names the file in the debug line,
///     `media` is the prepared input,
///     `access` is the policy `prepare` chose,
///     and `held` is the held file when one backs this open.
/// Why:
///     Probing and the held-room update are the same for every desktop source,
///     and keeping them in this helper lets the public `open` and the tests share one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openPrepared(path: string, media: MediaSource, access: Access, held?: HeldFile): Source {
///   const opened = Opened.open(media, access);
///   if (opened.kind !== "Ready") {
///     log.debug({ path }, "no supported playable stream");
///     throw new PlayerError.Unsupported("no audio track");
///   }
///   const track = opened.track;
///   if (held) setPictureRoom(held, track.hasVideo(), track.durationSecs() || undefined);
///   return track;
/// }
/// ```
fn open_prepared(
    path: &Path,
    media: Box<dyn MediaSource>,
    access: Access,
    held: Option<&HeldFile>,
) -> Result<Box<dyn Source>, PlayerError> {
    // What:
    //     `Opened::open(media, access)?` probes the source and returns `Opened::Ready(track)` or `Opened::Other(source)`;
    //     `?` converts a probe failure into `PlayerError` and returns it.
    //     `let Opened::Ready(track) = ... else { ... }` handles only the ready case,
    //     logging `path`, `error` and the "no supported playable stream" message at debug level otherwise,
    //     then returning `PlayerError::Unsupported("no audio track".to_string())`.
    //     `path.display()` formats the path for the log, and `tracing::debug!` writes only when debug logging is on.
    // Why:
    //     An unrecognised or picture-only file is a refusal with a stable message rather than a panic,
    //     and the debug line keeps the filename visible while diagnosing why it did not open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = Opened.open(media, access);
    // if (opened.kind !== "Ready") {
    //   log.debug({ file: path }, "no supported playable stream");
    //   throw new PlayerError.Unsupported("no audio track");
    // }
    // const track = opened.track;
    // ```
    let Opened::Ready(track) = Opened::open(media, access)? else {
        tracing::debug!(file=%path.display(),"no supported playable stream");
        return Err(PlayerError::Unsupported("no audio track".to_string()));
    };
    // What:
    //     `if let Some(file) = held` enters only when a held file backs this source;
    //     `track.duration_secs()` gets the known length,
    //     and `truepeak_core::held_container::set_picture_room` receives the file, `track.has_video()`,
    //     and `(duration > 0.0).then_some(duration)` as the optional length.
    // Why:
    //     The held file's room shrinks only for a moving picture with a positive known duration,
    //     while audio-only files, still covers and unknown lengths keep the full room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held) {
    //   const duration = track.durationSecs();
    //   setPictureRoom(held, track.hasVideo(), duration > 0 ? duration : undefined);
    // }
    // ```
    if let Some(file) = held {
        let duration = track.duration_secs();
        truepeak_core::held_container::set_picture_room(
            file,
            track.has_video(),
            (duration > 0.0).then_some(duration),
        );
    }
    // What:
    //     `Ok(track)` wraps the opened shared track, which implements this crate's `Source` through `decode_from_bytes`,
    //     as the success result of `open_prepared`.
    // Why:
    //     The caller receives one boxed player source with access and held room already settled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return track;
    // ```
    return Ok(track);
}
