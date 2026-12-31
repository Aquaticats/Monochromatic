// SPDX-License-Identifier: LGPL-3.0-or-later
//! Locate the Segment and the first Cluster in Matroska and WebM.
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
/// Audio selection also records whether the file contains moving pictures.
use super::tracks::{
    Track,
    first_audio,
};
use super::{
    CUES,
    SEEK_HEAD,
    cues,
};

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
/// Segment duration expressed as floating-point Segment Ticks.
const DURATION: u32 = 0x4489;
/// All TrackEntry elements in file order.
pub(super) const TRACKS: u32 = 0x1654_ae6b;
/// One group of timestamped blocks within a segment.
pub(super) const CLUSTER: u32 = 0x1f43_b675;
/// Position at the first cluster after reading the headers.
pub(super) struct Layout {
    /// Offset relative to which positions in SeekHead and Cues are stored.
    pub(super) segment: u64,
    /// Absolute offset of the Cues element,
    /// left unread until explicit seeking.
    pub(super) cues: Option<u64>,
    /// Estimated container end in output frames before correcting for encoder delay and offset.
    pub(super) declared_frames: Option<u64>,
    /// Moving video shares the file with this audio track.
    pub(super) video: bool,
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
) -> io::Result<(u64, Option<f64>)> {
    let mut scale = DEFAULT_SCALE;
    let mut duration = None;
    while let Some(element) = input.next(Some(end))? {
        let limit = element.limit()?;
        if element.id == TIMESTAMP_SCALE {
            scale = input.integer(limit, false)?;
            if scale == 0 {
                return Err(invalid("Zero Matroska timestamp scale"));
            }
        }
        if element.id == DURATION {
            duration = match limit - input.at {
                4 => Some(f64::from(f32::from_be_bytes(input.field(limit)?))),
                8 => Some(f64::from_be_bytes(input.field(limit)?)),
                _ => None,
            };
        }
        input.skip(limit)?;
    }
    return Ok((scale, duration));
}

/// Validate the EBML document before either playback or the held-file probe.
fn find_segment(input: &mut Input<impl Read + Seek>) -> io::Result<Element> {
    let Some(header) = input.next(None)? else {
        return Err(unsupported("Missing EBML document"));
    };
    if header.id != EBML {
        return Err(unsupported("Expected an EBML header"));
    }
    document(input, header.limit()?)?;
    let segment = loop {
        let Some(element) = input.next(None)? else {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Missing Matroska Segment",
            ));
        };
        if element.id == SEGMENT {
            break element;
        }
        input.skip(element.limit()?)?;
    };
    return Ok(segment);
}

/// Read just the declared duration and track types needed by a held-file probe.
/// No positive duration,
/// no audio or only static artwork leaves the full window.
pub fn moving_picture_duration(source: &mut (impl Read + Seek)) -> io::Result<Option<f64>> {
    let mut input = Input::open(source)?;
    let segment = find_segment(&mut input)?;
    let mut seconds = None;
    let mut video = false;
    while let Some(element) = input.next_segment_child(segment.end)? {
        match element.id {
            INFO => {
                let (scale, duration) = read_scale(&mut input, element.limit()?)?;
                seconds = match duration {
                    Some(ticks) => {
                        let value = ticks.round() * scale as f64 / 1_000_000_000.0;
                        (value.is_finite() && value > 0.0).then_some(value)
                    }
                    None => None,
                };
            }
            TRACKS => {
                video = super::tracks::has_sound_and_video(&mut input, element.limit()?)?;
                if !video {
                    return Ok(None);
                }
            }
            CLUSTER => break,
            _ => input.skip(element.limit()?)?,
        }
        if video && seconds.is_some() {
            return Ok(seconds);
        }
    }
    return Ok(None);
}

/// Read only as far as the opening cluster.
/// Remember the cue location without seeking out of the player's held data.
pub(super) fn layout(input: &mut Input<impl Read + Seek>) -> io::Result<Layout> {
    let segment = find_segment(input)?;
    let mut scale = DEFAULT_SCALE;
    let base = input.at;
    let mut audio = None;
    let mut duration_ticks = None;
    let mut cues = None;
    loop {
        let offset = input.at;
        let Some(element) = input.next_segment_child(segment.end)? else {
            break;
        };
        match element.id {
            INFO => (scale, duration_ticks) = read_scale(input, element.limit()?)?,
            SEEK_HEAD => {
                if let Some(relative) = cues::location(input, element.limit()?)? {
                    cues = base.checked_add(relative);
                }
            }
            CUES => {
                cues = Some(offset);
                input.skip(element.limit()?)?;
            }
            TRACKS if audio.is_none() => audio = Some(first_audio(input, element.limit()?)?),
            TRACKS => return Err(unsupported("Multiple Matroska Tracks elements")),
            CLUSTER => {
                let Some((track, video)) = audio else {
                    return Err(unsupported(
                        "Matroska tracks must precede the first Cluster",
                    ));
                };
                // Tracks and Info may arrive in either order. Convert only once both are known.
                let declared_frames = match duration_ticks {
                    Some(ticks) => {
                        let count =
                            ticks * scale as f64 * f64::from(track.codec.rate()) / 1_000_000_000.0;
                        (count > 0.0 && count < u64::MAX as f64).then_some(count.round() as u64)
                    }
                    None => None,
                };
                return Ok(Layout {
                    segment: base,
                    cues,
                    declared_frames,
                    video,
                    end: segment.end,
                    cluster: element,
                    scale,
                    track,
                });
            }
            _ => input.skip(element.limit()?)?,
        }
    }
    return Err(io::Error::new(
        io::ErrorKind::UnexpectedEof,
        "Matroska Segment has no Cluster",
    ));
}
