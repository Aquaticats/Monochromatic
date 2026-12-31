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
    Element,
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

/// EBML identifier at the beginning of an encoded document.
const EBML: u32 = 0x1a45_dfa3;
/// The container type in that document's header.
const DOC_TYPE: u32 = 0x4282;
/// The outer movie or recording.
const SEGMENT: u32 = 0x1853_8067;
/// Segment metadata,
/// including the timestamp scale.
pub(super) const INFO: u32 = 0x1549_a966;
/// The unit of segment timestamps,
/// expressed in nanoseconds.
const TIMESTAMP_SCALE: u32 = 0x2a_d7_b1;
/// All TrackEntry elements in file order.
pub(super) const TRACKS: u32 = 0x1654_ae6b;
/// One track description.
const TRACK_ENTRY: u32 = 0xae;
/// The identifier used by blocks belonging to this track.
const NUMBER: u32 = 0xd7;
/// Audio,
/// video and subtitle tracks use different type codes.
const KIND: u32 = 0x83;
/// The audio track type in RFC 9559 section 5.1.4.
const AUDIO: u64 = 2;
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
/// One group of timestamped blocks within a segment.
pub(super) const CLUSTER: u32 = 0x1f43_b675;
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

/// Position at the first cluster after reading the headers.
pub(super) struct Layout {
    /// Absolute segment end if supplied.
    pub(super) end: Option<u64>,
    /// First Cluster,
    /// whose children have not been read yet.
    pub(super) cluster: Element,
    /// Nanoseconds per segment tick.
    pub(super) scale: u64,
    /// The first audio track in document order.
    pub(super) track: Track,
}

/// Verify the EBML DocType before looking for Matroska elements.
fn document(
    input: &mut Input<impl Read + Seek>,
    end: u64,
) -> io::Result<()> {
    let mut supported = false;
    while let Some(element) = input.next(Some(end))? {
        let limit = element.limit()?;
        if element.id == DOC_TYPE {
            supported = match limit - input.at {
                4 => input.field::<4>(limit)? == *b"webm",
                8 => input.field::<8>(limit)? == *b"matroska",
                _ => false,
            };
        }
        input.skip(limit)?;
    }
    if !supported {
        return Err(unsupported("Expected a Matroska or WebM document"));
    }
    return Ok(());
}

/// TimestampScale defaults to a millisecond under RFC 9559 section 5.1.2.9.
const DEFAULT_SCALE: u64 = 1_000_000;

/// Skip titles,
/// muxer names and other metadata without allocating them.
fn read_scale(
    input: &mut Input<impl Read + Seek>,
    end: u64,
) -> io::Result<u64> {
    let mut scale = DEFAULT_SCALE;
    while let Some(element) = input.next(Some(end))? {
        let limit = element.limit()?;
        if element.id == TIMESTAMP_SCALE {
            scale = input.integer(limit, false)?;
            if scale == 0 {
                return Err(invalid("Zero Matroska timestamp scale"));
            }
        }
        input.skip(limit)?;
    }
    return Ok(scale);
}

/// Inspect only the bounded fields needed to identify the codec and its clock.
fn entry(
    input: &mut Input<impl Read + Seek>,
    end: u64,
) -> io::Result<Option<Track>> {
    let mut number = 0;
    let mut kind = 0;
    let mut opus = false;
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
            CODEC_ID => {
                opus = size == OPUS.len() as u64 && input.field::<{ OPUS.len() }>(limit)? == *OPUS
            }
            PRIVATE if size == OPUS_HEAD_MIN_LEN as u64 => {
                private = Some(input.field::<OPUS_HEAD_MIN_LEN>(limit)?);
            }
            CODEC_DELAY => delay_ns = Some(input.integer(limit, false)?),
            ENCODINGS => encoded = true,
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
    if kind != AUDIO {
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
fn first_audio(
    input: &mut Input<impl Read + Seek>,
    end: u64,
) -> io::Result<Track> {
    while let Some(element) = input.next(Some(end))? {
        let limit = element.limit()?;
        if element.id == TRACK_ENTRY
            && let Some(track) = entry(input, limit)?
        {
            input.skip(end)?;
            return Ok(track);
        }
        input.skip(limit)?;
    }
    return Err(unsupported("No Matroska audio track"));
}

/// Read only as far as the opening cluster.
/// Files requiring a cue lookup use another reader.
pub(super) fn layout(input: &mut Input<impl Read + Seek>) -> io::Result<Layout> {
    let Some(header) = input.next(None)? else {
        return Err(unsupported("Missing EBML document"));
    };
    if header.id != EBML {
        return Err(unsupported("Expected an EBML header"));
    }
    document(input, header.limit()?)?;
    let segment = loop {
        let Some(element) = input.next(None)? else {
            return Err(invalid("Missing Matroska Segment"));
        };
        if element.id == SEGMENT {
            break element;
        }
        input.skip(element.limit()?)?;
    };
    let mut scale = DEFAULT_SCALE;
    let mut audio = None;
    while let Some(element) = input.next(segment.end)? {
        match element.id {
            INFO => scale = read_scale(input, element.limit()?)?,
            TRACKS if audio.is_none() => audio = Some(first_audio(input, element.limit()?)?),
            CLUSTER => {
                let Some(track) = audio else {
                    return Err(unsupported(
                        "Matroska tracks must precede the first Cluster",
                    ));
                };
                return Ok(Layout {
                    end: segment.end,
                    cluster: element,
                    scale,
                    track,
                });
            }
            _ => input.skip(element.limit()?)?,
        }
    }
    return Err(invalid("Matroska Segment has no Cluster"));
}
