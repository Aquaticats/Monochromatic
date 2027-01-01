//! What:
//!     File details for the first logical stream in an Ogg file.
//!     Ogg is a container of pages,
//!     and each page carries a slice of one codec's packet stream.
//!     This file accepts Opus,
//!     Vorbis and FLAC in Ogg,
//!     and fills the shared facts from the codec's identification header,
//!     its Vorbis comment block and the final granule position.
//! Why:
//!     The shared page reader checks the stream's own identification,
//!     comments and final granule,
//!     so File details needs no audio decoder.
//!     It keeps the original container clock even for an Opus track whose pre-skip leaves no audible sample,
//!     because both music players can supply their own measured playback duration later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function read(input: ReadSeek): AudioFileFacts {
//!   const stream = Description.read(input);
//!   const facts = new AudioFileFacts({
//!     formatName: formatDisplayName('ogg', stream.codec),
//!     sampleRate: stream.rate,
//!     channels: stream.channels,
//!     bitsPerSample: stream.bitsPerSample,
//!     durationSecs: stream.frames === undefined ? undefined : stream.frames / stream.rate,
//!   });
//!   vorbisComments.read(stream.comments(), facts);
//!   return facts;
//! }
//! ```

/// What:
///     `crate` names this package's own library modules.
///     From it this file imports the shared `AudioFileFacts` record,
///     the sibling `vorbis_comments` parser,
///     and `format_display_name`,
///     which turns a container and codec into the display label.
/// Why:
///     The facts record is the one value both music players read,
///     the comment parser is shared by FLAC and Ogg,
///     and the label must stay identical to the other containers'.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioFileFacts } from './public_types.ts';
/// import * as vorbisComments from './vorbis_comments.ts';
/// import { formatDisplayName } from './words.ts';
/// ```
use crate::{
    public_types::AudioFileFacts,
    vorbis_comments,
    words::format_display_name,
};
/// What:
///     `monochromatic_audio_decode::ogg::Description` is the result of reading one Ogg stream's headers.
///     It carries the codec name,
///     sample rate,
///     channel count,
///     optional lossless bit depth,
///     original granule frame count,
///     and the stored comment packet.
/// Why:
///     This crate must not decode sound while showing File details,
///     so it reuses the header reader and page bounds that playback already uses,
///     instead of parsing Ogg pages a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Description } from '../../../audio-decode/core-rust/src/ogg.ts';
/// ```
use monochromatic_audio_decode::ogg::Description;
/// What:
///     `std::io` is Rust's standard input and output module,
///     providing `io::Result` and `io::Error`.
///     `Read` is the trait for a source that yields bytes,
///     and `Seek` is the trait for a source whose cursor can move.
/// Why:
///     The caller passes any readable seekable handle,
///     a file or a held download alike,
///     and a malformed header must reach the caller as an `io::Error` rather than a panic.
///     In TypeScript the same job uses a thrown `Error` and a runtime file handle or `Uint8Array` cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: throw an Error; read from a Uint8Array or node:fs handle.
/// ```
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
///     `read` reads the first stream's Ogg headers and returns the facts File details shows.
///     `input` is a mutable borrow of the byte source:
///     the borrow lets the header reader move the source's cursor while the caller keeps ownership.
///     `R` is the concrete source type,
///     constrained to `Read + Seek` so it works for any file or memory cursor.
///     `io::Result<AudioFileFacts>` is Rust's `Result` with `io::Error` as the failure type:
///     `Ok(facts)` is success and `Err(error)` is a read or validation failure.
///     The question mark on the first call returns early on `Err`,
///     otherwise unwraps `Ok`'s value.
/// Why:
///     Both music players call this after the shared signature dispatcher recognises `OggS`,
///     and get one complete facts record with format,
///     sound layout,
///     duration,
///     tags and pictures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(input: { read(bytes: Uint8Array): number; seek(to: number): number }): AudioFileFacts
/// ```
pub(crate) fn read<R: Read + Seek>(input: &mut R) -> io::Result<AudioFileFacts> {
    // What:
    //     `Description::read(input)?` hands the borrowed source to the shared Ogg header reader.
    //     The `?` returns an `Err` immediately if the stream is malformed or unsupported,
    //     and otherwise yields the `Description` value.
    // Why:
    //     The shared reader has already checked page bounds, codec identification and the optional tail granule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = Description.read(input);
    // ```
    let stream = Description::read(input)?;
    // What:
    //     `let duration_secs` computes the original duration in seconds when the final granule is known.
    //     `if let Some(frames) = stream.frames` enters the branch only for the present `Option` variant;
    //     `None` would skip it.
    //     `as f64` converts the unsigned frame count to a floating-point number,
    //     and `f64::from(stream.rate)` widens the 32-bit sample rate the same way so the division is floating point.
    // Why:
    //     The original granule is the container's duration even when Opus pre-skip makes the first frames silent,
    //     and an unfinished file has no final granule,
    //     so the duration must be absent rather than guessed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const duration = stream.frames === undefined ? undefined : stream.frames / stream.rate;
    // ```
    let duration_secs = if let Some(frames) = stream.frames {
        // `Some(...)` wraps the computed seconds in the present `Option` variant.
        Some(frames as f64 / f64::from(stream.rate))
    } else {
        // `None` is the absent `Option` variant for a file without a final granule.
        None
    };
    // What:
    //     `AudioFileFacts { ... }` builds the shared facts record for the row builder.
    //     `format_display_name("ogg", Some(stream.codec))` turns the codec and container into a label such as `Opus` or `FLAC in Ogg`.
    //     `sample_rate: Some(stream.rate)` stores the codec's rate.
    //     `channels: Some(usize::from(stream.channels))` widens the one-byte channel count to the machine-sized count used by the row builder.
    //     `bits_per_sample: stream.bits_per_sample.map(u32::from)` widens an optional lossless depth to `u32`.
    //     `..AudioFileFacts::default()` fills every remaining field with its empty default.
    // Why:
    //     The players read these fields directly,
    //     and the default fills the fields this header does not describe,
    //     such as tags, pictures and chapters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts: AudioFileFacts = {
    //   formatName: formatDisplayName('ogg', stream.codec),
    //   sampleRate: stream.rate,
    //   channels: stream.channels,
    //   bitsPerSample: stream.bitsPerSample,
    //   durationSecs: duration,
    //   ...emptyAudioFileFacts(),
    // };
    // ```
    let mut facts = AudioFileFacts {
        format_name: format_display_name("ogg", Some(stream.codec)),
        sample_rate: Some(stream.rate),
        channels: Some(usize::from(stream.channels)),
        bits_per_sample: stream.bits_per_sample.map(u32::from),
        duration_secs,
        ..AudioFileFacts::default()
    };
    // What:
    //     `vorbis_comments::read(stream.comments(), &mut facts)` parses the comment block after the codec signature.
    //     `stream.comments()` lends the stored bytes read-only,
    //     and `&mut facts` lends the facts record so the parser can append tags,
    //     chapters and pictures.
    // Why:
    //     Ogg Opus, Vorbis and FLAC all share the Xiph Vorbis comment layout,
    //     so one parser adds their text fields to the same facts record.
    //     The call returns nothing because every accepted field is written into `facts`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // vorbisComments.read(stream.comments(), facts);
    // ```
    vorbis_comments::read(stream.comments(), &mut facts);
    // `Ok(facts)` wraps the finished record in the success variant of `io::Result`.
    return Ok(facts);
}

/// What:
///     The `tests` module loads the Ogg reader's unit tests from a sidecar file.
/// Why:
///     Tests stay beside the reader without counting toward the shipped file's size,
///     as the package's test rule requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './ogg_tests.ts';
/// ```
#[cfg(test)]
#[path = "ogg_tests.rs"]
mod tests;
