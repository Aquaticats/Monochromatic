// SPDX-License-Identifier: LGPL-3.0-or-later
//! Read one selected audio block or block group,
//! skipping other tracks by offset.
//! Based on FFmpeg n9.1 libavformat/matroskadec.c matroska_parse_block,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.
//! The block parser owns the RFC 9559 lacing rules.

/// Queue a block's packets in decode order,
/// including packets trimmed to zero.
use std::collections::VecDeque;
/// Receive bytes from the same seekable source as the segment reader.
use std::io::{
    self,
    Read,
    Seek,
};

/// The EBML cursor tracks absolute positions and verifies child boundaries.
use super::elements::{
    Input,
    invalid,
    unsupported,
};
use super::tracks::Track;
/// Reuse the existing block parser for every supported lacing mode.
use crate::matroska_block::{
    parse_block,
    read_vint,
};
/// The container uses the same compressed-packet fields as Ogg.
use crate::ogg::Packet;
/// Keep the aggregate laced-block budget bounded by the existing Opus limit.
use oxideav_opus::MAX_AUDIO_PACKET_BYTES_PER_STREAM;

/// RFC 9559 section 5.1.3.5 encloses a Block with its optional timing information.
pub(super) const BLOCK_GROUP: u32 = 0xa0;
/// A block not needing a separate group.
pub(super) const SIMPLE_BLOCK: u32 = 0xa3;
/// Compressed media in a BlockGroup.
const BLOCK: u32 = 0xa1;
/// Signed nanoseconds to remove from the end or beginning of a block.
const DISCARD_PADDING: u32 = 0x75a2;
/// A new codec initialization record would require reconfiguring the decoder.
const CODEC_STATE: u32 = 0xa4;
/// The two lacing bits in a SimpleBlock or Block flags byte.
pub(super) const LACING: u8 = 0b0000_0110;
/// Read at most a track number,
/// signed timestamp,
/// flags and lace count to choose a track.
const PREFIX: usize = size_of::<u64>() + size_of::<i16>() + 2;

/// What:
///     Block-level timing is separate from the reusable packet queue.
/// Why:
///     DiscardPadding may follow the block,
///     so keep its packets together until the group ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Audio = { relative: number, padding: bigint };
/// ```
pub(super) struct Audio {
    /// Offset from the enclosing Cluster timestamp.
    pub(super) relative: i16,
    /// Signed nanoseconds of padding associated with this block.
    pub(super) padding: i64,
}

/// Bound memory by the number of laces and the codec limit before allocating any payload.
fn max_bytes(
    prefix: &[u8],
    width: usize,
) -> io::Result<usize> {
    let flags_at = width + size_of::<i16>();
    let Some(flags) = prefix.get(flags_at) else {
        return Err(invalid("Matroska block has no flags"));
    };
    let extra = if flags & LACING == 0 {
        0
    } else {
        let Some(count) = prefix.get(flags_at + 1) else {
            return Err(invalid("Matroska block has no lace count"));
        };
        usize::from(*count)
    };
    // Xiph stores one byte for each full 255 plus a remainder.
    // Each non-final EBML lace length uses at most eight bytes.
    let xiph = MAX_AUDIO_PACKET_BYTES_PER_STREAM / usize::from(u8::MAX) + 1;
    let size_bytes = xiph.max(size_of::<u64>());
    return Ok(PREFIX + (extra + 1) * MAX_AUDIO_PACKET_BYTES_PER_STREAM + extra * size_bytes);
}

/// Read only a fixed prefix on unselected tracks,
/// particularly when skipping video.
fn read_block(
    input: &mut Input<impl Read + Seek>,
    end: u64,
    selected: &Track,
    packets: &mut VecDeque<Packet>,
    inspect: bool,
) -> io::Result<Option<Audio>> {
    let length = end - input.at;
    let mut bytes = [0; PREFIX];
    let prefix = &mut bytes[..length.min(PREFIX as u64) as usize];
    input.fill(prefix, Some(end))?;
    let (number, width) = read_vint(&mut &prefix[..])?;
    if number == 0 {
        return Err(invalid("Matroska block has no track number"));
    }
    if number != selected.number {
        input.skip(end)?;
        return Ok(None);
    }
    let limit = selected.codec.packet_limit();
    // Keep one bounded block in memory. The laced bound also applies to formats
    // with a larger individual packet limit, including high-resolution FLAC.
    let bound = max_bytes(prefix, width as usize)?.max(limit + PREFIX);
    if length > bound as u64 {
        return Err(invalid("Matroska block exceeds the packet limit"));
    }
    // max_bytes already checked the flag position. For a single packet, read directly
    // into its result buffer instead of allocating a block and copying it back out.
    let offset = width as usize;
    let header = offset + size_of::<i16>() + 1;
    let lacing = prefix[header - 1] & LACING;
    // RFC 9559 section 10.3.4. Fixed lace sizes divide the remaining bytes equally.
    // No PCM byte affects the frame count, so a seek only needs these headers.
    const FIXED: u8 = 0x04;
    if inspect
        && let super::codec::Codec::Pcm(pcm) = &selected.codec
        && matches!(lacing, 0 | FIXED)
    {
        let fixed = lacing == FIXED;
        let count = if fixed {
            usize::from(prefix[header]) + 1
        } else {
            1
        };
        let sample_bytes = length as usize - header - usize::from(fixed);
        if (fixed && count == 1)
            || !sample_bytes.is_multiple_of(count)
            || sample_bytes / count > limit
        {
            return Err(invalid("invalid Matroska PCM lace sizes"));
        }
        let decoded_frames = pcm.frames(sample_bytes / count)?;
        input.skip(end)?;
        packets.extend((0..count).map(|_| {
            return Packet {
                data: Vec::new(),
                decoded_frames,
                start_frame: 0,
                trim_start: 0,
                trim_end: 0,
            };
        }));
        return Ok(Some(Audio {
            relative: i16::from_be_bytes([prefix[offset], prefix[offset + 1]]),
            padding: 0,
        }));
    }
    if lacing == 0 {
        let size = length as usize - header;
        if size > limit {
            return Err(invalid("Matroska packet exceeds the decoder limit"));
        }
        if inspect {
            // A short ALAC or MPEG header identifies common single-frame packets.
            // A leading ALAC metadata element or multiple MPEG frames requires the full read.
            let payload = &prefix[header..];
            let frames = match &selected.codec {
                super::codec::Codec::Alac(decoder) => decoder.packet_frames(payload).ok(),
                super::codec::Codec::Mpeg(decoder, _) => {
                    decoder.single_packet_frames(payload, size)?
                }
                _ => None,
            };
            if let Some(decoded_frames) = frames {
                input.skip(end)?;
                packets.push_back(Packet {
                    data: Vec::new(),
                    decoded_frames,
                    start_frame: 0,
                    trim_start: 0,
                    trim_end: 0,
                });
                return Ok(Some(Audio {
                    relative: i16::from_be_bytes([prefix[offset], prefix[offset + 1]]),
                    padding: 0,
                }));
            }
        }
        let mut data = vec![0; size];
        let present = prefix.len() - header;
        data[..present].copy_from_slice(&prefix[header..]);
        input.fill(&mut data[present..], Some(end))?;
        packets.push_back(selected.codec.packet(data)?);
        return Ok(Some(Audio {
            relative: i16::from_be_bytes([prefix[offset], prefix[offset + 1]]),
            padding: 0,
        }));
    }
    let mut payload = vec![0; length as usize];
    payload[..prefix.len()].copy_from_slice(prefix);
    input.fill(&mut payload[prefix.len()..], Some(end))?;
    let parsed = parse_block(&payload)?;
    packets.reserve(parsed.frames.len());
    for data in parsed.frames {
        if data.len() > limit {
            return Err(invalid("Matroska lace exceeds the packet limit"));
        }
        packets.push_back(selected.codec.packet(data.to_vec())?);
    }
    return Ok(Some(Audio {
        relative: parsed.relative_time,
        padding: 0,
    }));
}

/// Accept SimpleBlock or BlockGroup.
/// Both produce the same validated packet sequence.
pub(super) fn audio(
    input: &mut Input<impl Read + Seek>,
    selected: &Track,
    end: u64,
    kind: u32,
    packets: &mut VecDeque<Packet>,
    inspect: bool,
) -> io::Result<Option<Audio>> {
    if kind == SIMPLE_BLOCK {
        return read_block(input, end, selected, packets, inspect);
    }
    let mut seen = false;
    let mut group = None;
    let mut padding = None;
    let mut new_state = false;
    while let Some(child) = input.next(Some(end))? {
        let limit = child.limit()?;
        match child.id {
            BLOCK => {
                if seen {
                    return Err(invalid("Matroska BlockGroup has more than one Block"));
                }
                group = read_block(input, limit, selected, packets, inspect)?;
                seen = true;
            }
            DISCARD_PADDING => {
                if padding.is_some() {
                    return Err(invalid("Matroska BlockGroup repeats DiscardPadding"));
                }
                padding = Some(input.integer(limit, true)? as i64);
            }
            CODEC_STATE => new_state = true,
            _ => {}
        }
        input.skip(limit)?;
    }
    if !seen {
        return Err(invalid("Matroska BlockGroup has no Block"));
    }
    if let Some(block) = &mut group {
        if new_state {
            return Err(unsupported("Changing Matroska codec state"));
        }
        block.padding = padding.unwrap_or(0);
    }
    return Ok(group);
}
