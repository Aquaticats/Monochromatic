// SPDX-License-Identifier: LGPL-3.0-or-later
//! Locate the first audio TrackEntry in Matroska and WebM.
//! Rust adaptation of FFmpeg n9.1 matroska_read_header and matroska_parse_tracks
//! in libavformat/matroskadec.c,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.
//! Element IDs are from libavformat/matroska.h and RFC 9559 section 5.

/// Read metadata and seek past fields unrelated to this audio track.
use std::io::{
    self,
    Read,
    Seek,
};

/// All fields use the same checked EBML reader and error classification.
use super::elements::{
    Input,
    invalid,
    unsupported,
};
/// Convert CodecDelay from nanoseconds at the Opus sample rate.
use super::timing::frames;
/// The container's CodecPrivate record has the same structure as the Ogg OpusHead.
use crate::ogg::OpusHeader;
/// A family-zero OpusHead contains only the fixed part of RFC 7845 section 5.1.
use oxideav_opus::OPUS_HEAD_MIN_LEN;

/// One track description.
const TRACK_ENTRY: u32 = 0xae;
/// The identifier used by blocks belonging to this track.
const NUMBER: u32 = 0xd7;
/// Audio,
/// video and subtitle tracks use different type codes.
const KIND: u32 = 0x83;
/// The audio track type in RFC 9559 section 5.1.4.
const AUDIO: u64 = 2;
/// A video track may require a smaller read-ahead allocation.
const VIDEO: u64 = 1;
/// Codec name,
/// such as A_OPUS.
const CODEC_ID: u32 = 0x86;
/// For Opus this is the binary identification record.
const PRIVATE: u32 = 0x63a2;
/// Number of nanoseconds of initial decoded audio to discard.
const CODEC_DELAY: u32 = 0x56aa;
/// Time multiplier applied to block timestamps on this track.
const TRACK_SCALE: u32 = 0x23_31_4f;
/// Header removal,
/// compression and encryption require other decoders.
const ENCODINGS: u32 = 0x6d80;
/// Track combinations cannot be decoded as one independent Opus stream.
const OPERATION: u32 = 0xe2;
/// A decoder reset is required when codec state comes from earlier tracks.
const DECODE_ALL: u32 = 0xaa;
/// Codec identifier from the Matroska codec mappings.
const OPUS: &[u8; 6] = b"A_OPUS";

/// What:
///     Track parameters used when filtering blocks and trimming decoded packets.
/// Why:
///     Video and secondary audio tracks may interleave their blocks with this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Track = { number: bigint, header: OpusHeader, delay: number };
/// ```
pub(super) struct Track {
    /// Matroska track numbers start at one and need not be consecutive.
    pub(super) number: u64,
    /// Includes channel count,
    /// Opus pre-skip and gain.
    pub(super) header: OpusHeader,
    /// CodecDelay converted to 48 kHz frames,
    /// applied only once.
    pub(super) delay: u32,
}

/// Inspect only the bounded fields needed to identify the codec and its clock.
fn entry(
    input: &mut Input<impl Read + Seek>,
    end: u64,
    selected: bool,
    video: &mut bool,
) -> io::Result<Option<Track>> {
    let mut number = 0;
    let mut kind = 0;
    let mut opus = false;
    let mut still = false;
    let mut private = None;
    let mut delay_ns = None;
    let mut encoded = false;
    let mut unit_scale = true;
    while let Some(element) = input.next(Some(end))? {
        let limit = element.limit()?;
        let size = limit - input.at;
        match element.id {
            NUMBER => number = input.integer(limit, false)?,
            KIND => kind = input.integer(limit, false)?,
            CODEC_ID if size == OPUS.len() as u64 => {
                opus = input.field::<{ OPUS.len() }>(limit)? == *OPUS
            }
            CODEC_ID if size == 7 => still = input.field::<7>(limit)? == *b"V_MJPEG",
            CODEC_ID if size == 5 => still = input.field::<5>(limit)? == *b"V_PNG",
            PRIVATE if size == OPUS_HEAD_MIN_LEN as u64 => {
                private = Some(input.field::<OPUS_HEAD_MIN_LEN>(limit)?);
            }
            CODEC_DELAY => delay_ns = Some(input.integer(limit, false)?),
            ENCODINGS | OPERATION => encoded = true,
            DECODE_ALL => encoded |= input.integer(limit, false)? == 0,
            TRACK_SCALE => {
                // Support explicit unity as well as the implicit default.
                unit_scale = match size {
                    4 => f32::from_be_bytes(input.field(limit)?) == 1.0,
                    8 => f64::from_be_bytes(input.field(limit)?) == 1.0,
                    _ => false,
                };
            }
            _ => {}
        }
        input.skip(limit)?;
    }
    *video |= kind == VIDEO && !still;
    if kind != AUDIO || selected {
        return Ok(None);
    }
    if number == 0 {
        return Err(invalid("Audio TrackEntry has no track number"));
    }
    if !opus || encoded || !unit_scale {
        return Err(unsupported(
            "First Matroska audio track needs a different reader",
        ));
    }
    let Some(bytes) = private else {
        return Err(unsupported(
            "Expected a family-zero OpusHead in CodecPrivate",
        ));
    };
    let header = OpusHeader::parse(&bytes)?;
    // Both representations describe the same skip. Never add them together.
    let delay = match delay_ns {
        Some(nanos) => frames(nanos)?,
        None => u32::from(header.pre_skip),
    };
    return Ok(Some(Track {
        number,
        header,
        delay,
    }));
}

/// Preserve first-audio selection even if a later track is easier to decode.
pub(super) fn first_audio(
    input: &mut Input<impl Read + Seek>,
    end: u64,
) -> io::Result<(Track, bool)> {
    let mut audio = None;
    let mut video = false;
    while let Some(element) = input.next(Some(end))? {
        let limit = element.limit()?;
        if element.id == TRACK_ENTRY
            && let Some(track) = entry(input, limit, audio.is_some(), &mut video)?
        {
            audio = Some(track);
        }
        input.skip(limit)?;
    }
    let Some(track) = audio else {
        return Err(unsupported("No Matroska audio track"));
    };
    return Ok((track, video));
}
