// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Locate the EBML document,
//!     its Segment and the first Cluster in Matroska and WebM.
//!     Along the way it reads the Segment's TimestampScale and Duration,
//!     the first audio track,
//!     and the optional Cues or SeekHead location without seeking out of held data.
//! Why:
//!     Playback and the held-file probe both need the first Cluster and the selected audio track,
//!     and a file whose tracks follow its first Cluster or has no Cluster cannot be played here.
//!     Rust adaptation of FFmpeg n9.1 `matroska_read_header` and `matroska_parse_tracks`
//!     in `libavformat/matroskadec.c`,
//!     copyright 2003 to 2008 The FFmpeg Project,
//!     LGPL 2.1 or later.
//!     Element IDs are from `libavformat/matroska.h` and RFC 9559 section 5.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function movingPictureDuration(source: ReadSeek): number | undefined;
//! export function layout(input: Input): Layout;
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` supplies `io::Result` and `io::Error`,
///     while `Read` and `Seek` are the caller's source traits.
/// Why:
///     Header reads use the same bounded cursor and error type as every later packet read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the layout reader throws an Error.
/// ```
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
///     `super::elements` supplies `Element` (an identifier and optional end byte),
///     `Input` (the checked EBML cursor),
///     `invalid` (a malformed element error) and `unsupported` (a valid feature another reader can handle).
/// Why:
///     Every layout field is a bounded EBML element,
///     and an unsupported document type or ordering returns `Unsupported` so the player can fall back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Element, Input, invalid, unsupported } from './matroska_elements.ts';
/// ```
use super::elements::{
    Element,
    Input,
    invalid,
    unsupported,
};
/// What:
///     `super::tracks` supplies `Track` (the selected track record) and `first_audio`,
///     which scans Tracks entries and reports whether moving video exists.
/// Why:
///     Selecting the first audio track and recording video presence both happen while reading the header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Track, firstAudio } from './matroska_tracks.ts';
/// ```
use super::tracks::{
    Track,
    first_audio,
};
/// What:
///     `super` supplies the parent constants `CUES` and `SEEK_HEAD`,
///     and the `cues` module whose `location` reads a SeekHead for the cues offset.
/// Why:
///     The layout records where cues live without reading them until a seek asks for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CUES, SEEK_HEAD } from './matroska.ts';
/// import * as cues from './matroska_cues.ts';
/// ```
use super::{
    CUES,
    SEEK_HEAD,
    cues,
};

/// What:
///     `EBML` is the EBML identifier `0x1A45DFA3` at the start of every EBML document.
/// Why:
///     A file must begin with this header before the reader looks for a Matroska document type or Segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EBML = 0x1a45dfa3;
/// ```
const EBML: u32 = 0x1a45_dfa3;
/// What:
///     `DOC_TYPE` is the EBML identifier `0x4282` of the document type string inside the header.
/// Why:
///     The reader accepts only the `matroska` and `webm` document types and declines other EBML files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOC_TYPE = 0x4282;
/// ```
const DOC_TYPE: u32 = 0x4282;
/// What:
///     `SEGMENT` is the EBML identifier `0x18538067` of the outer movie or recording element.
/// Why:
///     The segment contains the info,
///     tracks and clusters,
///     and its end bounds every top-level child read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEGMENT = 0x18538067;
/// ```
const SEGMENT: u32 = 0x1853_8067;
/// What:
///     `INFO` is the EBML identifier `0x1549A966` of Segment metadata,
///     including TimestampScale and Duration.
/// Why:
///     The timestamp scale converts every segment tick to nanoseconds,
///     and the declared duration gives an estimate before EOF.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INFO = 0x1549a966;
/// ```
pub(super) const INFO: u32 = 0x1549_a966;
/// What:
///     `TIMESTAMP_SCALE` is the EBML identifier `0x2AD7B1` of the nanoseconds per segment tick field.
/// Why:
///     Its value converts segment timestamps to output frames and defaults to one millisecond.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TIMESTAMP_SCALE = 0x2ad7b1;
/// ```
const TIMESTAMP_SCALE: u32 = 0x2a_d7_b1;
/// What:
///     `DURATION` is the EBML identifier `0x4489` of the floating-point Segment duration in Segment Ticks.
/// Why:
///     The duration supplies an opening estimate for a complete file before decoding reaches the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DURATION = 0x4489;
/// ```
const DURATION: u32 = 0x4489;
/// What:
///     `TRACKS` is the EBML identifier `0x1654AE6B` of the element holding all TrackEntry children in file order.
/// Why:
///     The first audio TrackEntry is chosen there,
///     and a second Tracks element in one segment is declined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACKS = 0x1654ae6b;
/// ```
pub(super) const TRACKS: u32 = 0x1654_ae6b;
/// What:
///     `CLUSTER` is the EBML identifier `0x1F43B675` of one group of timestamped blocks in a segment.
/// Why:
///     The reader stops header parsing at the first Cluster and opens packets from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLUSTER = 0x1f43b675;
/// ```
pub(super) const CLUSTER: u32 = 0x1f43_b675;

/// What:
///     `Layout` holds the positions and timing facts found before the first Cluster.
///     `segment` is the body start used by SeekHead and Cues offsets,
///     `cues` is an optional unread Cues location,
///     `declared_frames` is the optional duration estimate in output frames,
///     `video` says whether moving video shares the file,
///     `end` is the optional segment end,
///     `cluster` is the first Cluster element,
///     `scale` is nanoseconds per tick and `track` is the selected audio track.
/// Why:
///     Opening builds the reader,
///     clock and seek index from these values,
///     so one struct carries everything the first Cluster needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Layout = {
///   segment: bigint; cues?: bigint; declaredFrames?: bigint; video: boolean;
///   end?: bigint; cluster: Element; scale: bigint; track: Track;
/// };
/// ```
pub(super) struct Layout {
    /// Offset relative to which positions in SeekHead and Cues are stored.
    /// `u64` holds file offsets;
    /// its siblings `usize` vary by platform and `u32` caps files at 4 GiB.
    pub(super) segment: u64,
    /// Absolute offset of the Cues element,
    /// left unread until explicit seeking.
    /// `Option<u64>` is `bigint | undefined`;
    /// its sibling `u64` with zero would make offset zero ambiguous.
    pub(super) cues: Option<u64>,
    /// Estimated container end in output frames before correcting for encoder delay and offset.
    /// `Option<u64>` distinguishes a missing Duration from a zero-length file;
    /// `u64` matches frame counts.
    pub(super) declared_frames: Option<u64>,
    /// Moving video shares the file with this audio track.
    pub(super) video: bool,
    /// Absolute segment end if supplied;
    /// `None` means the segment is open-ended.
    pub(super) end: Option<u64>,
    /// First Cluster,
    /// whose children have not been read yet.
    /// `Element` is the small copied record of its identifier and optional end.
    pub(super) cluster: Element,
    /// Nanoseconds per segment tick;
    /// `u64` holds values above one millisecond;
    /// `u32` would truncate.
    pub(super) scale: u64,
    /// The first audio track in document order.
    pub(super) track: Track,
}

/// What:
///     `document` verifies the EBML DocType before looking for Matroska elements.
///     It walks the header's children and accepts only the four-byte `webm` or eight-byte `matroska` value.
/// Why:
///     Other EBML documents can share the header structure but not the Matroska element IDs,
///     so the player should try another reader instead of misreading their bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function document(input: Input, end: bigint): void {
///   let supported = false;
///   for (const element of children(input, end)) {
///     if (element.id === DOC_TYPE) supported = value === 'webm' || value === 'matroska';
///   }
///   if (!supported) throw unsupported('Expected a Matroska or WebM document');
/// }
/// ```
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

/// What:
///     `DEFAULT_SCALE` is the default TimestampScale under RFC 9559 section 5.1.2.9,
///     one million nanoseconds (1 ms).
///     `u64` matches the scale field and the tick conversion arithmetic;
///     `u32` would also fit one million
///     but cannot hold legal larger segment scales.
/// Why:
///     A Segment that omits TimestampScale uses this millisecond unit for every timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_SCALE = 1_000_000n;
/// ```
const DEFAULT_SCALE: u64 = 1_000_000;

/// What:
///     `read_scale` reads the TimestampScale and optional Duration from an Info element.
///     It returns the scale in nanoseconds per tick and the optional Duration in Segment Ticks.
///     Skip titles,
///     muxer names and other metadata without allocating them.
/// Why:
///     Only these two fields affect timing and the opening duration estimate,
///     so other Info children are skipped by their declared extent instead of buffered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readScale(input: Input, end: bigint): [bigint, number | undefined] {
///   let scale = DEFAULT_SCALE; let duration: number | undefined;
///   // walk Info children: 0x2ad7b1 sets scale (zero rejected), 0x4489 reads f32 or f64 duration
/// }
/// ```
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
            // Duration is a float stored either in 4 bytes (f32) or 8 bytes (f64).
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

/// What:
///     `find_segment` validates the EBML header and returns the Segment element after any top-level boxes before it.
/// Why:
///     Playback and the held-file probe must both reject a non-Matroska EBML document
///     before trusting any Matroska element IDs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findSegment(input: Input): Element {
///   // require an EBML header with a valid DocType, then scan top-level elements until SEGMENT
/// }
/// ```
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

/// What:
///     `moving_picture_duration` reads just the declared duration and track types needed by a held-file probe.
///     It returns the positive duration in seconds only when the file has both audio and moving video.
/// Why:
///     Only a file containing both audio and moving video can require a reduced read-ahead window,
///     and the probe must not decode packets or allocate for titles to answer that question.
///     No positive duration,
///     no audio or only static artwork leaves the full window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function movingPictureDuration(source: ReadSeek): number | undefined {
///   // open input, find segment, scan Info/Tracks/Cluster until video && duration known
/// }
/// ```
pub fn moving_picture_duration(source: &mut (impl Read + Seek)) -> io::Result<Option<f64>> {
    let mut input = Input::open(source)?;
    let segment = find_segment(&mut input)?;
    let mut seconds = None;
    let mut video = false;
    while let Some(element) = input.next_segment_child(segment.end)? {
        match element.id {
            INFO => {
                let (scale, duration) = read_scale(&mut input, element.limit()?)?;
                // Convert ticks to seconds only when the value is finite and positive.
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
            // No Cluster means no audio arrives in this probe, so stop before it.
            CLUSTER => break,
            _ => input.skip(element.limit()?)?,
        }
        if video && seconds.is_some() {
            return Ok(seconds);
        }
    }
    return Ok(None);
}

/// What:
///     `layout` reads only as far as the opening Cluster and returns the header facts the reader needs.
///     It remembers the Cues location without seeking out of the player's held data.
/// Why:
///     Opening a progressive file must not read the cues at the end,
///     and both Info and Tracks may arrive in either order before the first Cluster.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layout(input: Input): Layout {
///   // find segment, walk children until CLUSTER: Info scale/duration, SeekHead cues, first Tracks, Cues
/// }
/// ```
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
                // SeekHead positions are relative to the start of the Segment body.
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
                        // Reject a NaN, negative or overflowing estimate before narrowing to u64.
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
            // Unknown top-level children are skipped by their declared extent.
            _ => input.skip(element.limit()?)?,
        }
    }
    return Err(io::Error::new(
        io::ErrorKind::UnexpectedEof,
        "Matroska Segment has no Cluster",
    ));
}
