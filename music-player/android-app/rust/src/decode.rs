//! The Android player,
//! the file probe and both peak readers use the shared in-process Rust decoders.
//! A source keeps exactly one descriptor or held reader,
//! including after a seek.
//! Providers need not supply a file name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function open(path: string): Source;
//! export function openBorrowedFd(fd: number): Source;
//! ```

/// What:
///     `crate::error::PlayerError` is this crate's one error type across the audio boundary.
///     It has an `Io` case that keeps an underlying `io::Error`,
///     an `Unsupported` case for inputs or operations this player does not handle,
///     and an `Audio` case for output failures.
///     Its siblings are `std::io::Error` alone,
///     which cannot tell an unsupported file from a lost drive,
///     and `anyhow::Error`,
///     which erases that category.
/// Why:
///     Every public function in this file returns `Result<_, PlayerError>`,
///     and the engine asks the error whether a read failure means the provider or drive disappeared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error.ts";
/// ```
use crate::error::PlayerError;
/// What:
///     `monochromatic_audio_decode` is the shared in-process audio library both music players link.
///     `playback::Opened` is its result enum after probing a byte stream:
///     either a ready `Track` or the untouched source for another reader.
///     `playback::Track` is its enum of the format readers and decoders that can play the file.
///     Their siblings are the lower-level per-format readers,
///     which the player does not open directly.
/// Why:
///     Android has no separate media process,
///     so this file calls these types directly over the descriptor or held bytes the host supplied.
///
/// What:
///     `monochromatic_audio_decode::source::MediaSource` is the shared library's byte-source trait.
///     It extends Rust's `Read` and `Seek` with whether the source is seekable and how many bytes it has.
///     `prepare` is the shared helper that wraps a non-seekable source in a replay window
///     and chooses the access mode the format reader should use.
///     Its sibling is calling `Opened::open` on a plain `File`,
///     which this file does only after the other branches.
/// Why:
///     A provider pipe cannot seek,
///     while a held file can answer some bytes before the drive does,
///     and `prepare` selects the streaming or complete policy without this player duplicating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Opened, type Track } from "../../../../audio-decode/core-rust/src/playback.ts";
/// import { type MediaSource, prepare } from "../../../../audio-decode/core-rust/src/source.ts";
/// ```
use monochromatic_audio_decode::{
    playback::{
        Opened,
        Track,
    },
    source::{
        MediaSource,
        prepare,
    },
};
/// What:
///     `monochromatic_file_read_ahead::HeldFile` is one file held in memory by the read-ahead layer.
///     Its sibling `HeldReader` is a cursor into that memory,
///     and `File` is the plain operating-system handle this file uses when nothing is held.
/// Why:
///     When the engine already holds bytes of a track,
///     opening its second descriptor can reuse those bytes instead of asking the card again,
///     and this type is how this file recognizes and adjusts that held copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HeldFile } from "../../../../file-read-ahead/core-rust/src/lib.ts";
/// ```
use monochromatic_file_read_ahead::HeldFile;
/// What:
///     `std::fs::File` is an owned operating-system file handle opened from a path or descriptor.
///     `std::io::Cursor` is a reader over bytes already in memory,
///     used by the self-test to present a tiny WAV without a file.
///     `std::os::fd::BorrowedFd` is a borrowed view of an open descriptor that must not be closed here;
///     its sibling `OwnedFd` owns a descriptor and closes it on drop.
///     `std::os::fd::RawFd` is the bare integer descriptor Kotlin passes over JNI,
///     with no ownership attached.
///     `std::path::Path` is a borrowed filesystem path used by `open`.
/// Why:
///     Provider descriptors arrive as plain integers and must be duplicated safely,
///     held files arrive as `File`,
///     and the self-test can build its input in memory without touching disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from "node:fs";
/// import type { PathLike } from "node:fs";
/// import type { Readable } from "node:stream";
/// // Built in: file descriptors are plain numbers, and `Readable.from` wraps in-memory bytes.
/// ```
use std::{
    fs::File,
    io::Cursor,
    os::fd::{
        BorrowedFd,
        RawFd,
    },
    path::Path,
};

/// What:
///     `AudioSpec` is the output format a `Source` reports:
///     sample rate,
///     channel count and known duration.
///     `rate: u32` is frames per second,
///     `channels: u16` is the number of samples in one frame,
///     and `duration_secs: f64` is the length in seconds or zero when the end is not known yet.
///     Its siblings are a raw sample count and a `Duration`,
///     which would need the rate to be interpreted;
///     this struct keeps the three values the output and meter need together.
///     `#[derive(Clone, Copy, Debug)]` lets a spec be copied cheaply and printed in tests.
/// Why:
///     The audio worker and the true-peak meter read the same descriptor before opening output,
///     and zero duration means the format cannot yet say where the track ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AudioSpec = { rate: number; channels: number; durationSecs: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct AudioSpec {
    /// What:
    ///     `rate: u32` is the sample rate in output frames per second.
    ///     Its siblings `u16` and `u64` could hold fewer or more bits than an audio rate needs;
    ///     the shared decoder's `Track::rate` returns `u32`,
    ///     so this field matches it without a cast.
    /// Why:
    ///     The output stream must be opened at the track's native rate,
    ///     and the meter measures time using this rate.
    pub rate: u32,
    /// What:
    ///     `channels: u16` is how many samples make one output frame.
    ///     Its siblings `u8` and `u32` are narrower or wider than the decoder's channel count field;
    ///     the audio description stores the count in `u16`,
    ///     so this field matches `Track::channels`.
    /// Why:
    ///     The worker interleaves every frame by channel count,
    ///     and the meter needs to know how many samples arrive together.
    pub channels: u16,
    /// What:
    ///     `duration_secs: f64` is the known playback length in seconds,
    ///     or zero when the end is not known yet.
    ///     Its sibling `u64` would count frames or ticks and need the sample rate to compare against seconds;
    ///     `f64` can hold a fractional duration and the zero sentinel.
    /// Why:
    ///     The UI asks for a length in seconds,
    ///     and a partial file reports zero until enough bytes arrive to know its end.
    pub duration_secs: f64,
}

/// What:
///     `Source` is the trait the engine and meter use to pull decoded audio from one open track.
///     `Send` means a value implementing it can move from the opening thread to the worker thread.
///     Its sibling is the shared library's `Track` itself,
///     whose methods this trait adapts to the player's error type.
/// Why:
///     The worker holds a single trait object and does not care which container or codec is behind it,
///     and the opening thread and the worker are different threads,
///     so the value must cross between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Source {
///   spec(): AudioSpec;
///   nextChunk(): Float32Array; // empty means EOF
///   seek(seconds: number): void;
/// }
/// ```
pub trait Source: Send {
    /// What:
    ///     `spec` reports the output sample rate,
    ///     channel count and known duration without advancing the decoder.
    ///     `&self` borrows the source read-only.
    /// Why:
    ///     The worker and the meter query the format before decoding,
    ///     and the opening probe can ask it without consuming the track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec(): AudioSpec;
    /// ```
    fn spec(&self) -> AudioSpec;
    /// What:
    ///     `next_chunk` returns the next interleaved block of `f32` samples,
    ///     an empty `Vec` at the end of the stream,
    ///     or a `PlayerError` when reading or decoding cannot continue.
    ///     `&mut self` borrows the source for changing its decoder position.
    ///     `Vec<f32>` owns the returned sample block so the worker can keep it past this call;
    ///     its sibling `&[f32]` would borrow from the decoder and forbid holding it across the next read.
    /// Why:
    ///     The engine pulls blocks in a loop until the empty end marker,
    ///     and the meter consumes the same blocks for peak measurement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): number[]; // [] means EOF
    /// ```
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError>;
    /// What:
    ///     `seek` moves playback to `secs` seconds from the first audible frame.
    ///     `&mut self` changes the decoder's position,
    ///     and `Result<(), PlayerError>` reports success with no value or a `PlayerError`.
    ///     `()` is the unit type,
    ///     like `void` in TS.
    /// Why:
    ///     The person can jump within a track,
    ///     and the engine calls this on the same source whether it is a file,
    ///     a held file or a provider pipe.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seek(secs: number): void;
    /// ```
    fn seek(
        &mut self,
        secs: f64,
    ) -> Result<(), PlayerError>;
}

/// What:
///     `#[path = "decode_from_bytes.rs"] mod from_bytes;` declares a private child module
///     that implements the size and seek interface on the shared `Track` for the Android `Source` trait.
///     The `#[path]` attribute points Rust at the sidecar file beside this one.
/// Why:
///     The implementation of this crate's `Source` trait is kept in its own file beside this one,
///     so this file stays focused on opening sources and the trait stays easy to find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./decode_from_bytes";
/// ```
#[path = "decode_from_bytes.rs"]
mod from_bytes;

/// What:
///     `AndroidTrack` is the shared player's `Track` over any boxed `MediaSource`,
///     with its error type fixed by that source interface.
///     `Box<dyn MediaSource>` is an owning pointer to a heap value whose concrete source type is erased;
///     its siblings `Rc` and `Arc` are shared owners,
///     while exactly one worker owns this source.
///     `Track` is an enum of all format readers and decoders the shared library can open.
///     Its sibling `Opened::Other` is the unclaimed source rather than a playable track.
/// Why:
///     The player stores one boxed source and opens it into one format-agnostic track,
///     and naming this alias keeps the opening functions and tests from repeating the long type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AndroidTrack = Track<MediaSource>;
/// ```
type AndroidTrack = Track<Box<dyn MediaSource>>;

/// What:
///     `open_track` probes one byte source as an audio track,
///     applies the held-file access policy,
///     and records the moving-picture room for a held file.
///     `source` is the byte stream and `held` is the held copy of the same file when one exists.
///     The returned `Result` is either a boxed `AndroidTrack` or a `PlayerError`.
/// Why:
///     An Android document provider can hand the app an unnamed descriptor or a pipe,
///     so this probe decides the format by its contents rather than its extension.
///     A held file may become complete while its first block is read,
///     and the FLAC reader can then learn its duration without a drive read.
///     Read failures,
///     including cancellation,
///     must stop this probe and reach the caller,
///     which is what the `?` operators do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openTrack(source: MediaSource, held?: HeldFile): AndroidTrack {
///   const [input, access] = prepare(source, held !== undefined && !held.isWhole());
///   const opened = Opened.open(input, access);
///   if (opened.kind !== "Ready") throw PlayerError.noAudioTrack();
///   ...
///   return opened.track;
/// }
/// ```
fn open_track(
    source: Box<dyn MediaSource>,
    held: Option<&HeldFile>,
) -> Result<Box<AndroidTrack>, PlayerError> {
    // What:
    //     `held.is_some_and(held_file_is_not_whole)` asks whether a held file exists and is not yet whole.
    //     The named helper takes the `&HeldFile` out of the option and returns the negated whole question;
    //     using a function path avoids a closure that captures nothing.
    // Why:
    //     A partial held file must use `Access::Held`,
    //     because asking the format reader to seek to its end would wait for the drive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const partial = held !== undefined && !held.isWhole();
    // ```
    let partial = held.is_some_and(held_file_is_not_whole);
    // What:
    //     `prepare(source, partial)` returns the input wrapper and the access mode together.
    //     `source` moves into `prepare`; it becomes either the same source, a replay-window wrapper,
    //     or the held source handed onward to the format reader.
    //     `access` is `ForwardOnly` for an unseekable pipe, `Held` for a partial held source, or `Complete`.
    // Why:
    //     The shared library decides whether streaming or complete access is safe from these two facts,
    //     and the player must use the wrapped input it returns rather than the original source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [input, access] = prepare(source, partial);
    // ```
    let (input, access) = prepare(source, partial);
    // What:
    //     `Opened::open(input, access)` probes the source and returns `Opened::Ready(track)` or `Opened::Other(source)`.
    //     The `?` propagates an error from the probe; the `let ... else` runs only for the ready case.
    //     `mut track` allows this function to modify the track while finishing the open.
    //     `return Err(PlayerError::no_audio_track())` turns an unclaimed input into the fixed unsupported error.
    // Why:
    //     A file with no playable audio track is a refusal the UI understands,
    //     while a damaged or unreadable file must keep its original error from the probe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = Opened.open(input, access);
    // if (opened.kind !== "Ready") throw PlayerError.noAudioTrack();
    // let track = opened.track;
    // ```
    let Opened::Ready(mut track) = Opened::open(input, access)? else {
        return Err(PlayerError::no_audio_track());
    };
    // What:
    //     `if let Some(file) = held` runs the block only when a held file was supplied.
    //     `file` borrows the held file for the duration of the block.
    // Why:
    //     Only a source backed by a held file has read-ahead memory whose room this code can adjust.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held !== undefined) { const file = held; ... }
    // ```
    if let Some(file) = held {
        // What:
        //     This `if` is an `if let` chain with two conditions together.
        //     `partial` must be true, meaning the file was not whole when opening began;
        //     `let Track::Flac(flac) = track.as_mut()` runs only for the FLAC variant
        //     and borrows it as `&mut FlacPlayback` through `track.as_mut()`;
        //     `file.is_whole()` is the second condition, true when the held file became complete while reading.
        //     When all three hold, `flac.recover_duration()?` scans the held tail for the FLAC total frame count;
        //     its `?` returns a read error if that scan fails.
        // Why:
        //     A small recording can become wholly resident while reading its first block.
        //     Its tail then costs no drive access and can provide a missing duration,
        //     while a FLAC that was already whole had its duration from the header,
        //     and non-FLAC formats do not have this late recovery step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (partial && track.kind === "Flac" && file.isWhole()) {
        //   track.recoverDuration();
        // }
        // ```
        if partial
            && let Track::Flac(flac) = track.as_mut()
            && file.is_whole()
        {
            flac.recover_duration()?;
        }
        // What:
        //     `track.duration_secs()` asks the opened format reader for its known length in seconds.
        //     A value at or below zero means the end is still unknown.
        // Why:
        //     The read-ahead policy needs the duration, together with whether a moving picture is present,
        //     to decide how many bytes a film may hold ahead of the place heard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seconds = track.durationSecs();
        // ```
        let seconds = track.duration_secs();
        // What:
        //     `truepeak_core::held_container::set_picture_room` receives the held file,
        //     `track.has_video()`, and `Option<f64>` duration where `(seconds > 0.0).then_some(seconds)`
        //     produces `Some(seconds)` only for a positive duration and `None` for unknown or zero.
        // Why:
        //     The held file's room is capped for a film with a known length,
        //     while a still cover, an audio-only file, or an unknown length keeps the full room.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setPictureRoom(file, track.hasVideo(), seconds > 0 ? seconds : undefined);
        // ```
        truepeak_core::held_container::set_picture_room(
            file,
            track.has_video(),
            (seconds > 0.0).then_some(seconds),
        );
    }
    // What:
    //     `Ok(track)` wraps the finished boxed track as the success result of this probe.
    // Why:
    //     The caller receives the one playable track with its held-file policy already applied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return track;
    // ```
    return Ok(track);
}

/// What:
///     `held_file_is_not_whole` is the named predicate passed to `Option::is_some_and`
///     when deciding whether a held file needs streaming access.
/// Why:
///     A closure that captures nothing can be replaced by a function path,
///     and this question is clearer under a name than repeated inline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const heldFileIsNotWhole = (file: HeldFile): boolean => !file.isWhole();
/// ```
fn held_file_is_not_whole(file: &HeldFile) -> bool {
    // What:
    //     `!file.is_whole()` negates the question of whether every byte of the held file is in memory.
    // Why:
    //     A partial file must be opened with the held access policy rather than the complete-file policy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !file.isWhole();
    // ```
    return !file.is_whole();
}

/// What:
///     `open_media_source_with_held` opens a source that may already have a held copy,
///     and returns it as the player's `Source` trait object.
///     `held` is optional because a provider pipe or plain file has no read-ahead copy.
/// Why:
///     The engine receives either a held source or a plain source from the read-ahead layer and passes both here,
///     and the opening probe uses the same call to test a held track before loading it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openMediaSourceWithHeld(source: MediaSource, held?: HeldFile): Source {
///   return openTrack(source, held);
/// }
/// ```
pub(crate) fn open_media_source_with_held(
    source: Box<dyn MediaSource>,
    held: Option<HeldFile>,
) -> Result<Box<dyn Source>, PlayerError> {
    // What:
    //     `open_track(source, held.as_ref())` opens the track while borrowing the held option,
    //     `held.as_ref()` converts `Option<HeldFile>` into `Option<&HeldFile>` without moving the file,
    //     the `?` unwraps the returned track or returns its error,
    //     and `Ok(...)` lets the boxed `AndroidTrack` coerce to the boxed `dyn Source` this function returns.
    // Why:
    //     The opening function only needs to read the held file,
    //     and keeping the owned option here lets the caller retain its handle while the track opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openTrack(source, held);
    // ```
    return Ok(open_track(source, held.as_ref())?);
}

/// What:
///     `open_media_source` opens a source with no held copy.
///     It is the entry used by descriptor probes and in-memory sources that the read-ahead layer does not hold.
/// Why:
///     Not every caller has a held file,
///     and this wrapper keeps those calls short without duplicating the probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openMediaSource(source: MediaSource): Source {
///   return openMediaSourceWithHeld(source, undefined);
/// }
/// ```
pub(crate) fn open_media_source(
    source: Box<dyn MediaSource>
) -> Result<Box<dyn Source>, PlayerError> {
    // What:
    //     `open_media_source_with_held(source, None)` delegates with the absent `Option` value.
    // Why:
    //     A source without held bytes still follows the same format probe and error handling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openMediaSourceWithHeld(source, undefined);
    // ```
    return open_media_source_with_held(source, None);
}

/// What:
///     `open(path)` opens a named file through the same read-ahead and decoder path as a descriptor.
///     It calls `File::open(path)?` to get an owned handle,
///     then passes it to `open_file` with `false` for measuring.
///     The `?` converts a file-open failure into `PlayerError::Io` and returns it.
/// Why:
///     A path is the convenience entry for tests and code that already know the filename;
///     the descriptor entry below serves Android providers that have no name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function open(path: string): Source {
///   return openFile(fsOpenSync(path), false);
/// }
/// ```
pub fn open(path: &Path) -> Result<Box<dyn Source>, PlayerError> {
    // What:
    //     `File::open(path)` opens the filesystem path as an owned handle;
    //     `?` propagates an error as a `PlayerError::Io` before `open_file` is called.
    //     The second argument `false` says this is not a measuring-thread open.
    // Why:
    //     Opening by path still goes through the held-file matching and paced-read logic exactly as a descriptor does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openFile(fsOpenSync(path), false);
    // ```
    return open_file(File::open(path)?, false);
}

/// What:
///     `duplicate` makes a new owned `File` from a borrowed raw descriptor Kotlin passed in.
///     `fd: RawFd` is the bare `i32` descriptor and `BorrowedFd::borrow_raw(fd)` is an `unsafe` view
///     that does not own or close the descriptor;
///     `borrowed.try_clone_to_owned()?` asks the operating system for a new owned descriptor pointing at the same open file,
///     and `File::from(...)` wraps that owned descriptor as an owned `File`.
///     The function returns `PlayerError::Unsupported("invalid file descriptor")` for `fd < 0`.
/// Why:
///     Kotlin still owns the original descriptor across the JNI call,
///     so this file closes only its duplicate when the decoder is replaced.
///     The `unsafe` contract is why the comment above the call states the caller keeps the original open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function duplicate(fd: number): File {
///   if (fd < 0) throw new PlayerError.Unsupported("invalid file descriptor");
///   return duplicateDescriptor(fd);
/// }
/// ```
fn duplicate(fd: RawFd) -> Result<File, PlayerError> {
    // What:
    //     `fd < 0` tests for the negative descriptor value used to signal an invalid handle.
    //     When true, `return Err(PlayerError::Unsupported("invalid file descriptor".to_owned()))`
    //     allocates the owned message and returns the unsupported error.
    // Why:
    //     A negative integer is not an open file,
    //     and rejecting it before building a borrowed descriptor avoids relying on undefined foreign-handle behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fd < 0) throw new PlayerError.Unsupported("invalid file descriptor");
    // ```
    if fd < 0 {
        return Err(PlayerError::Unsupported(
            "invalid file descriptor".to_owned(),
        ));
    }
    // What:
    //     `unsafe { BorrowedFd::borrow_raw(fd) }` wraps the raw integer in a borrowed descriptor value.
    //     `try_clone_to_owned()?` duplicates the underlying open file into an owned descriptor,
    //     returning an `io::Error` propagated by `?` if the system refuses.
    // Why:
    //     Duplicating gives this decoder its own descriptor to close,
    //     while Kotlin retains the original until it decides to release it.
    // Gotcha:
    //     The JNI caller and the Android service must keep `fd` open for this whole synchronous call;
    //     storing the borrowed value or closing it here would violate the `unsafe` contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned = duplicateDescriptor(fd);
    // ```
    // SAFETY: JNI and the service keep the borrowed file open through this
    // synchronous call. The borrowed handle is never stored or closed here.
    let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };
    // What:
    //     `File::from(borrowed.try_clone_to_owned()?)` wraps the new owned descriptor in an owned `File`,
    //     which closes that duplicate when it is dropped.
    // Why:
    //     The decoder needs a Rust file value with ownership so it can read and later close only its copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new File(owned);
    // ```
    return Ok(File::from(borrowed.try_clone_to_owned()?));
}

/// What:
///     `open_borrowed_fd` opens a descriptor supplied by an Android content provider as a playable source.
///     It duplicates the descriptor first,
///     then calls `open_file` with `false` for measuring.
///     The `?` on `duplicate(fd)` returns an invalid-descriptor error before the file is opened.
/// Why:
///     Providers hand the app a borrowed descriptor whose name is unknown,
///     and the duplicate keeps the decoder's read-ahead path from closing the provider's own handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openBorrowedFd(fd: number): Source {
///   return openFile(duplicate(fd), false);
/// }
/// ```
pub fn open_borrowed_fd(fd: RawFd) -> Result<Box<dyn Source>, PlayerError> {
    // What:
    //     `duplicate(fd)?` obtains an owned duplicate handle or returns its error;
    //     `open_file` then applies held-file matching and the normal decoder probe,
    //     with `false` saying this is playback rather than a measuring-thread open.
    // Why:
    //     The provider's descriptor must be duplicated before this decoder can own and close its copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openFile(duplicate(fd), false);
    // ```
    return open_file(duplicate(fd)?, false);
}

/// What:
///     `open_borrowed_fd_for_measuring` opens a provider descriptor for the background measuring job.
///     It is the same as `open_borrowed_fd` except for the `true` measuring flag,
///     which makes `open_file` wrap the source with pacing when this thread has measuring turns.
/// Why:
///     The background meter opens a second descriptor for a track,
///     and its reads must wait behind what is heard instead of competing with playback on the card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openBorrowedFdForMeasuring(fd: number): Source {
///   return openFile(duplicate(fd), true);
/// }
/// ```
pub fn open_borrowed_fd_for_measuring(fd: RawFd) -> Result<Box<dyn Source>, PlayerError> {
    // What:
    //     `duplicate(fd)?` duplicates the provider's descriptor or returns its error,
    //     and `open_file(..., true)` marks the open as a measuring open.
    // Why:
    //     Measuring reads must use the paced source and never keep playback waiting behind them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openFile(duplicate(fd), true);
    // ```
    return open_file(duplicate(fd)?, true);
}

/// What:
///     `open_file` picks the source wrapper for one owned file and hands it to the shared decoder.
///     `measuring` says whether this open belongs to the background meter rather than playback.
///     The branches are:
///     a held file already matching this descriptor,
///     a measuring thread's paced file,
///     a thread that takes turns for measuring reads,
///     and a plain file.
/// Why:
///     One open entry must preserve which bytes are already in memory,
///     which reads must wait behind playback,
///     and whether a measuring open should never touch the drive ahead of the playing track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFile(file: File, measuring: boolean): Source {
///   const held = joinedForFile(file);
///   if (held) return openMediaSourceWithHeld(readerSource(held, file.byteLen()), held);
///   if (measuring) return openMediaSource(forMeasuring(file));
///   const turns = turnsOfThisThread();
///   if (turns) return openMediaSource(new TakingTurns(file, turns));
///   return openMediaSource(file);
/// }
/// ```
fn open_file(
    file: File,
    measuring: bool,
) -> Result<Box<dyn Source>, PlayerError> {
    // What:
    //     `crate::read_ahead_held_file::joined_for_file(&file)` asks the read-ahead registry
    //     whether this open file matches a file already held in memory,
    //     borrowing the file with `&file` so ownership remains here.
    //     When it matches, `held` is a clone of that held file.
    // Why:
    //     A second open of the same unchanged file should read its held bytes rather than the card,
    //     and matching by the open handle's identity avoids trusting only a path that may have been renamed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = joinedForFile(file);
    // ```
    if let Some(held) = crate::read_ahead_held_file::joined_for_file(&file) {
        // What:
        //     `crate::read_ahead::reader_source(&held, file.byte_len())` builds a decoder source
        //     over a new reader of the held bytes, with the file's length as a `u64` or `None`.
        //     `Box::new(source)` puts that source behind the trait-object pointer,
        //     and `Some(held)` moves the held handle into the open call so the room can be adjusted.
        // Why:
        //     The held source reads from memory while still presenting the format reader with the file's length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = readerSource(held, file.byteLen());
        // return openMediaSourceWithHeld(source, held);
        // ```
        let source = crate::read_ahead::reader_source(&held, file.byte_len());
        return open_media_source_with_held(Box::new(source), Some(held));
    }
    // What:
    //     `if measuring` selects the branch for a background measuring open.
    //     `crate::read_ahead::for_measuring(file)` moves the file into the paced measuring source.
    // Why:
    //     A measuring thread's reads must take turns behind what is heard,
    //     and this branch only runs when no held copy already answered the open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (measuring) return openMediaSource(forMeasuring(file));
    // ```
    if measuring {
        return open_media_source(crate::read_ahead::for_measuring(file));
    }
    // What:
    //     `crate::measuring_reads_take_turns::turns_of_this_thread()` returns the thread's measuring turns
    //     when this thread belongs to a measuring job, and `None` for playback.
    //     When present, `TakingTurns::new(file, turns)` wraps the file so each read takes its turn,
    //     and `Box::new(taking)` gives it to `open_media_source`.
    // Why:
    //     A measuring job may open through this descriptor path without the `measuring` flag;
    //     the thread-local turns identify it and pace its reads the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const turns = turnsOfThisThread();
    // if (turns) return openMediaSource(new TakingTurns(file, turns));
    // ```
    if let Some(turns) = crate::measuring_reads_take_turns::turns_of_this_thread() {
        let taking = crate::measuring_reads_take_turns::TakingTurns::new(file, turns);
        return open_media_source(Box::new(taking));
    }
    // What:
    //     `open_media_source(Box::new(file))` boxes the plain file as a source and runs the format probe.
    // Why:
    //     With no held copy and no measuring pacing, the owned file is the entire source the decoder needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openMediaSource(file);
    // ```
    return open_media_source(Box::new(file));
}

/// What:
///     `is_half_scale_sample` checks that a decoded WAV block holds exactly the expected half-scale sample `0.5`.
///     It takes the sample block by value as `Result::is_ok_and` supplies it.
/// Why:
///     The self-test proves the decoder did real PCM math rather than returning silence,
///     and a named predicate avoids an avoidable closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHalfScaleSample = (samples: number[]): boolean => samples.length === 1 && samples[0] === 0.5;
/// ```
fn is_half_scale_sample(samples: Vec<f32>) -> bool {
    // What:
    //     `samples == [0.5]` compares the decoded vector with a one-element array containing 0.5,
    //     using the standard equality that compares the vector's elements with the array's.
    // Why:
    //     A silent decoder would produce zeros, so this exact value shows the PCM path produced the signed sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return samples.length === 1 && samples[0] === 0.5;
    // ```
    return samples == [0.5];
}

/// What:
///     `is_end_of_stream` checks that a following read returned an empty sample block.
/// Why:
///     The self-test's tiny WAV has one sample;
///     the next read must report end-of-stream as an empty vector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isEndOfStream = (samples: number[]): boolean => samples.length === 0;
/// ```
fn is_end_of_stream(samples: Vec<f32>) -> bool {
    // What:
    //     `samples.is_empty()` is true for a zero-length vector.
    // Why:
    //     The player's source trait uses an empty vector as its end-of-stream marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return samples.length === 0;
    // ```
    return samples.is_empty();
}

/// What:
///     The on-device JNI self-test builds one signed 16-bit mono RIFF WAV in memory and opens it.
///     `self_test` returns true only when the source reports the expected rate and channel count,
///     yields exactly one sample of `0.5` for the half-scale input,
///     and then yields an empty end-of-stream block.
/// Why:
///     This test does not need a fixture file on the device and proves the shared decoder is linked and working.
///     The expected half-scale value makes a silent decoder fail as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selfTest(): boolean {
///   const bytes = buildMono16BitRiffWav(rate, 1 << 14);
///   const source = openMediaSource(new Cursor(bytes));
///   return source.spec().rate === rate && source.nextChunk()[0] === 0.5 && source.nextChunk().length === 0;
/// }
/// ```
pub(crate) fn self_test() -> bool {
    // What:
    //     `sample = (1_i16 << 14).to_le_bytes()` makes the two little-endian bytes of the signed sample `16384`.
    //     `1_i16 << 14` shifts one left by fourteen bits inside a signed 16-bit integer,
    //     producing a positive half-scale value whose decoded float is `0.5`.
    // Why:
    //     The RIFF WAV payload is little-endian,
    //     and a non-zero half-scale sample lets the test tell real decoding from silence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sample = new Uint8Array([0x00, 0x40]);
    // ```
    let sample = (1_i16 << 14).to_le_bytes();
    // What:
    //     `rate` is the Opus decoder's fixed output rate, borrowed from the shared crate;
    //     `width` is the sample's byte width (`2`) stored as `u16` for the format fields.
    // Why:
    //     Defining the WAV at a real rate and width makes the format chunk valid for the decoder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rate = opus.RATE;
    // const width = 2;
    // ```
    let rate = monochromatic_audio_decode::opus::RATE;
    let width = sample.len() as u16;
    // What:
    //     `channels = 1_u16` and `pcm = 1_u16` are the WAV format tag for uncompressed PCM and its channel count.
    // Why:
    //     One channel and PCM format are the simplest RIFF WAV layout the shared decoder accepts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const channels = 1;
    // const pcm = 1; // WAVE_FORMAT_PCM
    // ```
    let channels = 1_u16;
    let pcm = 1_u16;
    // What:
    //     `format` is the fourteen-byte `fmt ` chunk payload assembled by concatenating slices:
    //     the format tag, channel count, rate, byte rate (`rate * width`), block alignment (`width`),
    //     and the low two bytes of `i16::BITS` for the 16-bit depth.
    //     `&pcm.to_le_bytes()[..]` borrows each little-endian byte array as a slice for `concat`.
    // Why:
    //     The shared WAV reader needs a complete format chunk before it accepts the following `data` chunk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const format = concat(le16(pcm), le16(channels), le32(rate), le32(rate * width), le16(width), le16(16));
    // ```
    let format = [
        &pcm.to_le_bytes()[..],
        &channels.to_le_bytes(),
        &rate.to_le_bytes(),
        &(rate * u32::from(width)).to_le_bytes(),
        &width.to_le_bytes(),
        &i16::BITS.to_le_bytes()[..2],
    ]
    .concat();
    // What:
    //     `payload` assembles the RIFF body from `WAVEfmt `,
    //     which is the four-byte RIFF form type `WAVE` followed immediately by the four-byte `fmt ` chunk tag,
    //     then the format chunk's length in little-endian bytes,
    //     the format bytes,
    //     the `data` marker and the sample's length and bytes.
    // Why:
    //     A RIFF file starts with `RIFF`, a size and `WAVE`,
    //     then a sequence of little-endian chunk headers and payloads,
    //     and the WAV reader reads them in that order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const payload = concat(ascii("WAVE"), ascii("fmt "), le32(format.length), format, ascii("data"), le32(sample.length), sample);
    // ```
    let payload = [
        b"WAVEfmt ".as_slice(),
        &(format.len() as u32).to_le_bytes(),
        &format,
        b"data",
        &(sample.len() as u32).to_le_bytes(),
        &sample,
    ]
    .concat();
    // What:
    //     `bytes` prepends `RIFF`, its total payload length and then the payload,
    //     forming one complete in-memory RIFF WAV file.
    // Why:
    //     `Cursor::new(bytes)` can present those bytes as a `MediaSource` without any filesystem access.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = concat(ascii("RIFF"), le32(payload.length), payload);
    // ```
    let bytes = [
        b"RIFF".as_slice(),
        &(payload.len() as u32).to_le_bytes(),
        &payload,
    ]
    .concat();
    // What:
    //     `open_media_source(Box::new(Cursor::new(bytes)))` probes the in-memory WAV;
    //     `let Ok(mut source) = ... else { return false; }` returns false if the probe fails,
    //     and `mut source` allows the following reads to advance it.
    // Why:
    //     A failure to open this smallest valid WAV means the decoder stack is unusable on this device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let source;
    // try { source = openMediaSource(new Cursor(bytes)); } catch { return false; }
    // ```
    let Ok(mut source) = open_media_source(Box::new(Cursor::new(bytes))) else {
        return false;
    };
    // What:
    //     The chained `&&` checks the rate and channels first,
    //     then `source.next_chunk().is_ok_and(is_half_scale_sample)` requires the first decoded block to equal `[0.5]`,
    //     and `source.next_chunk().is_ok_and(is_end_of_stream)` requires the next block to be empty.
    //     Each `is_ok_and` returns false on an error or on a predicate mismatch.
    // Why:
    //     Checking both the format and two reads proves the decoder produces the correct sample,
    //     not just that opening succeeded, and that end-of-stream is reported as an empty block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return source.spec().rate === rate && source.spec().channels === channels
    //   && isHalfScaleSample(source.nextChunk()) && isEndOfStream(source.nextChunk());
    // ```
    return source.spec().rate == rate
        && source.spec().channels == channels
        && source.next_chunk().is_ok_and(is_half_scale_sample)
        && source.next_chunk().is_ok_and(is_end_of_stream);
}

/// What:
///     `#[cfg(test)] #[path = "decode_seek_tests.rs"] mod seek_tests;` declares the seek test sidecar.
///     `#[cfg(test)]` compiles it only for test builds,
///     and `#[path]` finds the file beside this one.
/// Why:
///     The package rule keeps unit tests in sidecars rather than shipped modules,
///     while still letting the tests reach the private opening functions here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./decode_seek_tests.ts";
/// ```
#[cfg(test)]
#[path = "decode_seek_tests.rs"]
mod seek_tests;
/// What:
///     `#[cfg(test)] #[path = "decode_tests.rs"] mod tests;` declares this file's main test sidecar.
/// Why:
///     Opening,
///     self-test and format selection tests live beside the code they exercise
///     without adding test-only items to the shipped module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./decode_tests.ts";
/// ```
#[cfg(test)]
#[path = "decode_tests.rs"]
mod tests;
