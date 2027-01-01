//! What:
//!     Read the metadata,
//!     sound layout,
//!     labels and chapters of an MP4 file for File details.
//!     An MP4 file is a tree of ISO boxes:
//!     a movie box holds the movie clock and one track box per sound,
//!     video or text track,
//!     while metadata lists and chapter lists hang from the movie or a sound track.
//!     This file follows the first sound track and every movie metadata list,
//!     and returns the facts a listener sees in the File details window.
//! Why:
//!     File details must describe a song without decoding sound or retaining picture bytes after reading dimensions.
//!     The playback library already defines the ISO/IEC 14496-12 section 4.2 box bounds
//!     and the audio description parser,
//!     so this reader reuses them instead of keeping a second parser that could disagree with playback.
//!     A malformed movie returns an `io::Error` rather than partial facts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function read(input: ReadSeek, extension?: string): AudioFileFacts {
//!   // walk ftyp, moov, mdat and meta, then read the first sound track and chapters
//! }
//! ```

/// What:
///     `body` is the sibling module that represents an MP4 box payload either as a borrowed slice
///     or as a byte range in the file.
/// Why:
///     A small movie is read once into memory,
///     while a large movie keeps its boxes as file ranges so sample tables and cover art are skipped cheaply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as body from './mp4_body.ts';
/// ```
#[path = "mp4_body.rs"]
mod body;
/// What:
///     `chapters` is the sibling module that reads Nero `chpl` chapter lists and QuickTime chapter text tracks.
/// Why:
///     MP4 files can carry chapters in two encodings,
///     and both produce the same chapter rows for File details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as chapters from './mp4_chapters.ts';
/// ```
#[path = "mp4_chapters.rs"]
mod chapters;
/// What:
///     `mpeg` is the sibling module that reads the first MPEG audio frame header to tell MP1,
///     MP2 and MP3 apart inside a shared ISO audio object type.
/// Why:
///     The `mp4a` sample entry names MPEG-1 or MPEG-2 audio without naming its layer,
///     so File details needs the frame header for the Format row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mpeg from './mp4_mpeg.ts';
/// ```
#[path = "mp4_mpeg.rs"]
mod mpeg;
/// What:
///     `other` is the sibling module that reads sound descriptions for codecs playback does not decode.
/// Why:
///     File details should still label AC-3,
///     E-AC-3,
///     IMA ADPCM,
///     A-law,
///     mu-law,
///     PCM and Vorbis tracks even when playback has no decoder for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as other from './mp4_other_descriptions.ts';
/// ```
#[path = "mp4_other_descriptions.rs"]
mod other;
/// What:
///     `tags` is the sibling module that reads QuickTime metadata item lists and iTunes freeform values.
/// Why:
///     Music tags and cover pictures live in an `ilst` box under a `meta` box at the movie,
///     track or file level,
///     and one parser keeps those rows consistent across all three places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tags from './mp4_tags.ts';
/// ```
#[path = "mp4_tags.rs"]
mod tags;
/// What:
///     `tests` is the sidecar module that holds this reader's unit tests in `mp4_tests.rs`.
/// Why:
///     Tests stay beside the reader without counting toward the shipped file's size,
///     as the package's test rule requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './mp4_tests.ts';
/// ```
#[cfg(test)]
#[path = "mp4_tests.rs"]
mod tests;

/// What:
///     `crate` names this package's own library modules.
///     From it this file imports `AudioFileFacts` for the result,
///     the shared tag limits `MAX_TAG_RECORDS` and `MAX_TAG_TEXT_BYTES`,
///     and `format_name_for` to build the Format row's display name.
/// Why:
///     Every container reader fills the same facts record and obeys the same tag record cap and text byte limit,
///     and the Format name shares one spelling rule across containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioFileFacts } from './public_types.ts';
/// import { MAX_TAG_RECORDS, MAX_TAG_TEXT_BYTES } from './tags.ts';
/// import { format_name_for } from './words.ts';
/// ```
use crate::{
    AudioFileFacts,
    tags::{
        MAX_TAG_RECORDS,
        MAX_TAG_TEXT_BYTES,
    },
    words::format_name_for,
};
/// What:
///     `body::Body` is this crate's MP4 box payload type.
///     It is either a borrowed byte slice of an in-memory movie or a half-open byte range in a file.
///     Its siblings are an owned `Vec<u8>` and a `Cow<[u8]>`;
///     `Body` is used here because its methods keep child box walking and reading in one type.
/// Why:
///     The movie reader hands the same `Body` to tags,
///     chapters and track lookups whether the movie is small enough to sit in memory or stays on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Body } from './mp4_body.ts';
/// ```
use body::Body;
/// What:
///     `monochromatic_audio_decode::mp4` is the playback library's MP4 module.
///     `Codec` is the tagged union of audio codecs it recognizes,
///     `Description` is one parsed audio sample description with rate,
///     channels and configuration bytes,
///     and `boxes::field` and `boxes::word` read fixed-width big-endian fields from bounded box bodies.
/// Why:
///     File details and playback must agree on the codec,
///     sample rate,
///     channel count and bit depth,
///     and the shared box helpers enforce the same ISO/IEC 14496-12 section 4.2 extents as the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Codec, Description, field, word } from '../../../audio-decode/core-rust/src/mp4.ts';
/// ```
use monochromatic_audio_decode::mp4::{
    Codec,
    Description,
    boxes::{
        field,
        word,
    },
};
/// What:
///     `std::io` is Rust's standard input/output module.
///     `io` gives `io::Result` and `io::Error`,
///     `Read` yields bytes from the caller's handle,
///     `Seek` moves its cursor with a `SeekFrom` request,
///     and `Range<u64>` is a half-open `{ start, end }` byte range with 64-bit file offsets.
///     The siblings of `Range<u64>` include `Range<usize>`,
///     which varies with the platform width and cannot hold offsets past 4 GiB on a 32-bit machine.
/// Why:
///     The reader accepts any readable and seekable handle,
///     follows MP4 boxes at absolute 64-bit offsets,
///     and reports malformed or unreadable files through `io::Error`.
///     In TypeScript,
///     a Node `FileHandle` plus a thrown `Error` and `{ start: bigint; end: bigint }` play those roles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open, read, seek } from 'node:fs/promises';
/// type ByteRange = { start: bigint; end: bigint };
/// ```
use std::{
    io::{
        self,
        Read,
        Seek,
        SeekFrom,
    },
    ops::Range,
};

/// What:
///     `invalid` builds an `io::Error` whose kind is `InvalidData` and whose text is one fixed message.
///     `message: &'static str` is a borrowed string literal baked into the program;
///     its sibling `String` owns a heap copy and is not needed because every message here is static.
///     The result is `io::Error`,
///     the error type every reader in this crate returns.
/// Why:
///     Every malformed MP4 field reports the same data-error category and a fixed reason,
///     so the container dispatcher can turn the error into "cannot read this file".
///     `io::ErrorKind` is the standard enum of broad error categories;
///     `InvalidData` tells callers the bytes were present but wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(message: string): Error {
///   return Object.assign(new Error(message), { kind: 'InvalidData' });
/// }
/// ```
fn invalid(message: &'static str) -> io::Error {
    // What:
    //     `io::Error::new(kind, message)` allocates one standard I/O error with `InvalidData` as its
    //     category and the fixed message as its text.
    //     The leading `return` hands that error to the caller instead of relying on a trailing expression.
    // Why:
    //     One constructor keeps the error kind and message shape identical for every malformed field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.assign(new Error(message), { kind: 'InvalidData' });
    // ```
    return io::Error::new(io::ErrorKind::InvalidData, message);
}

/// What:
///     `position` returns the byte offset of the shared clock field in a movie header,
///     track header or media header body.
///     `header: &[u8]` borrows the bounded full-box body,
///     and the result is `io::Result<usize>`:
///     `Ok(offset)` is the byte index and `Err(io::Error)` means the version byte is neither zero nor one.
///     `usize` is the memory-sized unsigned integer used for slice indexes;
///     its siblings `u32` and `u64` are fixed-width and would need casts at every index read.
///     In all three boxes the field after the creation and modification timestamps is
///     the timescale in `mvhd` and `mdhd`,
///     or the track ID in `tkhd`.
///     Version zero uses two 32-bit timestamps and version one uses two 64-bit timestamps,
///     as ISO/IEC 14496-12 sections 8.2.2,
///     8.3.2 and 8.4.2 define,
///     and as `package/audio-decode/core-rust/src/mp4_track.rs` reads for playback.
/// Why:
///     One version check finds the movie clock,
///     the media clock and the chapter track ID without repeating three slightly different offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function position(header: Uint8Array): number {
///   if (header[0] === 0) return 12;
///   if (header[0] === 1) return 20;
///   throw Object.assign(new Error('unknown MP4 clock version'), { kind: 'InvalidData' });
/// }
/// ```
fn position(header: &[u8]) -> io::Result<usize> {
    // What:
    //     `return match header.first() { ... }` reads the first byte as an `Option`:
    //     `Some(0)` and `Some(1)` are the two known full-box versions,
    //     and `None` or any other byte falls to `_`.
    //     `size_of::<[u32; 3]>()` is 4 bytes of version/flags plus two 4-byte timestamps, or 12.
    //     `size_of::<u32>() + size_of::<[u64; 2]>()` is 4 bytes of version/flags plus two 8-byte timestamps,
    //     or 20.
    //     `Ok(offset)` wraps a fitting offset and `Err(invalid(...))` wraps the failure in `io::Result`.
    // Why:
    //     The version byte decides the width of the two timestamps before the field this function locates.
    // Gotcha:
    //     `header.first()` returns `Option<&u8>`, and the `Some(0)` pattern matches the borrowed byte by value;
    //     TS would compare a number directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = header[0];
    // if (version === 0) return 12;
    // if (version === 1) return 20;
    // throw invalid('unknown MP4 clock version');
    // ```
    return match header.first() {
        // Version zero: full-box word plus creation and modification times, four bytes each.
        Some(0) => Ok(size_of::<[u32; 3]>()),
        // Version one: full-box word plus creation and modification times, eight bytes each.
        Some(1) => Ok(size_of::<u32>() + size_of::<[u64; 2]>()),
        // Any missing or unknown version byte cannot locate the clock field.
        _ => Err(invalid("unknown MP4 clock version")),
    };
}

/// What:
///     `duration` reads the duration from a movie header body and converts ticks to seconds.
///     `header: &[u8]` borrows the bounded `mvhd` full-box body.
///     The result is `io::Result<Option<f64>>`:
///     `Ok(Some(seconds))` is a known length,
///     `Ok(None)` means the header says the duration is unknown,
///     and `Err(io::Error)` means a field was truncated or the version was unknown.
///     `Option<f64>` is Rust's `number | undefined`,
///     and `f64` is a 64-bit floating-point number because seconds can be fractional.
/// Why:
///     The File details Duration row reads this value.
///     ISO/IEC 14496-12 section 8.2.2 defines the timescale and duration words
///     and says an all-ones duration means unknown;
///     the `mvhd` timescale is ticks per second and the presentation lasts as long as its longest track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function duration(header: Uint8Array): number | undefined {
///   const at = position(header);
///   const rate = readU32(header, at);
///   if (rate === 0) return undefined;
///   const ticks = header[0] === 0 ? readU32(header, at + 4) : readU64(header, at + 4);
///   if (ticks === 0xffffffff || ticks === 0xffffffffffffffffn) return undefined;
///   return Number(ticks) / rate;
/// }
/// ```
fn duration(header: &[u8]) -> io::Result<Option<f64>> {
    // What:
    //     `position(header)?` calls the shared clock-field locator and applies the `?` operator.
    //     `?` returns early from this function with the wrapped error when the call returned `Err`,
    //     and otherwise extracts the `Ok` value into `at`.
    // Why:
    //     An unknown version aborts this header without panicking,
    //     and every later field read starts at the version-dependent offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = position(header); // an absent value already threw
    // ```
    let at = position(header)?;
    // `word(header, at)?` reads the big-endian 32-bit timescale with the same error propagation.
    let rate = word(header, at)?;
    // A zero timescale cannot turn ticks into seconds, so the duration is unknown rather than infinite.
    if rate == 0 {
        // `Ok(None)` wraps the absent `Option::None` in the success variant of `io::Result`.
        return Ok(None);
    }
    // The duration field follows the four-byte timescale word.
    let after = at + size_of::<u32>();
    // What:
    //     `if header[0] == 0 { ... } else { ... }` is an expression whose value becomes `ticks`.
    //     The version-zero branch reads a big-endian 32-bit word,
    //     turns the all-ones sentinel into `None`,
    //     and widens the short value to `u64` with `u64::from(short)`.
    //     The version-one branch reads eight bytes with `field` and `u64::from_be_bytes`.
    // Why:
    //     Both versions must produce one unsigned 64-bit tick count for the division below,
    //     and ISO/IEC 14496-12 reserves all ones in either width for an unknown duration.
    // Gotcha:
    //     The `else` branch assumes the version is one because `position` already rejected anything else;
    //     a TS reader should not expect this branch to test the version again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ticks: bigint;
    // if (header[0] === 0) {
    //   const short = readU32(header, after);
    //   if (short === 0xffffffff) return undefined;
    //   ticks = BigInt(short);
    // } else {
    //   ticks = readU64(header, after);
    // }
    // ```
    let ticks = if header[0] == 0 {
        // Read the 32-bit version-zero duration.
        let short = word(header, after)?;
        // All ones in a 32-bit duration means unknown, as in the 64-bit form.
        if short == u32::MAX {
            return Ok(None);
        }
        // `u64::from(short)` widens the unsigned 32-bit count without sign extension.
        u64::from(short)
    } else {
        // `field(header, after)?` borrows the eight-byte version-one duration array,
        // and `u64::from_be_bytes` reads those bytes as one big-endian unsigned 64-bit integer.
        u64::from_be_bytes(field(header, after)?)
    };
    // What:
    //     `(ticks != u64::MAX)` is false only for the all-ones unknown sentinel.
    //     `.then_some(value)` returns `Some(value)` when the condition is true and `None` otherwise,
    //     evaluating the value eagerly; the value divides `ticks as f64` by `f64::from(rate)`.
    //     `as f64` converts an integer to a float,
    //     while `f64::from(rate)` converts through the standard `From` trait without a lossy cast.
    //     `Ok(...)` wraps the resulting `Option<f64>` in the success variant of `io::Result`.
    // Why:
    //     A known tick count becomes a fractional duration in seconds;
    //     an all-ones 64-bit duration stays absent so File details does not show a huge invented length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ticks === 0xffffffffffffffffn ? undefined : Number(ticks) / rate;
    // ```
    return Ok((ticks != u64::MAX).then_some(ticks as f64 / f64::from(rate)));
}

/// What:
///     `sound` reads the first sound track's sample description into the facts record and returns its codec label.
///     `facts` is the mutable result record,
///     `description` borrows the `stsd` box body starting at its FullBox word,
///     `source` is the readable and seekable file handle,
///     `table` is the sound track's sample table for locating the first MPEG frame,
///     and `data` is the optional media data range that bounds that frame read.
///     The result is `io::Result<Option<&'static str>>`:
///     `Ok(Some(label))` is a Format name such as `"AAC"` or `"FLAC"`,
///     `Ok(None)` means playback did not recognize the codec and the fallback did not either,
///     and `Err(io::Error)` means the description is malformed.
///     `&'static str` borrows a fixed string from the binary;
///     its sibling `String` would allocate a copy for a name that already lives forever.
/// Why:
///     Playback's `Description::parse` in `package/audio-decode/core-rust/src/mp4_description.rs`
///     is the one parser that validates sample entries and yields the output rate,
///     channel count and configuration,
///     so File details shows the same layout the player plays.
///     Codecs outside that parser are handed to the sibling `other` reader so their labels still appear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sound(facts, description, source, table, data) {
///   try {
///     const info = Description.parse(description);
///     facts.sampleRate = info.rate; facts.channels = info.channels;
///     // switch on codec, fill bit depth or bit rate, and return its label
///   } catch (error) {
///     if (error.kind !== 'Unsupported') throw error;
///   }
///   return readOtherDescription(facts, description);
/// }
/// ```
fn sound<R: Read + Seek>(
    facts: &mut AudioFileFacts,
    description: &[u8],
    source: &mut R,
    table: &Body<'_>,
    data: Option<&Range<u64>>,
) -> io::Result<Option<&'static str>> {
    // What:
    //     `match Description::parse(description) { ... }` runs the shared parser and branches on its
    //     `Result`:
    //     `Ok(info)` is the success variant carrying the parsed description,
    //     and `Err(error)` is the failure variant carrying an `io::Error`.
    //     The guard on the second arm compares `error.kind()` with `io::ErrorKind::Unsupported`.
    //     The first arm returns early with a Format label,
    //     while an unsupported description falls through to the `other` reader below.
    // Why:
    //     A codec the playback parser knows gets its exact rate,
    //     channels and precision,
    //     while a valid codec playback merely declines still gets a label from the fallback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try {
    //   const info = Description.parse(description);
    //   // fill facts and return the label
    // } catch (error) {
    //   if (error.kind !== 'Unsupported') throw error;
    // }
    // return otherRead(facts, description);
    // ```
    match Description::parse(description) {
        // The shared parser recognized the audio sample description.
        Ok(info) => {
            // `Some(info.rate)` wraps the parsed sample rate in the present `Option` variant for the facts record.
            facts.sample_rate = Some(info.rate);
            // `usize::from(info.channels)` widens the 16-bit channel count to the memory-sized `usize` field.
            facts.channels = Some(usize::from(info.channels));
            // What:
            //     `return Ok(Some(match info.codec { ... }))` returns the Format label for the recognized codec.
            //     `info.codec` is a `Codec` enum, Rust's tagged union;
            //     each arm destructures one variant and produces its static label string.
            //     `Ok(Some(label))` wraps the label in both the present-option and success-result variants.
            // Why:
            //     The listener sees this label in the Format row,
            //     so each codec variant maps to its player-facing spelling.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return codecLabel(info.codec); // 'AAC', 'MP3', 'FLAC', 'PCM', 'ALAC' or 'Opus'
            // ```
            return Ok(Some(match info.codec {
                // What:
                //     The first `Codec::MpegAudio` arm has a guard:
                //     `description.get(12..16) == Some(b".mp3")` compares the sample entry type at bytes
                //     12 to 16 of the `stsd` body with the four-byte literal `.mp3`.
                //     Those bytes are the entry type after the eight-byte `stsd` FullBox prefix and the
                //     four-byte sample entry size.
                //     The second `Codec::MpegAudio` arm calls `mpeg::mpeg_name(source, table, data)?`
                //     to read the first frame header; the `?` propagates an I/O failure to this function.
                // Why:
                //     A `.mp3` entry is already known to hold Layer III without touching media bytes,
                //     while a shared `mp4a` entry needs the first frame's layer bits.
                //     The offset matches `Description::parse` in `mp4_description.rs`, which reads the entry
                //     type from `&bytes[8..]` just after the full-box word.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (readFourCC(description, 12) === '.mp3') return 'MP3';
                // return mpegName(source, table, data);
                // ```
                Codec::MpegAudio if description.get(12..16) == Some(b".mp3") => "MP3",
                // Another MPEG audio object type: identify Layer I, II or III from the first frame header.
                Codec::MpegAudio => mpeg::mpeg_name(source, table, data)?,
                // What:
                //     `Codec::Flac(stream)` destructures the FLAC variant and binds its parsed STREAMINFO as `stream`.
                //     `u32::from(stream.bits_per_sample)` widens the STREAMINFO bit depth to the `u32` facts field.
                // Why:
                //     FLAC stores its exact bit depth in STREAMINFO,
                //     which the shared parser validates before the label is shown as `FLAC` with that depth.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // facts.bitsPerSample = stream.bitsPerSample;
                // return 'FLAC';
                // ```
                Codec::Flac(stream) => {
                    // Store the FLAC STREAMINFO sample width in the facts record.
                    facts.bits_per_sample = Some(u32::from(stream.bits_per_sample));
                    // Return the Format codec label for FLAC.
                    "FLAC"
                }
                // What:
                //     `Codec::Pcm(layout)` destructures the QuickTime PCM variant and binds its byte-order layout.
                //     `layout.bits()` returns the encoded bits per sample,
                //     `layout.floating()` says whether those samples are floating point,
                //     and the bit-rate expression multiplies the rate,
                //     channel count and bit width after `u64::from` widens each factor to 64 bits.
                // Why:
                //     Uncompressed PCM has a known constant bit rate,
                //     and File details shows both its precision and whether it is float PCM.
                //     Widening with `u64::from` keeps the product from overflowing 32-bit arithmetic on long files.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const bits = layout.bits();
                // facts.bitsPerSample = bits;
                // facts.floatBits = layout.floating();
                // facts.soundBitRateBps = info.rate * info.channels * bits;
                // return 'PCM';
                // ```
                Codec::Pcm(layout) => {
                    // Read the layout's encoded bit width per sample.
                    let bits = layout.bits();
                    // `Some(bits)` stores the PCM width in the facts record.
                    facts.bits_per_sample = Some(bits);
                    // `layout.floating()` reports whether the samples are IEEE floats rather than signed integers.
                    facts.float_bits = layout.floating();
                    // Compute the constant PCM bit rate: rate × channels × bits per sample.
                    facts.sound_bit_rate_bps =
                        Some(u64::from(info.rate) * u64::from(info.channels) * u64::from(bits));
                    // Return the Format codec label for PCM.
                    "PCM"
                }
                // Opus has no bit depth field in the facts record, so only the label is needed.
                Codec::Opus => "Opus",
                // What:
                //     `Codec::Aac | Codec::HeAac` is an or-pattern:
                //     either AAC variant matches and produces the same label.
                // Why:
                //     A listener sees `AAC` for both plain AAC and HE-AAC while the shared parser already decided
                //     the output rate and channel count for HE-AAC.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (codec === 'Aac' || codec === 'HeAac') return 'AAC';
                // ```
                Codec::Aac | Codec::HeAac => "AAC",
                // What:
                //     `Codec::Alac` is Apple Lossless.
                //     `info.config[5]` reads the sixth byte of the validated ALAC magic cookie,
                //     which Apple's `ALACMagicCookieDescription.txt` defines as `bitDepth` after the
                //     four-byte `frameLength` and one-byte `compatibleVersion`;
                //     `package/audio-decode/core-rust/src/alac_cookie.rs` reads the same byte as the depth,
                //     and `Description::parse` has already validated the cookie length and allowed widths.
                //     `u32::from(...)` widens that byte to the facts bit-depth type.
                // Why:
                //     ALAC supports 16,
                //     20,
                //     24 and 32 bits and the cookie is the only place the exact depth is stored.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // facts.bitsPerSample = info.config[5];
                // return 'ALAC';
                // ```
                Codec::Alac => {
                    // Read the validated ALAC bit depth byte from the magic cookie and store it.
                    facts.bits_per_sample = Some(u32::from(info.config[5]));
                    // Return the Format codec label for Apple Lossless.
                    "ALAC"
                }
            }));
        }
        // What:
        //     An `Err` carrying an `Unsupported` kind means the sample entry is valid but outside the
        //     playback parser's codecs;
        //     the empty block falls through to `other::read` below.
        // Why:
        //     File details still describes codecs playback cannot decode,
        //     while any other parse failure is a real malformation and must be reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (error) { if (error.kind !== 'Unsupported') throw error; }
        // ```
        Err(error) if error.kind() == io::ErrorKind::Unsupported => {}
        // Any other parse error is malformed data and aborts the MP4 read.
        Err(error) => return Err(error),
    }
    // `other::read(facts, description)` tries the fallback codec labels and returns its `io::Result`.
    return other::read(facts, description);
}

/// What:
///     `user_data` walks one QuickTime user-data box and reads its metadata and chapter lists.
///     `source` is the file handle used to seek and read box bodies,
///     `fields` is the `udta` box body whose children are consumed,
///     and `facts` is the mutable result record.
///     The result is `io::Result<()>`:
///     success carries no value and failure carries an `io::Error`.
/// Why:
///     Nero chapter lists in `chpl` and iTunes metadata in `meta` both hang from `udta` at the movie
///     or sound-track level,
///     and reading them in one walk keeps metadata and chapter rows available in either place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function userData(source: ReadSeek, fields: Body, facts: AudioFileFacts): void {
///   for (const [name, body] of fields.children(source)) {
///     if (name === 'meta') readTags(source, body, facts);
///     else if (name === 'chpl') readChapters(body.data(source, MAX_TAG_TEXT_BYTES), facts.chapters);
///   }
/// }
/// ```
fn user_data<R: Read + Seek>(
    source: &mut R,
    mut fields: Body<'_>,
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    // What:
    //     `while let Some((name, body)) = fields.next(source)?` loops over child boxes.
    //     `fields.next(source)` returns `io::Result<Option<([u8; 4], Body)>>`,
    //     the `?` extracts the option or returns an I/O error,
    //     and `while let Some((name, body))` destructures the present tuple into the four-byte type
    //     and the child body.
    //     `mut fields` lets each call advance the parent body's cursor.
    // Why:
    //     A `udta` box has no declared child count,
    //     so the loop reads children until the body ends or a box fails validation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) {
    //   const next = fields.next(source);
    //   if (!next) break;
    //   const [name, body] = next;
    //   // match name
    // }
    // ```
    while let Some((name, body)) = fields.next(source)? {
        // What:
        //     `match &name` matches on a borrowed view of the four-byte box type without moving it.
        //     `b"meta"` and `b"chpl"` are byte-string patterns of those four bytes,
        //     and `_` discards every unrecognized child.
        // Why:
        //     Only the metadata list and the Nero chapter list belong to File details;
        //     all other user-data children are skipped by their validated extents.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (fourCC(name)) {
        //   case 'meta': tags.read(source, body, facts); break;
        //   case 'chpl': chapters.list(body.data(source, MAX_TAG_TEXT_BYTES), facts.chapters); break;
        // }
        // ```
        match &name {
            // A `meta` FullBox holds the iTunes metadata list; `tags::read` skips its FullBox word.
            b"meta" => tags::read(source, body, facts)?,
            // What:
            //     `b"chpl"` is Nero's chapter list box.
            //     `body.data(source, MAX_TAG_TEXT_BYTES)?` reads the bounded box bytes,
            //     `&...` borrows them as a slice for `chapters::list`,
            //     and `&mut facts.chapters` lends the chapter row list for appending.
            //     The trailing `?` propagates a truncated or oversized list as an error.
            // Why:
            //     The list can be read straight from this child body,
            //     and the shared text byte cap keeps a crafted size bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // chaptersList(body.data(source, MAX_TAG_TEXT_BYTES), facts.chapters);
            // ```
            b"chpl" => {
                chapters::list(&body.data(source, MAX_TAG_TEXT_BYTES)?, &mut facts.chapters)?
            }
            // Other user-data children hold no File details rows.
            _ => {}
        }
    }
    // `Ok(())` wraps the unit value in the success variant of `io::Result`.
    return Ok(());
}

/// What:
///     `movie` reads one `moov` box body and fills the facts record from its movie header,
///     metadata lists and track boxes.
///     `source` is the file handle,
///     `fields` is the `moov` box body whose children are consumed,
///     `data` is the optional `mdat` byte range kept for chapter and MPEG frame reads,
///     `facts` is the mutable result record,
///     and `extension` is the file ending passed through for the Format name.
/// Why:
///     File details needs the movie clock,
///     the first sound track's codec and layout,
///     movie and sound-track metadata,
///     and chapters from either a Nero list or a referenced text track.
///     ISO/IEC 14496-12 section 8.2.2 derives the movie duration from its longest track,
///     so the `mvhd` clock is the File details duration even when the first audio track is shorter.
///     The track selection mirrors `package/audio-decode/core-rust/src/mp4_track.rs`:
///     a `vide` handler marks a moving picture,
///     the first `soun` handler is the sound track,
///     and static cover art in metadata is not a video track.
///     A QuickTime chapter track is a `text` or `sbtl` handler referenced by a `chap` track reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function movie(source, fields, data, facts, extension) {
///   let codec: string | undefined;
///   let audio = false; let chapterId: number | undefined; const texts: TextTrack[] = [];
///   for (const [kind, track] of fields.children(source)) {
///     if (kind === 'mvhd') { facts.durationSecs = readDuration(track); }
///     else if (kind === 'udta') userData(source, track, facts);
///     else if (kind === 'meta') readTags(source, track, facts);
///     else if (kind === 'trak') { /* select first sound, video flag, chapter text track */ }
///   }
///   if (missing movie header) throw invalid('missing MP4 movie header');
///   // prefer chpl; otherwise read the referenced chapter text track
///   facts.formatName = formatNameFor('mp4', codec, extension);
/// }
/// ```
fn movie<R: Read + Seek>(
    source: &mut R,
    mut fields: Body<'_>,
    data: Option<Range<u64>>,
    facts: &mut AudioFileFacts,
    extension: Option<&str>,
) -> io::Result<()> {
    // `codec = None` starts without a Format codec label until a sound track is read.
    let mut codec = None;
    // `audio = false` records that no first sound track has been found yet.
    let mut audio = false;
    // `chapter_id = None` holds the chapter track ID a sound track's `chap` reference names.
    let mut chapter_id = None;
    // What:
    //     `Vec::new()` creates an empty growable list owned by this function.
    //     Its inferred element type is `(u32, u32, Body)`,
    //     pairing a text track's ID and media timescale with its `minf` body for later chapter reading.
    // Why:
    //     A chapter track can appear before the sound track that references it,
    //     so the reader remembers candidates and resolves the reference after the whole movie walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const texts: Array<[number, number, Body]> = [];
    // ```
    let mut texts = Vec::new();
    // `found_header = false` records whether an `mvhd` movie header was present.
    let mut found_header = false;
    // What:
    //     `while let Some((kind, track)) = fields.next(source)?` walks direct children of `moov`.
    //     Each child is a four-byte box type and its `Body`;
    //     the `?` propagates a malformed or unreadable child box header.
    // Why:
    //     The movie header,
    //     metadata lists and track boxes all sit as direct `moov` children.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { const next = fields.next(source); if (!next) break; const [kind, track] = next; }
    // ```
    while let Some((kind, track)) = fields.next(source)? {
        // `match &kind` borrows the child type so each arm can compare its four-byte literal.
        match &kind {
            // What:
            //     `b"mvhd"` is the MovieHeaderBox.
            //     `track.data(source, MAX_TAG_TEXT_BYTES)?` reads its bounded body,
            //     and `duration(&...)?` converts its timescale and duration to seconds;
            //     the result is one `Option<f64>` stored in `facts.duration_secs`.
            //     `found_header = true` marks that the required movie header exists.
            // Why:
            //     ISO/IEC 14496-12 section 8.2.2 makes `mvhd` mandatory and defines its clock as the
            //     presentation duration,
            //     which File details shows even for a film whose first audio track is shorter.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // foundHeader = true;
            // facts.durationSecs = duration(track.data(source, MAX_TAG_TEXT_BYTES));
            // ```
            b"mvhd" => {
                found_header = true;
                facts.duration_secs = duration(&track.data(source, MAX_TAG_TEXT_BYTES)?)?;
            }
            // A movie user-data box carries Nero chapters and metadata lists.
            b"udta" => user_data(source, track, facts)?,
            // A movie-level MetaBox carries an iTunes metadata list.
            b"meta" => tags::read(source, track, facts)?,
            // What:
            //     `b"trak"` is one TrackBox.
            //     `let Some(media) = track.child(source, b"mdia")? else { continue; };`
            //     asks for the track's mandatory MediaBox child:
            //     `child` returns `Option<Body>`,
            //     the `let ... else` continues to the next track when `mdia` is absent,
            //     and `?` propagates a malformed child header.
            // Why:
            //     Every meaningful track box holds its handler and media inside `mdia`,
            //     so a track without one cannot contribute sound,
            //     video or chapter facts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const media = track.child(source, 'mdia');
            // if (!media) continue;
            // ```
            b"trak" => {
                // Find the track's MediaBox, or skip a track that lacks one.
                let Some(media) = track.child(source, b"mdia")? else {
                    continue;
                };
                // Find the HandlerBox that says whether this track is sound, video or text.
                let Some(handler) = media.child(source, b"hdlr")? else {
                    continue;
                };
                // `handler.data(...)?` reads the bounded HandlerBox bytes into a borrowed or owned byte buffer.
                let bytes = handler.data(source, MAX_TAG_TEXT_BYTES)?;
                // What:
                //     `match bytes.get(8..12)` slices the four-byte handler type from the HandlerBox body.
                //     The FullBox word occupies bytes 0 to 4 and the four-byte `pre_defined` field bytes 4 to 8,
                //     so the type sits at bytes 8 to 12, as ISO/IEC 14496-12 defines and as
                //     `package/audio-decode/core-rust/src/mp4_track.rs` and `mp4_metadata.rs` read it.
                //     `Some(b"vide")` marks a moving picture,
                //     `Some(b"soun")` with `!audio` selects the first sound track,
                //     and `Some(b"text" | b"sbtl")` with `texts.len() < MAX_TAG_RECORDS`
                //     collects a possible QuickTime chapter text track.
                // Why:
                //     Track order decides which sound track wins and whether the file has moving video;
                //     a missing or short handler yields `None` and is ignored by the final `_` arm.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const handlerType = bytes.subarray(8, 12);
                // if (equal(handlerType, 'vide')) facts.hasMovingPicture = true;
                // else if (equal(handlerType, 'soun') && !audio) { audio = true; /* read sound */ }
                // else if ((equal(handlerType, 'text') || equal(handlerType, 'sbtl'))
                //   && texts.length < MAX_TAG_RECORDS) { /* remember */ }
                // ```
                match bytes.get(8..12) {
                    // A video track means the file has moving pictures, not just static cover art.
                    Some(b"vide") => facts.has_moving_picture = true,
                    // What:
                    //     `Some(b"soun") if !audio` enters only for the first sound track.
                    //     It marks `audio = true` and then reads the nested media information,
                    //     sample table and sample description boxes with an `if let` chain:
                    //     `minf` holds `stbl`,
                    //     `stbl` holds `stsd`,
                    //     and each `child` returns an `Option<Body>` whose `?` propagates an I/O error.
                    //     Missing children simply skip the description read.
                    //     `sound(facts, &stsd.data(...)?, source, &table, data.as_ref())?` then fills the
                    //     sound facts and stores the Format codec label in `codec`.
                    // Why:
                    //     The first sound track is what the player plays;
                    //     reading its `stsd` once gives the same codec and layout playback uses.
                    //     The `&stsd.data(...)?` borrows the bounded sample description bytes for the parser,
                    //     and `&table` and `data.as_ref()` lend the sample table and media range read-only.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // audio = true;
                    // const info = media.child(source, 'minf');
                    // const table = info?.child(source, 'stbl');
                    // const stsd = table?.child(source, 'stsd');
                    // if (stsd) codec = sound(facts, stsd.data(source, MAX_TAG_TEXT_BYTES), source, table, data);
                    // ```
                    Some(b"soun") if !audio => {
                        // Mark that the first sound track has been consumed.
                        audio = true;
                        // Read the sample table and sample description when all three nested boxes exist.
                        if let Some(info) = media.child(source, b"minf")?
                            && let Some(table) = info.child(source, b"stbl")?
                            && let Some(stsd) = table.child(source, b"stsd")?
                        {
                            // Parse the sample description, fill the sound facts and keep its codec label.
                            codec = sound(
                                facts,
                                &stsd.data(source, MAX_TAG_TEXT_BYTES)?,
                                source,
                                &table,
                                data.as_ref(),
                            )?;
                        }
                        // A sound track's own `udta` can hold a `meta` tag list or a chapter list.
                        if let Some(tags) = track.child(source, b"udta")? {
                            user_data(source, tags, facts)?;
                        }
                        // A sound track can also carry its own `meta` metadata list.
                        if let Some(meta) = track.child(source, b"meta")? {
                            tags::read(source, meta, facts)?;
                        }
                        // What:
                        //     A sound track can reference a chapter track through `tref/chap`.
                        //     `track.child(b"tref")?.child(b"chap")?` finds the chapter track reference box,
                        //     `chapters.data(source, MAX_TAG_TEXT_BYTES)?` reads its body,
                        //     and `word(&..., 0)?` reads the first four-byte big-endian track ID at byte zero.
                        //     `chapter_id` stores that ID in the present `Option` variant.
                        // Why:
                        //     QuickTime stores chapter titles in a separate timed text track named by this reference,
                        //     and ISO/IEC 14496-12 TrackReferenceBox holds the referenced track IDs as 32-bit words.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const refs = track.child(source, 'tref');
                        // const chap = refs?.child(source, 'chap');
                        // if (chap) chapterId = readU32(chap.data(source, MAX_TAG_TEXT_BYTES), 0);
                        // ```
                        if let Some(references) = track.child(source, b"tref")?
                            && let Some(chapters) = references.child(source, b"chap")?
                        {
                            // Store the referenced track ID in the present `Option` variant.
                            chapter_id =
                                Some(word(&chapters.data(source, MAX_TAG_TEXT_BYTES)?, 0)?);
                        }
                    }
                    // What:
                    //     `Some(b"text" | b"sbtl") if texts.len() < MAX_TAG_RECORDS` collects a possible
                    //     chapter text track until the shared record cap is reached.
                    //     `tkhd` supplies the track ID through `position(&head)?`,
                    //     `mdhd` supplies the media timescale through `position(&clock)?`,
                    //     and `minf` is saved so the chapter reader can find the text sample table later.
                    //     `word(&head, ...)` and `word(&clock, ...)` read the 32-bit fields at those offsets.
                    // Why:
                    //     A chapter text track is identified by ID only after the sound track's
                    //     `chap` reference is seen,
                    //     and its sample times are measured in the media timescale stored in `mdhd`.
                    //     BSD/ISO chapter tracks often use handler type `text`,
                    //     while FFmpeg writes `sbtl` for the same role.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (texts.length < MAX_TAG_RECORDS) {
                    //   const tkhd = track.child(source, 'tkhd');
                    //   const mdhd = media.child(source, 'mdhd');
                    //   const info = media.child(source, 'minf');
                    //   if (tkhd && mdhd && info) {
                    //     texts.push([readU32At(tkhd, position(tkhd)), readU32At(mdhd, position(mdhd)), info]);
                    //   }
                    // }
                    // ```
                    Some(b"text" | b"sbtl") if texts.len() < MAX_TAG_RECORDS => {
                        if let Some(tkhd) = track.child(source, b"tkhd")?
                            && let Some(mdhd) = media.child(source, b"mdhd")?
                            && let Some(info) = media.child(source, b"minf")?
                        {
                            // Read the bounded track header body.
                            let head = tkhd.data(source, MAX_TAG_TEXT_BYTES)?;
                            // Read the bounded media header body.
                            let clock = mdhd.data(source, MAX_TAG_TEXT_BYTES)?;
                            // Read the track ID from the track header at the shared clock-field offset.
                            let id = word(&head, position(&head)?)?;
                            // Read the media timescale from the media header at that same offset.
                            let rate = word(&clock, position(&clock)?)?;
                            // `texts.push(...)` appends the candidate tuple to the owned list.
                            texts.push((id, rate, info));
                        }
                    }
                    // Other handler types such as hint tracks carry no File details facts.
                    _ => {}
                }
            }
            // Other movie children need no File details facts.
            _ => {}
        }
    }
    // A movie without `mvhd` cannot provide the required movie clock or be a valid MP4 movie.
    if !found_header {
        return Err(invalid("missing MP4 movie header"));
    }
    // What:
    //     FFmpeg writes both a Nero `chpl` list and a QuickTime text track by default.
    //     If no `chpl` chapters were read,
    //     the sound track named a `chap` track ID,
    //     `data` holds the media range,
    //     and a collected text track has that ID,
    //     this loop selects the first matching `(rate, info)` pair and breaks.
    //     `selected = Some((rate, info))` stores the match in a present `Option`,
    //     and `if let Some((rate, info)) = selected` destructures it for the chapter reader.
    // Why:
    //     Only one chapter encoding should contribute rows so a listener does not see every chapter twice;
    //     `chpl` wins because it already carries titles in one box,
    //     and the referenced text track is the fallback when `chpl` is absent.
    //     The loop replaces an iterator closure so the selection step reads as plain control flow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.chapters.length === 0 && chapterId !== undefined && data !== undefined) {
    //   const selected = texts.find(([id]) => id === chapterId);
    //   if (selected) textTrack(source, selected[2], selected[1], data, facts.chapters);
    // }
    // ```
    if facts.chapters.is_empty()
        && let Some(index) = chapter_id
        && let Some(media) = data
    {
        // Start without a matching text track.
        let mut selected = None;
        // Consume the collected text-track candidates until one has the referenced chapter track ID.
        for (id, rate, info) in texts {
            // A matching ID becomes the present `Option` value and ends the search.
            if id == index {
                // Record the matched timescale and media body in the present `Option` variant.
                selected = Some((rate, info));
                // Stop at the first matching text track.
                break;
            }
        }
        // A matched text track is read for chapters in the media timescale.
        if let Some((rate, info)) = selected {
            // `&mut facts.chapters` lends the chapter list for appending;
            // `?` propagates a malformed chapter table as an error.
            chapters::text_track(source, info, rate, media, &mut facts.chapters)?;
        }
    }
    // What:
    //     `format_name_for("mp4", codec, extension)` builds the Format row's display spelling from
    //     the short container name,
    //     the optional codec label,
    //     and the file ending.
    // Why:
    //     The shared helper in `words.rs` keeps `AAC in MP4`,
    //     `FLAC in MP4` and plain `MP4` consistent with every other container reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // facts.formatName = formatNameFor('mp4', codec, extension);
    // ```
    facts.format_name = format_name_for("mp4", codec, extension);
    // `Ok(())` reports that the movie facts were filled.
    return Ok(());
}

/// What:
///     `read` reads one MP4 movie from the caller's handle at its current stream position
///     and returns the facts File details shows.
///     `input` is any readable and seekable handle positioned at the MP4 file type box,
///     and `extension` is the file ending when the caller knows it.
///     The result is `io::Result<AudioFileFacts>`:
///     `Ok(facts)` carries everything read,
///     and `Err(io::Error)` means the file is not a readable MP4 movie.
/// Why:
///     A tag-only movie has no `mdat`,
///     a normal movie can place its `moov` before or after the media data,
///     and this reader skips media payloads by their validated absolute extents.
///     Leading ID3 or APE tags may have moved the MP4 away from byte zero,
///     so a `body::Relative` adapter translates every offset back to the file type box's origin.
///     A small movie is read once within the shared text byte limit,
///     while a larger one stays on disk as box ranges so a video sample table cannot consume memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(input: ReadSeek, extension?: string): AudioFileFacts {
///   const origin = input.position();
///   const source = new Relative(input, origin);
///   const end = source.seek({ kind: 'end', offset: 0 });
///   const brand = readHeader(source, 0, end);
///   if (!brand || brand.kind !== 'ftyp') throw invalid('missing MP4 file type');
///   // walk top-level boxes for moov, mdat and meta
///   const facts = new AudioFileFacts();
///   const header = metadata ?? throw invalid('missing MP4 movie');
///   if (header.length <= MAX_TAG_TEXT_BYTES) movie(source, Body.memory(header.data(...)), payload, facts, extension);
///   else movie(source, header, payload, facts, extension);
///   return facts;
/// }
/// ```
pub(crate) fn read<R: Read + Seek>(
    input: &mut R,
    extension: Option<&str>,
) -> io::Result<AudioFileFacts> {
    // What:
    //     `input.stream_position()?` asks the underlying handle for its current physical byte offset,
    //     which is the MP4's origin after any leading tag the dispatcher already read.
    //     The `?` returns an I/O failure instead of panicking.
    // Why:
    //     Every box offset in an MP4 is relative to its own file type box,
    //     not to the start of a physical file that may begin with an ID3 tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const origin = input.position();
    // ```
    let origin = input.stream_position()?;
    // What:
    //     `&mut body::Relative { source: input, origin }` borrows `input` mutably inside a
    //     `Relative` adapter from the sibling module.
    //     `source` is the field holding the mutable borrow,
    //     and `origin` is the physical offset of the MP4's own byte zero.
    // Why:
    //     All seeks and positions this reader performs must add the origin on absolute seeks and
    //     subtract it from returned positions,
    //     so the rest of the file can use MP4-relative offsets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = new Relative(input, origin);
    // ```
    let source = &mut body::Relative {
        source: input,
        origin,
    };
    // What:
    //     `source.seek(SeekFrom::End(0))?` asks for the handle's end position relative to the MP4 origin,
    //     which is the file length.
    //     `SeekFrom::End(0)` means zero bytes from the physical end.
    // Why:
    //     Top-level box bounds need a known file end,
    //     and the `Relative` adapter turns the physical end into the MP4-relative `end` limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let end = source.seek({ kind: 'end', offset: 0n });
    // ```
    let mut end = source.seek(SeekFrom::End(0))?;
    // What:
    //     `monochromatic_audio_decode::mp4::header(source, 0, end)?` reads one ISO box header at
    //     offset zero bounded by `end`,
    //     returning `Ok(Option<Header>)`:
    //     `Some(brand)` is the present file type box header,
    //     and `None` means the file is empty.
    //     The `let Some(brand) = ... else` returns `invalid("empty MP4 file")` on `None`.
    //     `brand.kind` is the four-byte box type and `brand.body` is its half-open byte range.
    // Why:
    //     ISO/IEC 14496-12 media files begin with an `ftyp` box,
    //     and `package/audio-decode/core-rust/src/mp4_root.rs` requires the same first box for playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const brand = boxHeader(source, 0n, end);
    // if (!brand) throw invalid('empty MP4 file');
    // ```
    let Some(brand) = monochromatic_audio_decode::mp4::header(source, 0, end)? else {
        return Err(invalid("empty MP4 file"));
    };
    // `&brand.kind != b"ftyp"` compares the borrowed four-byte box type with the literal `ftyp`.
    if &brand.kind != b"ftyp" {
        return Err(invalid("missing MP4 file type"));
    }
    // What:
    //     `AudioFileFacts::default()` constructs the shared facts record with every optional field absent
    //     and every list empty.
    // Why:
    //     Each MP4 box fills only the fields it carries,
    //     so starting from the default record leaves the rest as "Unknown" for File details instead of stale data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts: AudioFileFacts = { tagRecords: [], pictures: [], chapters: [] };
    // ```
    let mut facts = AudioFileFacts::default();
    // `payload = None` keeps the optional `mdat` byte range until a media data box is seen.
    let mut payload = None;
    // `metadata = None` keeps the optional `moov` box body until the movie box is seen.
    let mut metadata = None;
    // The first top-level box after `ftyp` starts at the end of its body range.
    let mut at = brand.body.end;
    // What:
    //     `monochromatic_audio_decode::mp4::top_level_box(source, at, &mut end)?` reads the next
    //     root box header at `at` within `end`.
    //     It returns `Ok(Option<Header>)`;
    //     `Some(item)` is the next box and `None` is a clean end of file.
    //     `&mut end` lends the end limit so the shared reader can shrink it when trailing ID3 or APE
    //     tags sit after the last box.
    // Why:
    //     Root boxes can be skipped by their declared extents without reading media bytes,
    //     and the shared reader already handles trailing tags and open-ended boxes for playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) {
    //   const item = topLevelBox(source, at, end);
    //   if (!item) break;
    //   at = item.body.end;
    //   // match item.kind
    // }
    // ```
    while let Some(item) = monochromatic_audio_decode::mp4::top_level_box(source, at, &mut end)? {
        // Move the next box start to the end of this box's body.
        at = item.body.end;
        // What:
        //     `match &item.kind` borrows the four-byte root box type and dispatches on it.
        //     `b"moov"` keeps the movie box as a `Body::File` in `metadata`.
        //     `b"mdat"` keeps the media data range in `payload`.
        //     `b"meta"` reads a top-level MetaBox metadata list through `tags::read`.
        //     `b"moof" if metadata.is_some()` stops at the first movie fragment once the movie box is known,
        //     as `package/audio-decode/core-rust/src/mp4_root.rs` does for playback.
        //     `Body::File(item.body)` wraps the absolute file range in the file variant of `Body`.
        //     `Some(...)` wraps each kept value in the present `Option` variant.
        // Why:
        //     Only the movie box,
        //     media data extents and top-level metadata matter to File details;
        //     skipping other root boxes by header keeps opening independent of the song's length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (fourCC(item.kind)) {
        //   case 'moov': metadata = Body.file(item.body); break;
        //   case 'mdat': payload = item.body; break;
        //   case 'meta': readTags(source, Body.file(item.body), facts); break;
        //   case 'moof': if (metadata) breakLoop; break;
        // }
        // ```
        match &item.kind {
            // The movie box holds all movie, track and chapter metadata, but stays unread until found.
            b"moov" => metadata = Some(Body::File(item.body)),
            // A media data box gives the absolute range used to bound first-frame and chapter sample reads.
            b"mdat" => payload = Some(item.body),
            // A top-level MetaBox holds an iTunes metadata list at the file level.
            b"meta" => tags::read(source, Body::File(item.body), &mut facts)?,
            // A movie fragment starts after the movie box; File details needs only the movie box's tables.
            b"moof" if metadata.is_some() => break,
            // Other root boxes such as free space need no facts.
            _ => {}
        }
        // Once both the movie box and a media data box are known, no later root box can add facts here.
        if metadata.is_some() && payload.is_some() {
            break;
        }
    }
    // What:
    //     `let Some(header) = metadata else { return Err(invalid("missing MP4 movie")); };`
    //     unwraps the movie box body or returns the fixed error when no `moov` box was seen.
    //     `header` is the `Body` holding that box's range.
    // Why:
    //     Without a movie box there are no tracks or clocks to report,
    //     and `package/audio-decode/core-rust/src/mp4_root.rs` rejects such a file with the same reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata) throw invalid('missing MP4 movie');
    // const header = metadata;
    // ```
    let Some(header) = metadata else {
        return Err(invalid("missing MP4 movie"));
    };
    // What:
    //     `if header.len() <= MAX_TAG_TEXT_BYTES as u64` tests whether the whole `moov` body fits the
    //     shared text byte limit.
    //     The small branch reads the body once with `header.data(...)` into a `Cow` of bytes and passes
    //     `Body::Memory(&bytes)` to `movie`.
    //     The large branch passes the file-backed `header` body so the movie reader seeks to individual boxes.
    //     `as u64` widens the `usize` byte limit for comparison with the body's 64-bit length.
    //     `&bytes` borrows the read buffer for the duration of the `movie` call.
    // Why:
    //     One bounded read is cheap for a small movie,
    //     while a larger movie must not load its sample tables and cover artwork merely to reach a sibling tag.
    //     Both branches fill the same facts and return any reading error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const headerBody = header.length <= MAX_TAG_TEXT_BYTES
    //   ? Body.memory(header.data(source, MAX_TAG_TEXT_BYTES))
    //   : header;
    // movie(source, headerBody, payload, facts, extension);
    // ```
    if header.len() <= MAX_TAG_TEXT_BYTES as u64 {
        // Read the bounded in-memory movie body.
        let bytes = header.data(source, MAX_TAG_TEXT_BYTES)?;
        // `Body::Memory(&bytes)` borrows those bytes as the memory variant of `Body`.
        movie(source, Body::Memory(&bytes), payload, &mut facts, extension)?;
    } else {
        // A large movie keeps its file-backed body and reads only requested boxes.
        movie(source, header, payload, &mut facts, extension)?;
    }
    // `Ok(facts)` wraps the filled facts record in the success variant of `io::Result`.
    return Ok(facts);
}
