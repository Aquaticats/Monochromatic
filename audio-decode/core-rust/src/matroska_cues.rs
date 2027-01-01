// SPDX-License-Identifier: LGPL-3.0-or-later
//! Read the optional Matroska cue index on the first explicit seek or duration query.
//! Adapted from FFmpeg n9.1 libavformat/matroskadec.c matroska_parse_cues,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.
//! RFC 9559 sections 5.1.5 and 16 define the time and offset bases of a cue.

/// The same seekable input supplies the index and the packets it describes.
use std::io::{
    self,
    Read,
    Seek,
};

/// Resolve cue identifiers and convert segment ticks to the decoder clock.
use super::{
    CUES,
    elements::Input,
    timing::position,
};

/// SeekHead children from RFC 9559 section 5.1.1.
const SEEK: u32 = 0x4dbb;
/// Binary element identifier to which this Seek refers.
const SEEK_ID: u32 = 0x53ab;
/// Byte offset measured from the first byte of Segment data.
const SEEK_POSITION: u32 = 0x53ac;
/// A point in a Cue index.
const POINT: u32 = 0xbb;
/// Timestamp in Segment Ticks.
const TIME: u32 = 0xb3;
/// Per-track location of the referenced Block.
const POSITIONS: u32 = 0xb7;
/// Track number attached to the cue.
const TRACK: u32 = 0xf7;
/// Cluster header relative to the Segment data.
const CLUSTER_POSITION: u32 = 0xf1;
/// Optional Block header relative to the start of the Cluster data.
const RELATIVE_POSITION: u32 = 0xf0;

/// What:
///     A cue locates a cluster and may also locate a block inside it.
/// Why:
///     Video-only cues can locate the cluster,
///     but their block offsets would skip sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cue = { frame: bigint, cluster: bigint, relative?: bigint };
/// ```
#[derive(Clone, Copy)]
pub(super) struct Cue {
    /// Absolute,
    /// untrimmed sample position at the cue time.
    pub(super) frame: u64,
    /// Absolute byte offset of the referenced Cluster header.
    pub(super) cluster: u64,
    /// Optional relative offset for the selected audio track only.
    pub(super) relative: Option<u64>,
}

/// Find the index location without loading it or leaving the current SeekHead.
pub(super) fn location(
    input: &mut Input<impl Read + Seek>,
    end: u64,
) -> io::Result<Option<u64>> {
    while let Some(entry) = input.next(Some(end))? {
        let stop = entry.limit()?;
        if entry.id == SEEK {
            let mut cues = false;
            let mut offset = None;
            while let Some(child) = input.next(Some(stop))? {
                let limit = child.limit()?;
                match child.id {
                    SEEK_ID => cues = input.integer(limit, false)? == u64::from(CUES),
                    SEEK_POSITION => offset = Some(input.integer(limit, false)?),
                    _ => input.skip(limit)?,
                }
            }
            if cues {
                input.skip(end)?;
                return Ok(offset);
            }
        }
        input.skip(stop)?;
    }
    return Ok(None);
}

/// One CueTrackPositions may be useful for another track only as a Cluster location.
fn placement(
    input: &mut Input<impl Read + Seek>,
    stop: u64,
    base: u64,
    selected: u64,
) -> io::Result<Option<Cue>> {
    let mut number = 0;
    let mut at = None;
    let mut relative = None;
    while let Some(field) = input.next(Some(stop))? {
        let limit = field.limit()?;
        match field.id {
            TRACK => number = input.integer(limit, false)?,
            CLUSTER_POSITION => at = base.checked_add(input.integer(limit, false)?),
            RELATIVE_POSITION => relative = Some(input.integer(limit, false)?),
            _ => input.skip(limit)?,
        }
    }
    let Some(cluster) = at else {
        return Ok(None);
    };
    return Ok(Some(Cue {
        frame: 0,
        cluster,
        relative: if number == selected { relative } else { None },
    }));
}

/// Use a bounded table and binary lookup.
/// Unusable offsets never become seek targets.
pub(super) fn read(
    input: &mut Input<impl Read + Seek>,
    base: u64,
    segment_end: Option<u64>,
    selected: u64,
    scale: u64,
    rate: u32,
) -> io::Result<Vec<Cue>> {
    let mut table = Vec::new();
    let Some(header) = input.next(segment_end)? else {
        return Ok(table);
    };
    if header.id != CUES {
        return Ok(table);
    }
    let end = header.limit()?;
    // A larger index than this bounded probe can read is optional. Use cluster offsets instead.
    if input
        .budget
        .is_some_and(|remaining| return end - input.at > remaining)
    {
        return Ok(table);
    }
    while let Some(point) = input.next(Some(end))? {
        let limit = point.limit()?;
        if point.id != POINT {
            input.skip(limit)?;
            continue;
        }
        let mut hint = None;
        let mut when = None;
        while let Some(child) = input.next(Some(limit))? {
            let until = child.limit()?;
            match child.id {
                TIME => {
                    let ticks = input.integer(until, false)?;
                    when = u64::try_from(position(i128::from(ticks), scale, rate)?).ok();
                }
                POSITIONS => {
                    if let Some(candidate) = placement(input, until, base, selected)?
                        && (hint.is_none() || candidate.relative.is_some())
                    {
                        hint = Some(candidate);
                    }
                }
                _ => input.skip(until)?,
            }
        }
        if let (Some(frame), Some(mut cue)) = (when, hint)
            && segment_end.is_none_or(|bound| return cue.cluster < bound)
        {
            cue.frame = frame;
            table.push(cue);
        }
    }
    table.sort_unstable_by_key(|item| return item.frame);
    return Ok(table);
}
