//! Decoding:
//!  turn an audio file (or an Android `content://` file descriptor) into interleaved `f32` PCM samples.
//!
//! One demux path (symphonia probes the container and demuxes packets) feeds two decode paths:
//!  symphonia's own decoders for FLAC/WAV/MP3/Vorbis/AAC/ALAC,
//!  and the `opus` crate (libopus) for Opus,
//!  because the symphonia 0.6 meta-crate exposes no
//! Opus decoder (the `symphonia-codec-opus` crate exists but is not wired into the `all` feature set).
//!
//! Three entry points all funnel into `open_media_source`,
//!  which probes and routes:
//! `open()` takes a filesystem `&Path` (used by desktop-style callers and tests);
//! `open_borrowed_fd()` takes a raw OS file descriptor handed over by Android (a
//! `content://` `ParcelFileDescriptor`) and is the path the on-device engine uses;
//! `open_media_source()` is the shared tail that both build on.
//!  Every returned decoder implements `Source`.

/// What:
///      `use std::fs::File;` brings the file-handle type into scope.
///  `File` is an owning handle to an open OS file;
///  dropping it closes the file.
/// Why:
///       We open the audio file and hand the handle to symphonia's stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open as fsOpen } from "node:fs/promises";
/// ```
use std::fs::File;

/// What:
///      `use std::os::fd::{BorrowedFd, RawFd};` imports two Unix file-descriptor types.
///  A file descriptor is just a small integer the OS uses to name an open file/socket.
///  `RawFd` is a plain type alias for `i32` (the raw integer itself;
///  siblings a reader might expect:
///  `u32` would be wrong because the OS uses `-1` to mean "no fd").
///  `BorrowedFd<'fd>` is a SAFE wrapper that says "I am only LOOKING at this fd,
///  and I will NOT close it when I'm done";
///  its sibling `OwnedFd` is the opposite ("I own this fd and WILL close it on drop").
///  The `'fd` is a lifetime:
///  it ties the borrow to how long the real owner stays alive.
/// Why:
///       Android hands us a bare integer fd that the JVM still owns;
///  we must borrow
///           (not own) it,
///  then duplicate it into our own `OwnedFd` so we never close the JVM's copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawFd = number;             // a bare OS file-descriptor integer
/// type BorrowedFd = number;        // same number, but "do not close" by convention
/// ```
use std::os::fd::{
    BorrowedFd,
    RawFd,
};

/// What:
///      `use std::path::Path;` imports the borrowed filesystem-path type.
///  `Path` is an unsized,
///  borrowed view of a path (sibling:
///  `PathBuf`,
///  the owned,
///  growable version,
///  like `&str` vs `String`).
/// Why:
///       `open` takes `&Path` because it only reads the path,
///  it does not need to own it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///      `use symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS;` imports the
///           Opus codec id constant (an `AudioCodecId`,
///  a newtype around `u32`,
///  value 0x1001).
///  In 0.5 this was the top-level `CODEC_TYPE_OPUS`;
///  0.6 moved well-known codec ids into a `well_known` sub-module and made each codec family
///           (audio/video/subtitle) its own id type.
/// Why:
///       We compare the track's codec id against it to route Opus to libopus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CODEC_ID_OPUS } from "symphonia/codecs/audio/wellKnown";
/// ```
use symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS;

/// What:
///      `use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};`
///           imports decode machinery from the 0.6 `audio` codec sub-module:
///           `AudioDecoder` (the trait every audio decoder implements;
///  was the un-prefixed `Decoder` in 0.5,
///  renamed because 0.6 also has video and subtitle decoder traits),
///  `AudioDecoderOptions` (decoder knobs;
///  we use defaults,
///  which keep gapless playback on;
///  was `DecoderOptions` in 0.5).
/// Why:
///       `SymphoniaSource` holds a `Box<dyn AudioDecoder>` and builds it with default options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioDecoder, AudioDecoderOptions } from "symphonia/codecs/audio";
/// ```
use symphonia::core::codecs::audio::{
    AudioDecoder,
    AudioDecoderOptions,
};

/// What:
///      `use symphonia::core::codecs::CodecParameters;` imports the enum a track's codec parameters come in (audio,
///  video or subtitle).
///  Its `audio` method selects the audio variant,
///  and the code passes that method by path to `and_then`.
/// Why:
///       Three places read the audio parameters of a track;
///  naming the method replaces a closure at each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CodecParameters } from "symphonia/codecs";
/// ```
use symphonia::core::codecs::CodecParameters;
use symphonia::core::codecs::video::VideoCodecId;
use symphonia::core::codecs::video::well_known::CODEC_ID_MJPEG;
use symphonia::core::common::FourCc;

/// What:
///      `use symphonia::core::errors::Error;` imports symphonia's own error enum
///           (IoError,
///  DecodeError,
///  ResetRequired,
///  ...).
///  Same path and variants as 0.5.
/// Why:
///       We match its variants to skip a bad packet apart from real failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SymphoniaError } from "symphonia/errors";
/// ```
use symphonia::core::errors::Error;

/// What:
///      `use symphonia::core::formats::probe::Hint;` imports a struct that gives the
///           prober a hint (like the file extension) to speed format detection.
///  In 0.5 this lived at `symphonia::core::probe::Hint`;
///  0.6 moved the whole `probe` module under `formats`.
/// Why:
///       We pass the file extension so probing is fast and reliable (and pass an EMPTY hint on the fd path,
///  where no filename exists).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Hint } from "symphonia/formats/probe";
/// ```
use symphonia::core::formats::probe::Hint;

/// What:
///      `use symphonia::core::formats::{...};` imports demuxer types:
///  `FormatOptions`
///           (demux knobs,
///  defaults),
///  `FormatReader` (the trait a demuxed container implements:
///  lists tracks,
///  yields packets),
///  `SeekMode` (Accurate vs Coarse),
///           `SeekTo` (where to seek:
///  by time or by frame),
///  `Track` (one track's id + codec params + timing),
///  `TrackType` (audio / video / subtitle,
///  used to ask for the first audio track).
/// Why:
///       We probe into a `FormatReader`,
///  pick the first audio `Track`,
///  pull packets,
///  and seek by absolute frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormatOptions, FormatReader, SeekMode, SeekTo, Track, TrackType } from "symphonia/formats";
/// ```
use symphonia::core::formats::{
    FormatOptions,
    FormatReader,
    Track,
    TrackType,
};
use symphonia::core::units::TimeBase;

/// What:
///      `use symphonia::core::io::{MediaSource, MediaSourceStream};` imports two io types.
///  `MediaSource` is the TRAIT (interface) symphonia reads raw bytes through:
///  anything that can be read AND seeked (a `File` qualifies).
///  `MediaSourceStream` is the buffered wrapper symphonia layers on top of a `MediaSource`.
/// Why:
///       `open_media_source` accepts any `Box<dyn MediaSource>` (a file,
///  or an fd wrapped in a `File`) and feeds it to a `MediaSourceStream` for the probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MediaSource, MediaSourceStream } from "symphonia/io";
/// ```
use symphonia::core::io::{
    MediaSource,
    MediaSourceStream,
};

/// What:
///      `use symphonia::core::meta::MetadataOptions;` imports the tag/meta reader knobs
///           (we pass defaults;
///  we ignore tags entirely).
/// Why:
///       The probe call requires a `MetadataOptions` argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MetadataOptions } from "symphonia/meta";
/// ```
use symphonia::core::meta::MetadataOptions;

/// What:
///      `use crate::error::PlayerError;` imports our one app-wide error type.
///  `crate::` means "from the root of this crate" (sibling form:
///  `super::` = parent module,
///           `self::` = current module).
/// Why:
///       Every fallible function here returns `PlayerError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "@/error";
/// ```
use crate::error::PlayerError;

/// What:
///     Import the sound remembered for a near seek and the step that cuts decoded sound at the place,
///     from the crate both apps share.
/// Why:
///     Both apps must treat a seek alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LastSound, dropBeforeThePlace } from "truepeak-core/seek-to-the-place";
/// ```
use truepeak_core::seek_to_the_place::{
    LastSound,
    drop_before_the_place,
};

/// What:
///     `#[path = "decode_seek.rs"] mod seeking;` declares a child module in the neighbouring file.
/// Why:
///     The steps that move a demuxer are kept apart from the decode loop,
///     which keeps this file within its length limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as seeking from "./decode_seek";
/// ```
#[path = "decode_seek.rs"]
mod seeking;

/// What:
///     `pub(crate) use` hands these two on to the rest of this crate under the name of this module.
/// Why:
///     `opus.rs` seeks the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { placeOf, seekFormat } from "./decode_seek";
/// ```
pub(crate) use seeking::{
    frames_from_ticks,
    place_of,
    seek_format,
};

/// What:
///     Import the two functions only this module uses.
/// Why:
///     The `seek` method of `SymphoniaSource` needs them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatOf, reopenAfterTheEnd } from "./decode_seek";
/// ```
use seeking::{
    format_of,
    reopen_after_the_end,
};

/// What:
///      `use crate::opus::OpusSource;` imports the Opus-specific decoder source defined
///           in our sibling `opus.rs` module.
/// Why:
///       `open_media_source()` constructs an `OpusSource` when the track is Opus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpusSource } from "./opus";
/// ```
use crate::opus::OpusSource;

// What:     `#[derive(Clone, Copy, Debug)]` auto-generates three traits: `Clone` (explicit
//           duplication), `Copy` (cheap implicit bitwise copy on assignment, since every
//           field is a plain number), `Debug` (`{:?}` printing).
// Why:      `Copy` lets us return an `AudioSpec` by value freely without ownership
//           ceremony; `Debug` helps tests print mismatches.
//
// In TS you'd write (pseudocode):
// ```ts
// // no decorator; just an interface below
// ```
#[derive(Clone, Copy, Debug)]
/// What:
///      `pub struct AudioSpec { ... }` declares a public record describing a decoded stream's shape.
///  Fields:
///           - `rate: u32`.
///  Unsigned 32-bit integer of samples-per-second (e.g. 44100,
///             48000).
///  Siblings a reader might expect:
///  `u16` (too small for 96000/192000),
///             `u64`/`usize` (overkill),
///  `i32` (rate is never negative).
///           - `channels: u16`.
///  Channel count (1 = mono,
///  2 = stereo).
///  Siblings:
///  `u8` (would fit,
///  but `u16` is the conventional audio-API width),
///  `usize` (that's for memory indexing),
///  `u32` (more range than any real layout needs).
///           - `duration_secs: f64`.
///  Track length in seconds as a 64-bit float.
///  Sibling:
///             `f32` (too coarse for long tracks),
///  `u64` frames (the UI thinks in seconds),
///             `Duration` (we standardised on bare f64 seconds across the engine).
/// Why:
///       Callers (engine,
///  UI,
///  tests) need rate + channels to configure the audio output
///           and the seek/position bar's total length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AudioSpec = { rate: number; channels: number; durationSecs: number };
/// ```
pub struct AudioSpec {
    /// What:
    ///      `pub rate: u32`.
    ///  Samples per second;
    ///  see the struct comment for the type choice.
    /// Why:
    ///       The audio output needs the native rate to set up the stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate: number;
    /// ```
    pub rate: u32,
    /// What:
    ///      `pub channels: u16`.
    ///  Channel count;
    ///  see the struct comment for the type choice.
    /// Why:
    ///       Interleaving and the output layout both need the channel count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    pub channels: u16,
    /// What:
    ///      `pub duration_secs: f64`.
    ///  Total seconds;
    ///  see the struct comment for the type choice.
    /// Why:
    ///       The seek bar's maximum and the "x:xx / y:yy" label use it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs: number;
    /// ```
    pub duration_secs: f64,
}

/// What:
///      `pub trait Source: Send { ... }` declares an interface (`trait`) that any decode source must implement.
///  `: Send` is a SUPERTRAIT bound meaning "values of this type are safe to move to another thread".
///  Sibling bound:
///  `Sync` ("safe to share by reference across threads") which we do NOT require,
///  because only one thread (the engine) ever touches a `Source`.
/// Why:
///       The engine runs on its own thread and owns the active source,
///  so the source must be `Send`.
///  The trait lets symphonia and Opus sources be used interchangeably behind `Box<dyn Source>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Source {
///   spec(): AudioSpec;
///   nextChunk(): number[];   // empty array means EOF
///   seek(secs: number): void;
/// }
/// ```
pub trait Source: Send {
    /// What:
    ///      `fn spec(&self) -> AudioSpec;` a method signature (no body,
    ///  the implementor provides it).
    ///  `&self` borrows the source read-only.
    /// Why:
    ///       Callers query rate/channels/duration without consuming it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec(): AudioSpec;
    /// ```
    fn spec(&self) -> AudioSpec;

    /// What:
    ///      `fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError>;`.
    ///  `&mut self` = exclusive borrow (decoding advances internal state).
    ///  `Vec<f32>` is an owned,
    ///           growable array of 32-bit floats (sibling:
    ///  `&[f32]` borrowed slice,
    ///  `[f32; N]` fixed array);
    ///  we return owned so the caller can keep it past this call.
    ///  An EMPTY `Vec` is the agreed signal for end-of-stream.
    /// Why:
    ///       Pull the next block of interleaved samples,
    ///  or learn we are done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): number[]; // [] means EOF
    /// ```
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError>;

    /// What:
    ///      `fn seek(&mut self, secs: f64) -> Result<(), PlayerError>;`.
    ///  `Result<(), E>` means "succeeds with no value,
    ///  or fails with E";
    ///  `()` is the empty/unit type
    ///           (like `void`).
    /// Why:
    ///       Jump playback to a position in seconds.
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

/// Nanoseconds in one second,
/// as the float used to turn container time into seconds.
const NANOS_PER_SECOND: f64 = 1_000_000_000.0;

/// Length in seconds from the container's media info,
/// for containers such as Matroska whose track carries no frame count.
pub(crate) fn container_duration_secs(format: &dyn FormatReader) -> Option<f64> {
    let info = format.media_info();
    let duration = info.duration?;
    let time_base = info.time_base?;
    let time = time_base.calc_duration(duration)?;
    let seconds = time.as_nanos() as f64 / NANOS_PER_SECOND;
    if !seconds.is_finite() || seconds <= 0.0 {
        return None;
    }
    return Some(seconds);
}

/// Length of `track` in seconds,
/// from its frame count when that and its rate are known,
/// else from the container.
fn audio_sample_rate(track: &Track) -> Option<u32> {
    let params = track
        .codec_params
        .as_ref()
        .and_then(CodecParameters::audio)?;
    return params.sample_rate;
}

fn track_duration_secs(
    format: &dyn FormatReader,
    track: &Track,
) -> Option<f64> {
    let sample_rate = match audio_sample_rate(track) {
        Some(rate) if rate > 0 => Some(rate),
        _ => None,
    };
    if let (Some(frames), Some(used_rate)) = (track.num_frames, sample_rate) {
        return Some(frames as f64 / f64::from(used_rate));
    }
    return container_duration_secs(format);
}

/// Whether `track` is a video track that shows a moving picture.
/// A still cover is container metadata,
/// an attachment,
/// or a video track of a still-picture codec.
fn track_shows_moving_picture(track: &Track) -> bool {
    if track.track_type() != Some(TrackType::Video) {
        return false;
    }
    let Some(CodecParameters::Video(video)) = track.codec_params.as_ref() else {
        return false;
    };
    let still_codes = [
        CODEC_ID_MJPEG,
        VideoCodecId::new(FourCc::new(*b"png ")),
        VideoCodecId::new(FourCc::new(*b"jpeg")),
        VideoCodecId::new(FourCc::new(*b"jpe ")),
        VideoCodecId::new(FourCc::new(*b"webp")),
        VideoCodecId::new(FourCc::new(*b"gif ")),
    ];
    return !still_codes.contains(&video.codec);
}

/// Gives a held file with a moving picture only a stretch ahead of its place.
fn limit_held_picture(
    held: Option<&monochromatic_file_read_ahead::HeldFile>,
    format: &dyn FormatReader,
    track: &Track,
) {
    let Some(file) = held else {
        return;
    };
    let has_picture = format.tracks().iter().any(track_shows_moving_picture);
    let full_room = file.full_room_bytes();
    let length_secs = track_duration_secs(format, track);
    let stamp = file.stamp();
    let room = match (has_picture, length_secs, stamp) {
        (true, Some(length), Some(opened)) => {
            monochromatic_file_read_ahead::picture_room(opened.size, length, full_room)
        }
        _ => full_room,
    };
    file.allow(room, true);
}

/// What:
///      `pub fn open(path: &Path) -> Result<Box<dyn Source>, PlayerError>`.
///  `Box<dyn Source>` is an owning pointer to a heap value whose concrete type is erased to
///           "something implementing `Source`" (dynamic dispatch).
///  Siblings:
///  `Rc<dyn Source>` / `Arc<dyn Source>` are SHARED pointers;
///  we use `Box` because exactly one owner
///           (the engine) holds the source.
/// Why:
///       Open a file by path,
///  build a hint from its extension,
///  then hand it to the shared probe/route tail.
///  Used by path-based callers and tests;
///  the on-device engine uses `open_borrowed_fd` instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function open(path: string): Source { ... }
/// ```
pub fn open(path: &Path) -> Result<Box<dyn Source>, PlayerError> {
    // What:     `File::open(path)?`. `File::open` returns `Result<File, io::Error>`; the `?`
    //           operator UNWRAPS the `Ok` value, or RETURNS the error early (converting it
    //           to `PlayerError` via our `From` impl).
    // Why:      Get an OS handle to the audio file, or bail with an i/o error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = await fsOpen(path);
    // ```
    let file = File::open(path)?;
    let held = crate::read_ahead_held_file::joined_for_file(&file);

    // What:     `let mut hint = Hint::new();`. `Hint::new()` is a constructor returning an
    //           empty hint. `mut` marks the binding mutable so we can add the extension below.
    // Why:      A starting point to tell the prober the file's extension.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hint = new Hint();
    // ```
    let mut hint = Hint::new();

    // What:     `if let Some(ext) = path.extension().and_then(|e| e.to_str())`.
    //           `path.extension()` returns `Option<&OsStr>` (the extension, or `None`).
    //           `.and_then(OsStr::to_str)` runs the method only if present; `e.to_str()`
    //           converts the OS string to `Option<&str>` (fails on non-UTF-8). `if let
    //           Some(ext) = ...` runs the body only when both succeeded, binding the inner
    //           `&str` to `ext`. `OsStr::to_str` is passed by path.
    // Why:      Feed the extension as a hint so probing is fast/reliable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ext = extname(path).replace(/^\./, "");
    // if (ext) hint.withExtension(ext);
    // ```
    if let Some(ext) = path.extension().and_then(std::ffi::OsStr::to_str) {
        // What:     `hint.with_extension(ext);` records the extension on the hint.
        // Why:      Gives the prober a strong signal of the container format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hint.withExtension(ext);
        // ```
        hint.with_extension(ext);
    }

    // What:     `open_media_source(Box::new(file), hint)`. `Box::new(file)` heap-allocates
    //           the `File` and ERASES its concrete type to the `dyn MediaSource` trait object
    //           the tail wants. No trailing `;`, so this is the function's tail expression and
    //           its `Result` becomes our return value.
    // Why:      Delegate the probe-and-route work to the one shared place, passing the file as
    //           a generic media source plus the extension hint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openMediaSource(file, hint);
    // ```
    return open_media_source_with_held(Box::new(file), hint, held);
}

/// What:
///      `pub fn open_media_source(source: Box<dyn MediaSource>, hint: Hint) -> Result<Box<dyn Source>, PlayerError>`.
///           The shared probe-and-route tail.
///  `source` is an owning,
///  heap,
///  type-erased media source (a `File`,
///  or an fd wrapped in a `File`);
///  we take it BY VALUE (moved in) because the stream below consumes it.
///  `hint` is also moved in.
///  `Box<dyn Source>` is the single-owner boxed decoder (siblings `Rc`/`Arc` would be shared;
///  one owner suffices).
/// Why:
///       Both the path entry (`open`) and the fd entry (`open_borrowed_fd`) need identical
///           probe + track-routing logic;
///  keeping it here means the format detection lives in exactly one place.
///  The fd path carries no filename,
///  so its caller passes an empty `Hint` and relies on symphonia's content sniffing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openMediaSource(source: MediaSource, hint: Hint): Source { ... }
/// ```
pub fn open_media_source(
    source: Box<dyn MediaSource>,
    hint: Hint,
) -> Result<Box<dyn Source>, PlayerError> {
    return open_media_source_with_held(source, hint, None);
}

/// Reads only the header of a held file,
/// and gives it the stretch room when it has a moving picture.
pub(crate) fn limit_picture_room_of_held(
    held: &monochromatic_file_read_ahead::HeldFile,
    length: Option<u64>,
) {
    held.allow(
        monochromatic_file_read_ahead::FEWEST_PIECES * monochromatic_file_read_ahead::PIECE_BYTES,
        true,
    );
    let source = crate::read_ahead::reader_source_that_can_be_interrupted(held, length);
    let mss = MediaSourceStream::new(Box::new(source), Default::default());
    let hint = Hint::new();
    let format = match symphonia::default::get_probe().probe(
        &hint,
        mss,
        FormatOptions::default(),
        MetadataOptions::default(),
    ) {
        Ok(format) => format,
        Err(error) => {
            let ended =
                matches!(&error, Error::IoError(io) if io.kind() == std::io::ErrorKind::WouldBlock);
            if ended || held.is_spent() {
                return;
            }
            tracing::debug!(error = %error, "the next track's header could not be read");
            held.allow(held.full_room_bytes(), true);
            return;
        }
    };
    if let Some(track) = format.first_track_known_codec(TrackType::Audio).cloned() {
        limit_held_picture(Some(held), format.as_ref(), &track);
        return;
    }
    held.allow(held.full_room_bytes(), true);
}

/// The same probe and route,
/// given the held file the source reads when there is one.
pub(crate) fn open_media_source_with_held(
    source: Box<dyn MediaSource>,
    hint: Hint,
    held: Option<monochromatic_file_read_ahead::HeldFile>,
) -> Result<Box<dyn Source>, PlayerError> {
    // What:     `MediaSourceStream::new(source, Default::default())`. `source` is the already
    //           boxed media source, moved in. `Default::default()` builds the default options
    //           struct (type inferred from the arg).
    // Why:      symphonia reads bytes through this buffered stream wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mss = new MediaSourceStream(source, {});
    // ```
    let mss = MediaSourceStream::new(source, Default::default());

    // What:     `symphonia::default::get_probe().probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())?`.
    //           `get_probe()` returns the global format prober; `.probe(...)` sniffs the
    //           stream and returns `Result<Box<dyn FormatReader>>` (0.5's `.format(...)`
    //           returned a `ProbeResult`; 0.6 hands the reader back directly). `&hint` lends
    //           the hint read-only; `mss` is MOVED in (the stream is consumed); the option
    //           structs are now passed BY VALUE (0.5 took `&` references). Trailing `?`
    //           unwraps or returns.
    // Why:      Detect the container and obtain a demuxer for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const format = getProbe().probe(hint, mss, {}, {});
    // ```
    let format = symphonia::default::get_probe().probe(
        &hint,
        mss,
        FormatOptions::default(),
        MetadataOptions::default(),
    )?;

    // What:     a BLOCK expression `{ ... }` that produces a `(u32, bool, Track)` tuple and
    //           binds it to `(track_id, is_opus, track)`. The block scopes the immutable
    //           borrow of `format` (from `.first_track_known_codec()`) so it ends before we
    //           move `format` into the source below.
    // Why:      Read the track id, decide if it is Opus, and clone the track, then release
    //           the borrow so `format` is free to move.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [trackId, isOpus, track] = (() => {
    //   const t = format.firstTrackKnownCodec(TrackType.Audio);
    //   if (!t) throw new PlayerError.Unsupported("no audio track");
    //   const audio = t.codecParams?.audio();
    //   if (!audio) throw new PlayerError.Unsupported("track has no audio codec parameters");
    //   return [t.id, audio.codec === CODEC_ID_OPUS, structuredClone(t)];
    // })();
    // ```
    let (track_id, is_opus, track) = {
        // What:     `format.first_track_known_codec(TrackType::Audio)`. A 0.6 `FormatReader`
        //           helper: returns `Option<&Track>` for the first AUDIO track whose codec id
        //           is known (non-null). This replaces the 0.5 `tracks().iter().find(...)`.
        // Why:      Locate the first decodable audio track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const track = format.firstTrackKnownCodec(TrackType.Audio);
        // ```
        let track = format
            .first_track_known_codec(TrackType::Audio)
            // What:     `.ok_or_else(PlayerError::no_audio_track)?`. Converts the
            //           `Option<&Track>` into a `Result`: `Some(x)` -> `Ok(x)`, `None` ->
            //           `Err(PlayerError::no_audio_track())`; the named constructor runs only on
            //           `None`. Trailing `?` unwraps the `&Track` or returns the error.
            // Why:      A file with no audio track is unsupported; report it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!track) throw new PlayerError.Unsupported("no audio track");
            // ```
            .ok_or_else(PlayerError::no_audio_track)?;

        // What:     `track.codec_params.as_ref().and_then(CodecParameters::audio)`. In 0.6
        //           `Track::codec_params` is `Option<CodecParameters>` (an enum over
        //           audio/video/subtitle); `.as_ref()` turns `&Option<_>` into
        //           `Option<&CodecParameters>`; `.and_then(CodecParameters::audio)` maps it to
        //           `Option<&AudioCodecParameters>` (the audio variant) by passing the method by path.
        //           `.ok_or_else(PlayerError::no_audio_codec_parameters)?` unwraps or errors.
        // Why:      We need the audio codec id to decide whether this is Opus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const audio = track.codecParams?.audio();
        // if (!audio) throw new PlayerError.Unsupported("track has no audio codec parameters");
        // ```
        let audio_params = track
            .codec_params
            .as_ref()
            .and_then(CodecParameters::audio)
            .ok_or_else(PlayerError::no_audio_codec_parameters)?;

        // What:     `(track.id, audio_params.codec == CODEC_ID_OPUS, track.clone())`.
        //           `track.id` is a `u32` (Copy). `audio_params.codec == CODEC_ID_OPUS`
        //           compares the `AudioCodecId` new-types (both `Copy`, `Eq`).
        //           `track.clone()` DEEP-COPIES the `Track` (id + codec params + timing) so
        //           it outlives the `format` borrow. Tail expression -> block value.
        // Why:      We need an owned `Track` (carrying delay/num_frames/start_ts and the
        //           audio params) to hand the source after we move `format`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [track.id, audio.codec === CODEC_ID_OPUS, structuredClone(track)];
        // ```
        (track.id, audio_params.codec == CODEC_ID_OPUS, track.clone())
    };
    limit_held_picture(held.as_ref(), format.as_ref(), &track);

    // What:     `if is_opus { ... } else { ... }`. Branch on the Opus flag computed above
    //           (the `track`/`format` borrow has ended, so `format` can move).
    // Why:      Opus needs the libopus path; everything else uses symphonia.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isOpus) { ... } else { ... }
    // ```
    if is_opus {
        // What:     `OpusSource::new(format, track, track_id)?`. Calls the Opus source
        //           constructor, MOVING `format` and the owned `track` into it. `?` unwraps
        //           or returns the error.
        // Why:      Build the libopus-backed source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opusSource = OpusSource.create(format, track, trackId);
        // ```
        // The branch-local name differs from the moved-in `source` parameter so
        // the constructed decoder never shadows it.
        let opus_source = OpusSource::new(format, track, track_id)?;

        // What:     `Ok(Box::new(opus_source))`. `Box::new(opus_source)` heap-allocates and
        //           erases the concrete type to `dyn Source`; `Ok(...)` wraps it as the
        //           success value. Tail expression -> returned.
        // Why:      Hand back the boxed trait object on success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return opusSource;
        // ```
        return Ok(Box::new(opus_source));
    } else {
        // What:     `SymphoniaSource::new(format, track, track_id)?`. Builds the
        //           symphonia-decoder source, moving `format`/`track` in.
        // Why:      Decode FLAC/WAV/MP3/Vorbis/AAC/ALAC with symphonia.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const symphoniaSource = SymphoniaSource.create(format, track, trackId);
        // ```
        // The branch-local name differs from the moved-in `source` parameter so
        // the constructed decoder never shadows it.
        let symphonia_source = SymphoniaSource::new(format, track, track_id)?;

        // What:     `Ok(Box::new(symphonia_source))`. Same boxing/wrapping as above.
        // Why:      Return the boxed trait object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return symphoniaSource;
        // ```
        return Ok(Box::new(symphonia_source));
    }
}

/// What:
///      `pub fn open_borrowed_fd(fd: RawFd) -> Result<Box<dyn Source>, PlayerError>`.
///           `fd: RawFd` is a bare OS file-descriptor integer (`RawFd` is an alias for `i32`;
///           Android obtained it via `ParcelFileDescriptor.getFd()`).
///  `Box<dyn Source>` is the single-owner boxed decoder (siblings `Rc`/`Arc` shared;
///  one owner suffices).
/// Why:
///       The on-device engine plays `content://` audio that has no real filesystem path:
///           the JVM hands us an open fd it still owns.
///  We DUPLICATE that fd into our own descriptor (an `OwnedFd`) so our side owns only the copy and never closes the
///           JVM's original.
///  Closing the JVM's original would be a deterministic fdsan `SIGABRT` on API 30+ (the PFD fdsan-tags its fd).
///  The caller must pass `fd >= 0`
///           (`BorrowedFd::borrow_raw` panics on -1) and call this SYNCHRONOUSLY while the PFD is still alive,
///  so the dup lands before Kotlin's `use {}` closes the original.
/// Gotcha:
///    Passing `fd == -1` PANICS (a hard crash),
///  not a recoverable error;
///  the contract is "caller guarantees fd >= 0".
///  And the dup is mandatory:
///  borrowing the fd and skipping the dup would mean we read through a descriptor the JVM may close out from under us.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openBorrowedFd(fd: number): Source {
///   const dup = duplicateFd(fd);           // our own copy; closing it never touches the JVM's
///   const file = fileFromFd(dup);
///   return openMediaSource(file, new Hint()); // empty hint: no filename on an fd
/// }
/// ```
pub fn open_borrowed_fd(fd: RawFd) -> Result<Box<dyn Source>, PlayerError> {
    // SAFETY: `fd` is a valid, open descriptor for this synchronous call (the Kotlin
    // ParcelFileDescriptor is alive in its use{} block); it is only borrowed here.
    // What:     `let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };`. `BorrowedFd::borrow_raw`
    //           wraps the raw integer `fd` into a safe `BorrowedFd` value (one that will NOT
    //           close the fd on drop; sibling `OwnedFd::from_raw_fd` WOULD take ownership and
    //           close it). `unsafe { ... }` is an escape hatch promising the compiler we have
    //           checked a soundness invariant it cannot verify itself: that `fd` is a real,
    //           open descriptor and stays alive for the duration of this borrow (the SAFETY
    //           comment above states exactly why that holds). `borrow_raw` also PANICS if
    //           `fd == -1`.
    // Why:      We need a typed, ownership-aware view of the JVM's fd so we can duplicate it
    //           on the next line without ever taking ownership of (and thus closing) it.
    // Gotcha:   `unsafe` does NOT mean "this is dangerous magic"; it means "the compiler trusts
    //           ME here, so the SAFETY comment is load-bearing". Violating that promise is
    //           undefined behaviour, not a catchable exception.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const borrowed = wrapFdWithoutOwning(fd); // we promise fd is open + alive
    // ```
    let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };

    // What:     `let owned = borrowed.try_clone_to_owned()?;`. `try_clone_to_owned()` asks the
    //           OS to DUPLICATE the borrowed descriptor (a `dup`/`F_DUPFD_CLOEXEC` syscall),
    //           returning `Result<OwnedFd, io::Error>` — a brand-new fd that WE own and that
    //           closes itself when dropped (sibling `BorrowedFd`, which `borrowed` is, owns
    //           nothing). `?` unwraps the `OwnedFd` or returns the i/o error.
    // Why:      Our side must own an independent fd: when the JVM later closes its original
    //           (Kotlin's `use {}` block ends), our `owned` copy stays valid for the whole
    //           lifetime of the returned `Source`.
    // Gotcha:   `try_clone_to_owned` is a real syscall and CAN fail (out of descriptors); that
    //           is why it returns a `Result` and we propagate with `?`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned = duplicateFd(borrowed); // throws on failure; we now own this copy
    // ```
    let owned = borrowed.try_clone_to_owned()?;

    // What:     `let file = File::from(owned);`. `File::from(...)` is a conversion constructor
    //           that CONSUMES the `OwnedFd` and turns it into a `std::fs::File` (the `File`
    //           now owns the fd and will close it on drop; the `owned` binding is moved away
    //           and can no longer be used). Sibling conversions exist via `From`/`Into`, but
    //           `File::from(OwnedFd)` is the canonical one.
    // Why:      symphonia reads bytes through a `MediaSource`, and `std::fs::File` implements
    //           `MediaSource` (it can read AND seek); wrapping the dup'd fd in a `File` lets us
    //           reuse the same probe/route tail as the path-based `open`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = fileFromFd(owned);
    // ```
    let file = File::from(owned);
    if let Some(held) = crate::read_ahead_held_file::joined_for_file(&file) {
        let length = file.metadata().ok().map(|found| return found.len());
        let source = crate::read_ahead::reader_source(&held, length);
        return open_media_source_with_held(Box::new(source), Hint::new(), Some(held));
    }

    // What:     `opened_from_held(&file)` answers a media source over the engine's held file
    //           when it holds this same unchanged open file.
    // Why:      The estimate and the measuring take the bytes the engine already has instead of
    //           reading the drive again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = openedFromHeld(file); if (held !== undefined) return openMediaSource(held, new Hint());
    // ```
    if let Some(source) = opened_from_held(&file) {
        return open_media_source(source, Hint::new());
    }

    // What:     `open_media_source(Box::new(file), Hint::new())`. `Box::new(file)` heap-allocates
    //           the `File` and ERASES its type to the `dyn MediaSource` trait object the tail
    //           wants. `Hint::new()` is an EMPTY hint (no extension to give). No trailing `;`,
    //           so this is the tail expression and its `Result` is our return value.
    // Why:      A regular on-disk file (which a `content://` fd backs) is a seekable media
    //           source; hand it to the shared probe/route tail. We pass an empty hint because
    //           an fd carries no filename, so we rely on symphonia's byte-content sniffing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openMediaSource(file, new Hint());
    // ```
    // What:     `if let Some(turns)` runs the block only when there is a value.
    // Why:      a measuring thread of either job reads in turns, behind what is heard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (turns) return openMediaSource(new TakingTurns(file, turns), new Hint());
    // ```
    if let Some(turns) = crate::measuring_reads_take_turns::turns_of_this_thread() {
        let taking = crate::measuring_reads_take_turns::TakingTurns::new(file, turns);
        return open_media_source(Box::new(taking), Hint::new());
    }
    return open_media_source(Box::new(file), Hint::new());
}

/// A media source over the engine's held file of `file`,
/// when the engine holds that same unchanged file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedFromHeld(file: File): MediaSource | undefined {
///   const held = joinedForFile(file); if (held === undefined) return undefined;
///   return readerSource(held, metadataLength(file));
/// }
/// ```
fn opened_from_held(file: &File) -> Option<Box<dyn MediaSource>> {
    // What:     `crate::read_ahead_held_file::joined_for_file(file)?` finds the held file and
    //           leaves with `None` from this helper when there is none.
    // Why:      A file the engine does not hold is read from its descriptor as before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = joinedForFile(file); if (held === undefined) return undefined;
    // ```
    let held = crate::read_ahead_held_file::joined_for_file(file)?;
    // What:     `file.metadata().ok().map(...)` reads the file's length and wraps it as
    //           `Option<u64>`, or `None` when metadata cannot be read.
    // Why:      The held source answers the decoder's byte-length question with the same length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = tryMetadata(file)?.len;
    // ```
    let length = file.metadata().ok().map(|found| return found.len());
    // What:     `Some(Box::new(crate::read_ahead::reader_source(&held, length)))` builds a held
    //           source with its own reader, boxes it as a media source, and wraps it as some.
    // Why:      Its reads take the held bytes without moving the playing decoder's place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return boxed(readerSource(held, length));
    // ```
    return Some(Box::new(crate::read_ahead::reader_source(&held, length)));
}

/// The same for a track that is being measured:
/// it is read into memory where the memory limit allows it,
/// so its file is closed before a card can leave with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openBorrowedFdForMeasuring(fd: number): Source
/// ```
pub fn open_borrowed_fd_for_measuring(fd: RawFd) -> Result<Box<dyn Source>, PlayerError> {
    // SAFETY: as in `open_borrowed_fd`: the caller's descriptor is open for this whole call and is only borrowed.
    let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };
    // `?` hands a failed copy to the caller.
    let file = File::from(borrowed.try_clone_to_owned()?);
    // What:     `if let Some(source) = opened_from_held(&file)` takes the engine's held bytes when
    //           the engine holds this same unchanged file.
    // Why:      Measuring a song that plays now reads the bytes the engine already has, not the
    //           drive again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = openedFromHeld(file); if (held !== undefined) return openMediaSource(held, new Hint());
    // ```
    if let Some(source) = opened_from_held(&file) {
        return open_media_source(source, Hint::new());
    }
    return open_media_source(crate::read_ahead::for_measuring(file), Hint::new());
}

/// What:
///      `struct SymphoniaSource { ... }`.
///  A record holding the live decode state for a non-Opus track.
/// Why:
///       Bundles the demuxer + decoder + reusable buffer so `next_chunk`/`seek` can advance them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SymphoniaSource implements Source { format; decoder; trackId; spec; pending; nFrames; }
/// ```
struct SymphoniaSource {
    /// What:
    ///      `format: Option<Box<dyn FormatReader>>`.
    ///  `Option` (a value or nothing) because reopening takes the reader out before a new one is put in.
    ///  An owning,
    ///  heap,
    ///  type-erased demuxer.
    ///           (Sibling pointers `Rc`/`Arc` would be shared;
    ///  this is single-owner.)
    /// Why:
    ///       We pull packets from it each `next_chunk`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// format: FormatReader;
    /// ```
    format: Option<Box<dyn FormatReader>>,
    /// The track's time base,
    /// for packet timestamps.
    time_base: Option<TimeBase>,
    /// What:
    ///      `decoder: Box<dyn AudioDecoder>`.
    ///  Owning,
    ///  heap,
    ///  type-erased audio decoder
    ///           (0.6 renamed the 0.5 `Decoder` trait to `AudioDecoder`).
    /// Why:
    ///       Turns packets into PCM audio buffers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decoder: AudioDecoder;
    /// ```
    decoder: Box<dyn AudioDecoder>,
    /// What:
    ///      `track_id: u32`.
    ///  The id of the track we decode (a packet stream may interleave several tracks).
    ///  `u32` because symphonia ids are `u32` (sibling `usize` would force casts against the API).
    /// Why:
    ///       Skip packets that belong to other tracks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// trackId: number;
    /// ```
    track_id: u32,
    /// What:
    ///      `spec: AudioSpec`.
    ///  The cached rate/channels/duration.
    ///  NOTE:
    ///  for some codecs
    ///           (AAC/ALAC in MP4) the channel count is unknown until the first packet is decoded,
    ///  so `new` refreshes this after priming.
    /// Why:
    ///       `spec()` returns it without recomputing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec: AudioSpec;
    /// ```
    spec: AudioSpec,
    /// What:
    ///      `pending: Option<Vec<f32>>`.
    ///  The first decoded chunk,
    ///  buffered by `new` while priming.
    ///  `Some(chunk)` until the first `next_chunk` consumes it,
    ///  then `None`.
    /// Why:
    ///       Priming decodes one packet early (to learn the real spec) and must not lose
    ///           that first audio block.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pending: number[] | null;
    /// ```
    pending: Option<Vec<f32>>,
    /// What:
    ///      `n_frames: Option<u64>`.
    ///  Total decoded frames the container reported,
    ///  if known (`u64` because frame counts of long tracks exceed `u32`;
    ///  sibling `usize` would vary by platform width).
    /// Why:
    ///       Duration is recomputed (`n_frames / rate`) after priming reveals the true rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nFrames: number | null;
    /// ```
    n_frames: Option<u64>,
    /// What:
    ///     `origin: Option<i64>` is the frame number the reader gives the first sound of the track.
    ///     `i64` (not `u64`) because encoder delay is counted below zero.
    /// Why:
    ///     Second 0 is there,
    ///     and it is learned from the first packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// origin?: number;
    /// ```
    origin: Option<i64>,
    /// What:
    ///     `place: Option<i64>` is the frame still to be reached after a seek.
    /// Why:
    ///     Sound before it is dropped;
    ///     nothing means sound has started.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// place?: number;
    /// ```
    place: Option<i64>,
    /// What:
    ///     `ended: bool` says that the reader has answered that there are no more packets.
    /// Why:
    ///     An MP4 reader in that state cannot read again after a seek.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ended: boolean;
    /// ```
    ended: bool,
    /// What:
    ///     `last: LastSound` is the sound handed out last.
    /// Why:
    ///     A seek into it or just past it needs no move of the reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// last: LastSound;
    /// ```
    last: LastSound,
}

/// What:
///      `impl SymphoniaSource { ... }`.
///  An inherent-method block (methods tied to the type itself,
///  not to a trait).
/// Why:
///       Holds the `new` constructor and the `decode_next_raw` helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SymphoniaSource { static create(...) {} private decodeNextRaw() {} }
/// ```
impl SymphoniaSource {
    /// What:
    ///      `fn new(format: Box<dyn FormatReader>, track: Track, track_id: u32) -> Result<Self, PlayerError>`.
    ///           `Self` is the type being impl'd (`SymphoniaSource`).
    ///  Takes ownership of `format` and the owned `track` (0.6 moved timing onto `Track`,
    ///  so we keep the whole track instead of just the codec params).
    /// Why:
    ///       Build a decoder from the track's audio params and cache the spec.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(format, track, trackId): SymphoniaSource { ... }
    /// ```
    fn new(
        format: Box<dyn FormatReader>,
        track: Track,
        track_id: u32,
    ) -> Result<Self, PlayerError> {
        // What:     `let audio_params = track.codec_params.as_ref().and_then(CodecParameters::audio).ok_or_else(...)?;`.
        //           Dig the audio codec params out of the optional `CodecParameters` enum:
        //           `.as_ref()` borrows the `Option`, `.and_then(CodecParameters::audio)` selects the
        //           audio variant. `.ok_or_else(PlayerError::no_audio_codec_parameters)` turns `None` into our error; `?` unwraps
        //           to a `&AudioCodecParameters`.
        // Why:      `make_audio_decoder` and the initial spec both read from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const audio = track.codecParams?.audio();
        // if (!audio) throw new PlayerError.Unsupported("track has no audio codec parameters");
        // ```
        let audio_params = track
            .codec_params
            .as_ref()
            .and_then(CodecParameters::audio)
            .ok_or_else(PlayerError::no_audio_codec_parameters)?;

        // What:     `symphonia::default::get_codecs().make_audio_decoder(audio_params, &AudioDecoderOptions::default())?`.
        //           `get_codecs()` returns the global codec registry; `.make_audio_decoder`
        //           builds a `Box<dyn AudioDecoder>` for these audio params (0.5 had a single
        //           `.make(...)`; 0.6 split it per codec family). `audio_params` is already a
        //           borrow; `&AudioDecoderOptions::default()` lends default options. `?`
        //           unwraps.
        // Why:      Obtain a concrete decoder for this codec.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decoder = getCodecs().makeAudioDecoder(audio, {});
        // ```
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(audio_params, &AudioDecoderOptions::default())?;

        // What:     `let rate = audio_params.sample_rate.unwrap_or(0);`. `sample_rate` is
        //           `Option<u32>`; `.unwrap_or(0)` yields the inner value or `0` if absent.
        //           (Sibling `.unwrap_or_else(|| ...)` defers the default; ours is a constant
        //           so `unwrap_or` is enough.)
        // Why:      An initial rate; priming below refreshes it from the decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = audio.sampleRate ?? 0;
        // ```
        let rate = audio_params.sample_rate.unwrap_or(0);

        // What:     `let channels = match &audio_params.channels { Some(c) => c.count(), None => 0 };`.
        //           Pattern-match the borrowed `&Option<Channels>` (we match on `&...` so `c`
        //           is a `&Channels`, leaving `audio_params` intact): if present, `c.count()`
        //           returns the channel count as `usize`; else `0`.
        // Why:      An initial count; for AAC/ALAC it is `None` here and priming below fills
        //           it from the first decoded frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channels = audio.channels ? audio.channels.count() : 0;
        // ```
        let channels = match &audio_params.channels {
            // What:     `Some(c) => c.count()`. Binds the inner `Channels` by reference to `c`
            //           and calls `.count()` (returns `usize`).
            // Why:      Real channel count when known.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // channels = c.count();
            // ```
            Some(c) => c.count(),
            // What:     `None => 0`. The absent case yields zero.
            // Why:      Unknown layout -> 0 (refreshed after priming).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // channels = 0;
            // ```
            None => 0,
        };

        // What:     `let n_frames = track.num_frames;`. Copy the optional total frame count
        //           off the track (Copy `Option<u64>`). Done before the struct literal so the
        //           `audio_params` borrow of `track` is free to end.
        // Why:      Duration is computed from it after priming reveals the true rate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nFrames = track.numFrames;
        // ```
        let n_frames = track.num_frames;
        let time_base = track.time_base;

        // What:     `let spec = AudioSpec { rate, channels: channels as u16, duration_secs: 0.0 };`.
        //           Struct literal; `channels as u16` narrows the `usize` count to our `u16`
        //           field. `duration_secs` starts `0.0` and is set after priming reveals the
        //           true rate.
        // Why:      An initial spec; the priming step finalises rate/channels/duration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spec = { rate, channels, durationSecs: 0 };
        // ```
        let spec = AudioSpec {
            rate,
            channels: channels as u16,
            duration_secs: 0.0,
        };

        // What:     `let mut source = SymphoniaSource { ... };`. Build the struct (moving
        //           fields in), `pending` starts empty, `n_frames` from the container. `mut`
        //           because priming below mutates it. NOT wrapped in `Ok` yet: we prime first.
        // Why:      We need a live `source` to call `decode_next_raw` on for priming.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = new SymphoniaSource(format, decoder, trackId, spec, null, nFrames);
        // ```
        let container_duration = container_duration_secs(format.as_ref());
        let mut source = SymphoniaSource {
            format: Some(format),
            decoder,
            track_id,
            spec,
            pending: None,
            n_frames,
            time_base,
            origin: None,
            place: None,
            ended: false,
            last: LastSound::default(),
        };

        // What:     `let first = source.decode_next_raw()?;`. Decode the first audible chunk
        //           now. This advances the demuxer/decoder and, as a side effect, refreshes
        //           `source.spec.rate`/`channels` from the decoded frame's true signal spec.
        //           `?` propagates errors.
        // Why:      Learn the real channel count (AAC/ALAC report it only after the first
        //           decode) and capture the first audio block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = source.decodeNextRaw();
        // ```
        let first = source.decode_next_raw()?;

        // What:     `first.is_empty()` is true when the track ended before one packet gave sound.
        //           `Err(...)` is the failure answer.
        // Why:      Such a file cannot be played: it must be told as one that cannot be opened, not end as if it had played.
        //           A track of silence has frames, and a few damaged packets are skipped, so neither comes here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (first.length === 0) throw new PlayerError("no sound");
        // ```
        if first.is_empty() {
            return Err(PlayerError::no_sound());
        }

        // What:     `let duration_secs = match (source.n_frames, source.spec.rate) { ... };`.
        //           Now that priming set the true rate, compute seconds (a `match` over the
        //           pair).
        // Why:      Duration needs the accurate rate, available only post-priming.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const durationSecs = source.nFrames != null && source.spec.rate ? source.nFrames / source.spec.rate : 0;
        // ```
        let duration_secs = match (source.n_frames, source.spec.rate) {
            // What:     `(Some(n), r) if r > 0 => n as f64 / r as f64`. A GUARDED arm: frame
            //           count present AND rate positive; cast both to f64 before dividing.
            // Why:      seconds = frames / frames-per-second.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return n / r;
            // ```
            (Some(n), r) if r > 0 => n as f64 / r as f64,
            // Matroska and WebM state their length in the container rather than a frame count.
            _ => container_duration.unwrap_or(0.0),
        };

        // What:     `source.spec.duration_secs = duration_secs;`. Store the computed length on
        //           the cached spec.
        // Why:      The seek bar's maximum comes from here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // source.spec.durationSecs = durationSecs;
        // ```
        source.spec.duration_secs = duration_secs;

        // What:     `source.pending = Some(first);`. Stash the primed first chunk so
        //           `next_chunk` hands it out before pulling new packets. `Some(...)` wraps
        //           the value into the `Option` field.
        // Why:      Do not lose the first audio block we decoded during priming.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // source.pending = first;
        // ```
        source.pending = Some(first);

        // What:     `Ok(source)`. Wrap the primed source as success. Tail -> return.
        // Why:      Hand back the ready source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return source;
        // ```
        return Ok(source);
    }

    /// What:
    ///      `fn decode_next_raw(&mut self) -> Result<Vec<f32>, PlayerError>`.
    ///  A PRIVATE helper (no `pub`):
    ///  pull packets until one decodes to a non-empty interleaved block,
    ///  returning it;
    ///  an empty `Vec` means true end-of-stream.
    ///  Also refreshes `self.spec.rate`/`channels` from each decoded frame's actual audio spec.
    /// Why:
    ///       Shared by `new` (priming) and `next_chunk` so the decode loop is written once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private decodeNextRaw(): number[] { ... } // [] means EOF
    /// ```
    fn decode_next_raw(&mut self) -> Result<Vec<f32>, PlayerError> {
        // What:     `loop { ... }`. Infinite loop; we `return` out. Needed because some
        //           packets are other tracks, fail to decode, or decode to zero frames
        //           (priming) and must be skipped.
        // Why:      Keep pulling until we get audible samples or hit EOF.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        loop {
            // What:     `let packet = match self.format.next_packet() { ... };`. In 0.6
            //           `next_packet` returns `Result<Option<Packet>>`: `Ok(Some(p))` is a
            //           packet, `Ok(None)` is clean end-of-stream (0.5 signalled EOF via an
            //           `UnexpectedEof` IoError, which is now always an error).
            // Why:      Get a packet, handling end-of-stream cleanly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const p = format.nextPacket(); // null at EOF
            // ```
            // What:     `let Some(format) = self.format.as_mut() else { ... }` borrows the reader when there is one,
            //           and otherwise runs the block.
            // Why:      There is none only after reopening failed, and then no sound can come.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!this.format) return [];
            // ```
            let Some(format) = self.format.as_mut() else {
                return Ok(Vec::new());
            };
            let packet = match format.next_packet() {
                // What:     `Ok(Some(p)) => p`. A packet was produced; unwrap it.
                // Why:      Something to consider.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // packet = p;
                // ```
                Ok(Some(p)) => p,
                // What:     `Ok(None) => return Ok(Vec::new())`. End of stream -> empty Vec
                //           (our EOF signal to callers).
                // Why:      Normal end of file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return [];
                // ```
                Ok(None) => {
                    // Remembered, because a seek from here may need the reader opened again.
                    self.ended = true;
                    return Ok(Vec::new());
                }
                // What:     `Err(Error::ResetRequired) => return Ok(Vec::new())`. Treat
                //           reset-required (e.g. chained Ogg) as end-of-track.
                // Why:      End cleanly instead of resetting.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (e.kind === "ResetRequired") return [];
                // ```
                Err(Error::ResetRequired) => return Ok(Vec::new()),
                // What:     `Err(e) => return Err(e.into())`. `.into()` converts and propagates.
                // Why:      Surface genuine demux failures.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw toPlayerError(e);
                // ```
                Err(e) => return Err(e.into()),
            };

            // What:     `if packet.track_id != self.track_id { continue; }`. Skip packets from
            //           other tracks. In 0.6 `track_id` is a public FIELD (0.5 had a
            //           `track_id()` getter, now removed).
            // Why:      Containers can interleave multiple tracks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (packet.trackId !== this.trackId) continue;
            // ```
            if packet.track_id != self.track_id {
                continue;
            }

            // What:     `packet.pts.get()` is the frame number of the packet, and `trim_start` how many frames the decoder cuts off its front.
            //           `i64::try_from(...).unwrap_or(0)` converts the unsigned count to the signed type.
            // Why:      This is the frame number of the first sample the decoder hands back for this packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const startsAt = packet.pts + packet.trimStart;
            // ```
            let ticks = packet
                .pts
                .get()
                .saturating_add(i64::try_from(packet.trim_start.get()).unwrap_or(0));
            let starts_at = frames_from_ticks(self.time_base, self.spec.rate, ticks);
            // What:     `get_or_insert` stores the value only when there is none yet.
            // Why:      The first packet of the track marks second 0, also when it cannot be decoded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.origin ??= startsAt;
            // ```
            self.origin.get_or_insert(starts_at);

            // What:     `match self.decoder.decode(&packet) { ... }`. Decode the packet;
            //           `&packet` lends it read-only. Returns a `GenericAudioBufferRef` (an
            //           enum over sample formats) borrowing the decoder.
            // Why:      Turn the packet into PCM, handling skippable errors.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let audio; try { audio = decoder.decode(packet); } catch (e) { ... }
            // ```
            match self.decoder.decode(&packet) {
                // What:     `Ok(decoded) => { ... }`. `decoded` is the decoded buffer reference
                //           (borrows the decoder).
                // Why:      Refresh the spec and copy out interleaved f32.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // decoded is the decoded audio buffer
                // ```
                Ok(decoded) => {
                    // What:     `let spec = decoded.spec();`. `.spec()` returns `&AudioSpec`
                    //           (0.5's `SignalSpec` was replaced by `AudioSpec`). Borrows
                    //           `decoded` read-only.
                    // Why:      The decoder's true rate/channels live here.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const spec = decoded.spec();
                    // ```
                    let spec = decoded.spec();

                    // What:     `self.spec.rate = spec.rate();`. `.rate()` reads the sample
                    //           rate (0.5 exposed a `rate` field; 0.6 uses a getter). Assigns
                    //           into `self.spec` (disjoint from `self.decoder`, which `decoded`
                    //           borrows).
                    // Why:      codec-header rate may be missing/wrong; trust the decode.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // this.spec.rate = spec.rate();
                    // ```
                    self.spec.rate = spec.rate();

                    // What:     `self.spec.channels = spec.channels().count() as u16;`.
                    //           `.channels()` returns `&Channels`; `.count()` -> `usize`; `as
                    //           u16` narrows to our field.
                    // Why:      Fills the channel count AAC/ALAC omit at probe time.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // this.spec.channels = spec.channels().count();
                    // ```
                    self.spec.channels = spec.channels().count() as u16;

                    // What:     `let mut out: Vec<f32> = Vec::new();`. A fresh growable f32
                    //           buffer. Explicit type annotation so the copy below infers the
                    //           sample type `f32`.
                    // Why:      The owned interleaved block we will return; replacing 0.5's
                    //           reused `SampleBuffer` (0.6 has no `SampleBuffer`).
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const out: number[] = [];
                    // ```
                    let mut out: Vec<f32> = Vec::new();

                    // What:     `decoded.copy_to_vec_interleaved(&mut out);`. Copies the planar
                    //           samples into `out` as interleaved f32, RESIZING `out` to the
                    //           exact interleaved length first (so a stale length cannot leak
                    //           through). `&mut out` lends it mutably.
                    // Why:      Produce `[L,R,L,R,...]` in one call (0.5 needed a `SampleBuffer`
                    //           + `copy_interleaved_ref` + `samples()`).
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // decoded.copyToVecInterleaved(out);
                    // ```
                    decoded.copy_to_vec_interleaved(&mut out);

                    // What:     `if out.is_empty() { continue; }`. A 0-frame packet (e.g.
                    //           Vorbis priming) yields nothing; fetch the next packet instead
                    //           of signalling EOF.
                    // Why:      An empty return means EOF to callers; do not confuse a priming
                    //           packet with end-of-stream.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (out.length === 0) continue;
                    // ```
                    // What:     `drop_before_the_place` cuts off the frames before the place a seek asked for.
                    //           `&mut self.place` lends the place so that it can be cleared once reached.
                    // Why:      The first sound after a seek is then the sound at the place.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // out = dropBeforeThePlace(this, startsAt, out, this.spec.channels);
                    // ```
                    // What:     `self.place.unwrap_or(starts_at)` reads the place still to be reached, before the next call clears it.
                    // Why:      It is where the kept samples begin.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const asked = this.place ?? startsAt;
                    // ```
                    let asked = self.place.unwrap_or(starts_at);
                    let kept = drop_before_the_place(
                        &mut self.place,
                        starts_at,
                        out,
                        usize::from(self.spec.channels),
                    );

                    if kept.is_empty() {
                        continue;
                    }

                    // What:     `remember` copies the samples with the frame of their first one, which is the place when some were dropped.
                    //           `.max(...)` picks the later of the two numbers.
                    // Why:      The next seek may land in this sound.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // this.last.remember(Math.max(startsAt, asked), out, channels);
                    // ```
                    self.last.remember(
                        starts_at.max(asked),
                        &kept,
                        usize::from(self.spec.channels),
                    );

                    // What:     `return Ok(kept);`. Wrap the owned interleaved samples as
                    //           success and return (moves `out`, no extra copy).
                    // Why:      Hand back owned interleaved samples.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return kept;
                    // ```
                    return Ok(kept);
                }
                // What:     `Err(Error::DecodeError(_)) => continue`. Skip one malformed
                //           packet (the `_` ignores the message).
                // Why:      One corrupt packet should not kill playback.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (e.kind === "DecodeError") continue;
                // ```
                Err(Error::DecodeError(_)) => continue,
                // What:     `Err(Error::IoError(_)) => continue`. Skip a packet whose bytes end too early.
                // Why:      The packet is already in memory, so this says nothing about the card or the grant:
                //           symphonia's `AudioDecoder::decode` asks for both errors to be skipped.
                //           A card that is gone or a grant that was taken away answers through `next_packet`,
                //           which ends the track with its error.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (e.kind === "IoError") continue;
                // ```
                Err(Error::IoError(_)) => continue,
                // What:     `Err(e) => return Err(e.into())`. Every other decoder error
                //           propagates as a `PlayerError`.
                // Why:      Those are not about one packet; pump then marks
                //           the track done and the failure reaches the UI.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw toPlayerError(e);
                // ```
                Err(e) => return Err(e.into()),
            }
        }
    }
}

/// What:
///      `impl Source for SymphoniaSource { ... }`.
///  Implements our `Source` interface for this type.
/// Why:
///       So `open_media_source()` can return it as `Box<dyn Source>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SymphoniaSource implements Source: spec(), next_chunk(), seek()
/// ```
impl Source for SymphoniaSource {
    /// What:
    ///      `fn spec(&self) -> AudioSpec { self.spec }`.
    ///  Read-only borrow;
    ///  returns a COPY of the cached spec (`AudioSpec` is `Copy`).
    /// Why:
    ///       Hand callers the stream shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec(): AudioSpec { return this.spec; }
    /// ```
    fn spec(&self) -> AudioSpec {
        // What:     `self.spec` as the tail expression -> returned by value (copy).
        // Why:      Return the cached spec.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.spec;
        // ```
        return self.spec;
    }

    /// What:
    ///      `fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError>`.
    ///  Exclusive borrow;
    ///           advances the demuxer/decoder by one packet.
    /// Why:
    ///       Produce the next block of interleaved samples (or EOF).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): number[] { ... }
    /// ```
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError> {
        // What:     `if let Some(chunk) = self.pending.take() { return Ok(chunk); }`. `.take()`
        //           REPLACES `self.pending` with `None` and returns its previous value as an
        //           `Option`. `if let Some(chunk) = ...` runs only when a buffered chunk
        //           exists, binding it to `chunk`.
        // Why:      The first call hands out the chunk decoded during priming (in `new`)
        //           before pulling any further packets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pending != null) { const c = this.pending; this.pending = null; return c; }
        // ```
        if let Some(chunk) = self.pending.take() {
            // What:     `return Ok(chunk);`. Wrap the buffered chunk as success.
            // Why:      Deliver the primed first block.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return chunk;
            // ```
            return Ok(chunk);
        }

        // What:     `self.decode_next_raw()`. Tail expression: delegate to the shared decode
        //           loop (defined in the inherent impl above), which pulls/decodes the next
        //           audible block or signals EOF.
        // Why:      All steady-state decoding goes through one place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.decodeNextRaw();
        // ```
        return self.decode_next_raw();
    }

    /// What:
    ///      `fn seek(&mut self, secs: f64) -> Result<(), PlayerError>`.
    ///  Jump the demuxer to a time,
    ///  then reset the decoder.
    /// Why:
    ///       Implement the seek control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seek(secs: number): void { ... }
    /// ```
    fn seek(
        &mut self,
        secs: f64,
    ) -> Result<(), PlayerError> {
        // What:     `self.wanted_place(secs)?` is the frame number of the place; `if let Some(tail) = ...` runs only when
        //           the last sound reaches it. `tail.is_empty().then_some(place)` is `Some(place)` for an empty tail and `None` otherwise,
        //           and `(!tail.is_empty()).then_some(tail)` stores a tail that has sound.
        // Why:      The reader and the decoder stay as they are: the sound goes on exactly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tail = this.last.from(place, rate);
        // if (tail) { this.place = tail.length ? undefined : place; this.pending = tail.length ? tail : undefined; return; }
        // ```
        let (place, rate) = place_of(format_of(&self.format)?, self.track_id, secs, self.origin)?;
        if let Some(tail) = self.last.from(place, rate) {
            self.place = tail.is_empty().then_some(place);
            self.pending = (!tail.is_empty()).then_some(tail);
            return Ok(());
        }
        self.last.forget();
        // What:     `if self.ended { self.reopen()?; }`: `?` hands an error on to our caller.
        // Why:      See `reopen`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.ended) this.reopen();
        // ```
        if self.ended {
            reopen_after_the_end(&mut self.format)?;
            self.ended = false;
        }
        // What:     `let Some(format) = ... else { ... }` as in the decode loop; `Err` is the failure answer.
        // Why:      Without a reader there is nothing to seek in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.format) throw new PlayerError("no reader");
        // ```
        let Some(format) = self.format.as_mut() else {
            return Err(PlayerError::Unsupported(
                "seek: the file is not open".to_string(),
            ));
        };
        // What:     `seek_format(format.as_mut(), ...)` lends the demuxer to the shared helper,
        //           and `Some(...)` stores "a place to reach".
        // Why:      The frames between where the demuxer lands and the place are dropped while decoding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // seekFormat(this.format, this.trackId, place); this.place = place;
        // ```
        seek_format(format.as_mut(), self.track_id, place)?;
        self.place = Some(place);

        // What:     `self.decoder.reset();`. Clears the decoder's internal state so it does
        //           not emit stale samples from before the seek.
        // Why:      Required after a demuxer seek for correct output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.decoder.reset();
        // ```
        self.decoder.reset();

        // What:     `self.pending = None;`. Drop any buffered primed chunk; after a seek it
        //           belongs to the pre-seek position.
        // Why:      Avoid replaying the start of the track when seeking before the first
        //           `next_chunk` consumed the primed chunk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pending = null;
        // ```
        self.pending = None;

        // What:     `Ok(())`. Wrap the unit value `()` as success. Tail -> return.
        // Why:      Seek succeeded with no value to return.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}

/// What:
///      `#[cfg(test)] #[path = "decode_tests.rs"] mod tests;`.
///  Test-only submodule for the decode loop's failure handling.
/// Why:
///      Keeps decode production code free of test-only format and decoder stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // decode_tests.rs, run only by the test runner
/// ```
#[cfg(test)]
#[path = "decode_tests.rs"]
mod tests;

/// What:
///      `#[cfg(test)] #[path = "decode_seek_tests.rs"] mod seek_tests;`.
///  Test-only submodule with real files for seeks and for files that give no sound.
/// Why:
///      They need the public opening function and committed tracks,
///      not the stand-ins of `decode_tests.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // decode_seek_tests.ts, run only by the test runner
/// ```
#[cfg(test)]
#[path = "decode_seek_tests.rs"]
mod seek_tests;
