// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Locate the first audio TrackEntry in Matroska and WebM and parse only what the reader needs.
//!     A TrackEntry carries the track number,
//!     type,
//!     codec identifier,
//!     CodecPrivate record and optional CodecDelay;
//!     audio and video tracks can appear in any order and are interleaved in blocks.
//! Why:
//!     The playlist must play the first audio track,
//!     while other audio,
//!     video and subtitle tracks are skipped by offset.
//!     The parser also reports whether the file has moving video so the player can size its read-ahead window.
//!     Rust adaptation of FFmpeg n9.1 `matroska_read_header` and `matroska_parse_tracks`
//!     in `libavformat/matroskadec.c`,
//!     copyright 2003 to 2008 The FFmpeg Project,
//!     LGPL 2.1 or later.
//!     Element IDs are from `libavformat/matroska.h` and RFC 9559 section 5.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Track = { number: bigint; codec: Codec; delay: number };
//! export function firstAudio(input: Input, end: bigint): [Track, boolean];
//! export function hasSoundAndVideo(input: Input, end: bigint): boolean;
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` supplies `io::Result` and `io::Error`,
///     while `Read` and `Seek` are the traits of the caller's byte source.
/// Why:
///     Track parsing reads through the same generic buffer as the rest of the reader
///     and reports every malformed field through one error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the track reader throws an Error.
/// ```
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
///     `super::codec::Codec` is the enum holding the validated decoder configuration for a selected track.
/// Why:
///     Track setup must construct the exact codec variant for the codec identifier and private record,
///     so timing and packet decoding read from one validated header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Codec } from './matroska_codec.ts';
/// ```
use super::codec::Codec;
/// What:
///     `super::elements` supplies `Input` (the checked EBML cursor),
///     `invalid` (a malformed element error) and `unsupported` (a valid feature another reader can handle).
/// Why:
///     Every TrackEntry field is read through the same bounds-checked EBML reader,
///     and unsupported encodings must be distinguished from corrupt input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Input, invalid, unsupported } from './matroska_elements.ts';
/// ```
use super::elements::{
    Input,
    invalid,
    unsupported,
};
/// What:
///     `super::seeking::WINDOW` is the 128 KiB lookup window used for index searches and large CodecPrivate records.
/// Why:
///     Setup data is capped at the same single read-ahead piece used for index searches,
///     so one track cannot allocate an unbounded private record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WINDOW } from './matroska_seek.ts';
/// ```
use super::seeking::WINDOW;
/// What:
///     `super::timing::frames` converts a nanosecond delay at a given output rate into whole output frames.
/// Why:
///     CodecDelay is stored in nanoseconds while the clock works in output frames,
///     so both CodecDelay and the Opus pre-skip must use the same conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { frames } from './matroska_timing.ts';
/// ```
use super::timing::frames;

/// What:
///     `TRACK_ENTRY` is the EBML identifier `0xAE` of one TrackEntry inside the Tracks element.
/// Why:
///     The Tracks element contains one TrackEntry per track,
///     and the parser only descends into these entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACK_ENTRY = 0xae;
/// ```
const TRACK_ENTRY: u32 = 0xae;
/// What:
///     `NUMBER` is the EBML identifier `0xD7` of the track number used by blocks belonging to this track.
/// Why:
///     Every SimpleBlock and BlockGroup carries this number,
///     and the reader compares it to select audio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NUMBER = 0xd7;
/// ```
const NUMBER: u32 = 0xd7;
/// What:
///     `KIND` is the EBML identifier `0x83` of the track type element.
/// Why:
///     Audio,
///     video and subtitle tracks use different type codes,
///     and only audio is playable while video affects the read-ahead window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KIND = 0x83;
/// ```
const KIND: u32 = 0x83;
/// What:
///     `AUDIO` is the track type code 2 in RFC 9559 section 5.1.4.
/// Why:
///     The reader accepts only a track whose kind equals this value as sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AUDIO = 2n;
/// ```
const AUDIO: u64 = 2;
/// What:
///     `VIDEO` is the track type code 1 in RFC 9559 section 5.1.4.
/// Why:
///     A video track may require a smaller read-ahead allocation and its CodecPrivate can be skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VIDEO = 1n;
/// ```
const VIDEO: u64 = 1;
/// What:
///     `CODEC_ID` is the EBML identifier `0x86` of the text codec name such as `A_OPUS`.
/// Why:
///     The codec identifier selects which private-record parser and decoder the track uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODEC_ID = 0x86;
/// ```
const CODEC_ID: u32 = 0x86;
/// What:
///     `PRIVATE` is the EBML identifier `0x63A2` of the codec-specific initialization record.
/// Why:
///     CodecPrivate holds the OpusHead,
///     FLAC STREAMINFO,
///     Vorbis headers or AAC configuration bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE = 0x63a2;
/// ```
const PRIVATE: u32 = 0x63a2;
/// What:
///     `CODEC_DELAY` is the EBML identifier `0x56AA` of the initial decoded audio to discard,
///     in nanoseconds.
/// Why:
///     Encoder delay must be removed once from the output clock so a listener hears the song from sample zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODEC_DELAY = 0x56aa;
/// ```
const CODEC_DELAY: u32 = 0x56aa;
/// What:
///     `TRACK_SCALE` is the EBML identifier `0x23314F` of TrackTimestampScale,
///     the multiplier on block timestamps.
/// Why:
///     This reader supports only the unit scale;
///     any other value needs a reader that rescales timestamps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACK_SCALE = 0x23314f;
/// ```
const TRACK_SCALE: u32 = 0x23_31_4f;
/// What:
///     `ENCODINGS` is the EBML identifier `0x6D80` of ContentEncodings (compression,
///     encryption or header removal).
/// Why:
///     Any content encoding requires a different block reader,
///     so its presence declines the track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENCODINGS = 0x6d80;
/// ```
const ENCODINGS: u32 = 0x6d80;
/// What:
///     `OPERATION` is the EBML identifier `0xE2` of TrackOperation,
///     which combines tracks for decoding.
/// Why:
///     Combined tracks cannot be decoded as one independent audio stream,
///     so this reader declines them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPERATION = 0xe2;
/// ```
const OPERATION: u32 = 0xe2;
/// What:
///     `DECODE_ALL` is the EBML identifier `0xAA` of CodecDecodeAll,
///     a flag saying the codec can decode without earlier state.
/// Why:
///     A decoder reset is required when codec state comes from earlier tracks,
///     so a zero value here marks the track unsupported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECODE_ALL = 0xaa;
/// ```
const DECODE_ALL: u32 = 0xaa;
/// What:
///     `IDENTIFIER` is the longest supported codec identifier length,
///     the byte length of `A_PCM/FLOAT/IEEE`.
///     `usize` is used for array lengths;
///     its siblings `u32` and `u16` would need casts and `isize` is signed.
/// Why:
///     Fixed buffers hold the codec identifier in place,
///     and this bound lets the entry parser reject or skip a longer name without allocating.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDENTIFIER = 'A_PCM/FLOAT/IEEE'.length;
/// ```
const IDENTIFIER: usize = b"A_PCM/FLOAT/IEEE".len();
/// What:
///     `INLINE` is the bytes of a FLAC signature,
///     metadata header and STREAMINFO (RFC 9639 sections 7 and 8.2).
///     It also covers OpusHead and the small AAC configuration records kept inline.
/// Why:
///     CodecPrivate records up to this length,
///     or any A_FLAC record,
///     are read into a fixed stack buffer
///     so the common case needs no heap allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INLINE = 'fLaC'.length + 4 + 34;
/// ```
const INLINE: usize = b"fLaC".len() + size_of::<u32>() + 34;

/// What:
///     `Track` is the selected audio track's parameters used when filtering blocks and trimming decoded packets.
///     `number` is its Matroska track number,
///     `codec` is its validated decoder configuration,
///     and `delay` is its CodecDelay converted to output frames.
/// Why:
///     Video and secondary audio tracks may interleave their blocks with this one,
///     so the packet loop needs the number to select blocks and the codec to interpret them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Track = { number: bigint; codec: Codec; delay: number };
/// ```
pub(super) struct Track {
    /// Matroska track numbers start at one and need not be consecutive.
    /// `u64` matches the EBML unsigned integer range and the block track-number type;
    /// its siblings `u32` and `u16` would truncate legal large track numbers.
    pub(super) number: u64,
    /// Validated decoder configuration and packet layout for this track.
    pub(super) codec: Codec,
    /// CodecDelay converted to output frames,
    /// applied only once.
    /// `u32` matches decoded packet frame counts;
    /// `u64` and `usize` are wider than the trim counter.
    pub(super) delay: u32,
}

/// What:
///     `entry` inspects one TrackEntry and returns a `Track` only when it is the first audio track and
///     `selection_done` is false.
///     `end` is the entry's byte limit,
///     `selection_done` means an audio track was already chosen,
///     and `summary` records whether any audio and moving video tracks exist.
///     `Option<Track>` is `Track | undefined`;
///     `None` means this entry is not chosen for decoding.
/// Why:
///     Only the bounded fields needed for the codec and clock are read,
///     and a picture track's large CodecPrivate can be skipped while still noting that video exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entry(input: Input, end: bigint, selectionDone: boolean, summary: Summary): Track | undefined { /* walk fields */ }
/// ```
fn entry(
    input: &mut Input<impl Read + Seek>,
    end: u64,
    selection_done: bool,
    summary: &mut Summary,
) -> io::Result<Option<Track>> {
    let mut number = 0;
    let mut kind = 0;
    // Fixed array buffers hold the identifier and small private records without allocation.
    let mut id = [0; IDENTIFIER];
    let mut used = 0;
    let mut audio = None;
    let mut fixed = [0; INLINE];
    let mut fixed_size = 0;
    // `Vec::new()` creates an empty owned list for larger CodecPrivate records.
    let mut setup = Vec::new();
    let mut delay_ns = None;
    let mut encoded = false;
    let mut unit_scale = true;
    while let Some(element) = input.next(Some(end))? {
        let limit = element.limit()?;
        let size = limit - input.at;
        match element.id {
            // Audio element range is saved so PCM and MPEG can read its children in place.
            0xe1 => audio = Some((input.at, limit)),
            NUMBER => number = input.integer(limit, false)?,
            KIND => kind = input.integer(limit, false)?,
            CODEC_ID if size <= IDENTIFIER as u64 => {
                used = size as usize;
                input.fill(&mut id[..used], Some(limit))?;
            }
            PRIVATE if !selection_done && kind != VIDEO => {
                if fixed_size != 0 || !setup.is_empty() {
                    return Err(invalid("Duplicate Matroska CodecPrivate records"));
                }
                // Read only the required FLAC metadata, skipping any attached picture.
                if size <= INLINE as u64 || &id[..used] == b"A_FLAC" {
                    fixed_size = size.min(INLINE as u64) as usize;
                    input.fill(&mut fixed[..fixed_size], Some(limit))?;
                } else if size <= WINDOW {
                    // `resize` grows the list to hold the whole bounded record.
                    setup.resize(size as usize, 0);
                    input.fill(&mut setup, Some(limit))?;
                }
            }
            CODEC_DELAY => delay_ns = Some(input.integer(limit, false)?),
            // Both content encodings and track operations mean this reader cannot decode the track.
            ENCODINGS | OPERATION => encoded = true,
            // CodecDecodeAll defaults to one; zero means the decoder needs the earlier track's state.
            DECODE_ALL => encoded |= input.integer(limit, false)? == 0,
            TRACK_SCALE => {
                // Support explicit unity as well as the implicit default.
                unit_scale = match size {
                    4 => f32::from_be_bytes(input.field(limit)?) == 1.0,
                    8 => f64::from_be_bytes(input.field(limit)?) == 1.0,
                    _ => false,
                };
            }
            // Unknown fields are skipped by their declared extent.
            _ => {}
        }
        input.skip(limit)?;
    }
    let codec_id = &id[..used];
    summary.audio |= kind == AUDIO;
    // A still cover image does not make the file a moving picture.
    summary.video |=
        kind == VIDEO && !matches!(codec_id, b"V_MJPEG" | b"V_PNG" | b"V_WEBP" | b"V_GIF");
    if kind != AUDIO || selection_done {
        return Ok(None);
    }
    if number == 0 {
        return Err(invalid("Audio TrackEntry has no track number"));
    }
    if encoded || !unit_scale {
        return Err(unsupported(
            "First Matroska audio track needs a different reader",
        ));
    }
    // Borrow whichever buffer holds the private record, preferring the larger heap copy.
    let bytes = if setup.is_empty() {
        &fixed[..fixed_size]
    } else {
        setup.as_slice()
    };
    let codec = if codec_id.starts_with(b"A_PCM/") {
        if !bytes.is_empty() {
            return Err(unsupported("unexpected Matroska PCM private data"));
        }
        Codec::Pcm(super::pcm::Pcm::read(input, audio, codec_id)?)
    } else if matches!(codec_id, b"A_MPEG/L1" | b"A_MPEG/L2" | b"A_MPEG/L3") {
        let (rate, channels, _) = super::pcm::audio_layout(input, audio)?;
        // ISO/IEC 11172-3 and 13818-3 frame sizes. MPEG-2 and 2.5 halve
        // the Layer III granule count relative to MPEG-1.
        let step = match codec_id {
            b"A_MPEG/L1" => 384,
            b"A_MPEG/L3" if rate < 32_000 => 576,
            _ => 1152,
        };
        let mpeg = crate::mp3::PacketDecoder::new(rate, channels)?;
        Codec::Mpeg(Box::new(mpeg), step)
    } else {
        if bytes.is_empty() {
            return Err(unsupported("Matroska CodecPrivate is missing or too large"));
        }
        Codec::open(codec_id, bytes)?
    };
    if codec.rate() == 0 || codec.channels() == 0 {
        return Err(invalid(
            "Matroska track has no output rate or channel count",
        ));
    }
    // Both representations describe the same skip. Never add them together.
    let delay = match (delay_ns, &codec) {
        (Some(nanos), _) => frames(nanos, codec.rate())?,
        (None, Codec::Opus(header)) => u32::from(header.pre_skip),
        _ => 0,
    };
    return Ok(Some(Track {
        number,
        codec,
        delay,
    }));
}

/// What:
///     `Summary` records only whether the file has an audio track and a moving-picture track.
///     `#[derive(Default)]` starts both fields as `false` before the first track is seen.
/// Why:
///     Track kinds alone suffice to size the read-ahead window,
///     and the background header probe can stop parsing codecs once it knows both answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Summary = { audio: boolean; video: boolean };
/// ```
#[derive(Default)]
struct Summary {
    /// True when any TrackEntry has the audio kind code.
    audio: bool,
    /// True when any video TrackEntry uses a moving-picture codec rather than a still image.
    video: bool,
}

/// What:
///     `scan` walks every TrackEntry and either selects the first audio track (`select` true)
///     or only fills `Summary` (`select` false).
///     It returns the optional selected track and the summary.
/// Why:
///     The background header probe skips every CodecPrivate and never constructs a decoder,
///     while the real open path must construct exactly the first audio track's codec.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scan(input: Input, end: bigint, select: boolean): [Track | undefined, Summary] {
///   // walk Tracks children, call entry on each TRACK_ENTRY
/// }
/// ```
fn scan(
    input: &mut Input<impl Read + Seek>,
    end: u64,
    select: bool,
) -> io::Result<(Option<Track>, Summary)> {
    let mut audio = None;
    let mut summary = Summary::default();
    while let Some(element) = input.next(Some(end))? {
        let limit = element.limit()?;
        if element.id == TRACK_ENTRY
            && let Some(track) = entry(input, limit, !select || audio.is_some(), &mut summary)?
        {
            audio = Some(track);
        }
        input.skip(limit)?;
    }
    return Ok((audio, summary));
}

/// What:
///     `has_sound_and_video` reports whether the Tracks element has both an audio track and a moving video track.
/// Why:
///     A picture-only file has no playable sound for the music player to hold,
///     and the player only shrinks its read-ahead window when both kinds exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasSoundAndVideo(input: Input, end: bigint): boolean {
///   const [, summary] = scan(input, end, false);
///   return summary.audio && summary.video;
/// }
/// ```
pub(super) fn has_sound_and_video(
    input: &mut Input<impl Read + Seek>,
    end: u64,
) -> io::Result<bool> {
    let (_, summary) = scan(input, end, false)?;
    return Ok(summary.audio && summary.video);
}

/// What:
///     `first_audio` returns the first audio track in document order and whether moving video is present.
///     If no audio track exists it returns `Unsupported`.
/// Why:
///     Preserve first-audio selection even if a later track is easier to decode,
///     because the file's first audio track is the song the listener expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstAudio(input: Input, end: bigint): [Track, boolean] {
///   const [audio, summary] = scan(input, end, true);
///   if (audio === undefined) throw unsupported('No Matroska audio track');
///   return [audio, summary.video];
/// }
/// ```
pub(super) fn first_audio(
    input: &mut Input<impl Read + Seek>,
    end: u64,
) -> io::Result<(Track, bool)> {
    let (audio, summary) = scan(input, end, true)?;
    let Some(track) = audio else {
        return Err(unsupported("No Matroska audio track"));
    };
    return Ok((track, summary.video));
}
