// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read one selected audio block or block group,
//!     skipping other tracks by offset.
//!     A SimpleBlock (`0xA3`) or a BlockGroup (`0xA0`) holds the track number,
//!     signed timestamp,
//!     flags,
//!     optional lacing and compressed payload;
//!     a BlockGroup can add DiscardPadding and CodecState.
//! Why:
//!     Matroska interleaves audio,
//!     video and subtitle blocks in clusters,
//!     so the reader must identify the selected track from a short prefix before allocating any payload.
//!     Based on FFmpeg n9.1 `libavformat/matroskadec.c` `matroska_parse_block`,
//!     copyright 2003 to 2008 The FFmpeg Project,
//!     LGPL 2.1 or later.
//!     The block parser owns the RFC 9559 lacing rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Audio = { relative: number; padding: bigint };
//! export function audio(input: Input, selected: Track, end: bigint, kind: number, packets: Packet[], inspect: boolean): Audio | undefined;
//! ```

/// What:
///     `std::collections::VecDeque` is Rust's double-ended queue backed by a growable ring buffer.
///     Its siblings `Vec<T>` store a contiguous list that cannot pop from the front cheaply,
///     and `&[T]` only borrows existing elements.
/// Why:
///     A block's packets are queued in decode order and consumed from the front,
///     including packets fully trimmed to zero,
///     so popping the first packet must not shift the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: an array with shift() and unshift(),
/// // or a small ring-buffer queue class.
/// const packets: Packet[] = [];
/// ```
use std::collections::VecDeque;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` supplies `io::Result` and `io::Error`,
///     while `Read` and `Seek` are the caller's source traits.
/// Why:
///     Reading a block header can fail on a truncated file,
///     and the same error type lets the segment reader stop cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the block reader throws an Error.
/// ```
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
///     `super::elements` supplies `Input` (the checked EBML cursor),
///     `invalid` (a malformed block error) and `unsupported` (a valid feature another reader can handle).
/// Why:
///     Block headers and BlockGroup children are EBML elements,
///     and the cursor verifies every child boundary before a read.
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
///     `super::tracks::Track` is the selected audio track's number,
///     codec and delay.
/// Why:
///     A block's track number selects it,
///     and its codec supplies the packet limit and frame count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Track } from './matroska_tracks.ts';
/// ```
use super::tracks::Track;
/// What:
///     `crate::matroska_block` is the crate's laced-block parser:
///     `parse_block` splits a laced block into frames and `read_vint` reads an EBML variable integer.
/// Why:
///     Reuse the existing block parser for every supported lacing mode
///     and the same variable-integer width rules in the fast paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseBlock, readVint } from '../matroska_block.ts';
/// ```
use crate::matroska_block::{
    parse_block,
    read_vint,
};
/// What:
///     `crate::ogg::Packet` is the shared compressed-packet record with bytes,
///     frame count,
///     start frame and both trim counts.
/// Why:
///     The container uses the same compressed-packet fields as Ogg,
///     so one packet type flows to every decoder and player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Packet } from '../ogg.ts';
/// ```
use crate::ogg::Packet;
/// What:
///     `oxideav_opus::MAX_AUDIO_PACKET_BYTES_PER_STREAM` is the maximum compressed Opus packet size.
/// Why:
///     Keep the aggregate laced-block budget bounded by the existing Opus limit,
///     so one block cannot demand unbounded memory before its payload is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_AUDIO_PACKET_BYTES_PER_STREAM } from 'oxideav-opus';
/// ```
use oxideav_opus::MAX_AUDIO_PACKET_BYTES_PER_STREAM;

/// What:
///     `BLOCK_GROUP` is the EBML identifier `0xA0` of a BlockGroup,
///     a block wrapped with optional timing information such as DiscardPadding.
/// Why:
///     RFC 9559 section 5.1.3.5 allows DiscardPadding and CodecState only inside a BlockGroup,
///     so the reader must distinguish it from a bare SimpleBlock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLOCK_GROUP = 0xa0;
/// ```
pub(super) const BLOCK_GROUP: u32 = 0xa0;
/// What:
///     `SIMPLE_BLOCK` is the EBML identifier `0xA3` of a block not needing a separate group.
/// Why:
///     Most audio blocks are SimpleBlocks,
///     whose payload starts immediately after the header and lacing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIMPLE_BLOCK = 0xa3;
/// ```
pub(super) const SIMPLE_BLOCK: u32 = 0xa3;
/// What:
///     `BLOCK` is the EBML identifier `0xA1` of the compressed media child inside a BlockGroup.
/// Why:
///     A BlockGroup holds one Block child plus optional padding or codec-state children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLOCK = 0xa1;
/// ```
const BLOCK: u32 = 0xa1;
/// What:
///     `DISCARD_PADDING` is the EBML identifier `0x75A2` of signed nanoseconds to remove from a block's ends.
/// Why:
///     Opus and other encoders can pad the last block,
///     and the block clock must trim those frames before the player plays them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DISCARD_PADDING = 0x75a2;
/// ```
const DISCARD_PADDING: u32 = 0x75a2;
/// What:
///     `CODEC_STATE` is the EBML identifier `0xA4` of a new codec initialization record in a BlockGroup.
/// Why:
///     A new codec initialization record would require reconfiguring the decoder,
///     which this reader declines as `Unsupported`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODEC_STATE = 0xa4;
/// ```
const CODEC_STATE: u32 = 0xa4;
/// What:
///     `LACING` holds the two lacing bits in a SimpleBlock or Block flags byte (`0b0000_0110`).
///     `u8` matches the one-byte flags field;
///     its siblings `u32` and `u16` would need masking to stay a byte flag.
/// Why:
///     Reading the flag bits directly from the prefix tells the reader whether the block has one packet or several.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LACING = 0b0000_0110;
/// ```
pub(super) const LACING: u8 = 0b0000_0110;
/// What:
///     `PREFIX` is the largest header prefix read to choose a track:
///     one track-number variable integer,
///     a two-byte signed timestamp,
///     flags and a lace count.
///     `usize` matches the stack array length and slice indexing;
///     `u32` or `u64` would need casts at every slice operation.
/// Why:
///     An unselected track can skip its whole payload,
///     so only this many bytes are read before deciding whether the block belongs to the selected track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREFIX = 8 + 2 + 2;
/// ```
const PREFIX: usize = size_of::<u64>() + size_of::<i16>() + 2;

/// What:
///     `Audio` carries one block's timing data separately from the reusable packet queue.
///     `relative` is the signed offset from the Cluster timestamp and `padding` is DiscardPadding in nanoseconds.
/// Why:
///     DiscardPadding may follow the block inside a BlockGroup,
///     so the block's packets stay in the queue until the group ends and its padding is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Audio = { relative: number; padding: bigint };
/// ```
pub(super) struct Audio {
    /// Offset from the enclosing Cluster timestamp,
    /// in segment ticks.
    /// `i16` matches Matroska's two-byte signed relative block timestamp;
    /// its siblings `i32` and `i64` are wider than the format field.
    pub(super) relative: i16,
    /// Signed nanoseconds of padding associated with this block.
    /// `i64` holds Matroska's signed DiscardPadding;
    /// `u64` cannot express a negative value that trims the block start.
    pub(super) padding: i64,
}

/// What:
///     `max_bytes` computes the largest byte length a block could legitimately have,
///     using its number of laces and the codec's packet limit before any payload allocation.
///     `prefix` borrows the bytes already read,
///     and `width` is the track-number variable-integer width.
///     It returns that upper bound as a `usize`,
///     the slice-index type matching byte counts;
///     `u64` would need casts and `u32` could overflow the product on a large block.
/// Why:
///     Bound memory by the number of laces and the codec limit before allocating any payload,
///     so a corrupt block length cannot make the reader allocate unbounded memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maxBytes(prefix: Uint8Array, width: number): number {
///   const flagsAt = width + 2;
///   const flags = prefix.at(flagsAt) ?? throwError('Matroska block has no flags');
///   const extra = (flags & LACING) === 0 ? 0 : (prefix.at(flagsAt + 1) ?? throwError('Matroska block has no lace count'));
///   const sizeBytes = Math.max(MAX_AUDIO_PACKET_BYTES_PER_STREAM / 255 + 1, 8);
///   return PREFIX + (extra + 1) * MAX_AUDIO_PACKET_BYTES_PER_STREAM + extra * sizeBytes;
/// }
/// ```
fn max_bytes(
    prefix: &[u8],
    width: usize,
) -> io::Result<usize> {
    let flags_at = width + size_of::<i16>();
    let Some(flags) = prefix.get(flags_at) else {
        return Err(invalid("Matroska block has no flags"));
    };
    // A lacing flag means a count byte follows the flags; its two bits measure `extra` laces.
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
    // The `+ 1` counts the single packet when there are no laces; each extra lace adds length bytes.
    return Ok(PREFIX + (extra + 1) * MAX_AUDIO_PACKET_BYTES_PER_STREAM + extra * size_bytes);
}

/// What:
///     `read_block` reads one Block,
///     either a SimpleBlock body or a Block inside a BlockGroup.
///     It returns `Ok(None)` when the block belongs to another track and skips it.
///     `input` is the EBML cursor,
///     `end` the block element's end,
///     `selected` the chosen audio track,
///     `packets` the queue to fill and `inspect` says whether a seek may skip payload bytes after counting headers.
/// Why:
///     Read only a fixed prefix on unselected tracks,
///     particularly when skipping video,
///     and keep one bounded block in memory only for the selected audio track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBlock(input: Input, end: bigint, selected: Track, packets: Packet[], inspect: boolean): Audio | undefined {
///   // read prefix, choose selected track, check bounds, then handle PCM/laced/single packet paths
/// }
/// ```
fn read_block(
    input: &mut Input<impl Read + Seek>,
    end: u64,
    selected: &Track,
    packets: &mut VecDeque<Packet>,
    inspect: bool,
) -> io::Result<Option<Audio>> {
    let length = end - input.at;
    let mut bytes = [0; PREFIX];
    // Borrow only the bytes available up to the block end for the fixed prefix read.
    let prefix = &mut bytes[..length.min(PREFIX as u64) as usize];
    input.fill(prefix, Some(end))?;
    // `&mut &prefix[..]` gives the variable-integer reader a movable borrowed cursor.
    let (number, width) = read_vint(&mut &prefix[..])?;
    if number == 0 {
        return Err(invalid("Matroska block has no track number"));
    }
    if number != selected.number {
        // Unselected track: skip its payload without allocating it.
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
    /// What:
    ///     `FIXED` is the lacing-mode value `0x04` for fixed-size laces (RFC 9559 section 10.3.4).
    ///     `u8` matches the two lacing bits in the flags byte;
    ///     its sibling `u32` would need masking.
    /// Why:
    ///     Fixed laces divide the remaining payload equally,
    ///     so a seek can count PCM frames from the header alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const FIXED = 0x04;
    /// ```
    const FIXED: u8 = 0x04;
    // RFC 9559 section 10.3.4. Fixed lace sizes divide the remaining bytes equally.
    // No PCM byte affects the frame count, so a seek only needs these headers.
    if inspect
        && let super::codec::Codec::Pcm(pcm) = &selected.codec
        && matches!(lacing, 0 | FIXED)
    {
        let fixed = lacing == FIXED;
        // A lace count byte stores one less than the number of laces.
        let count = if fixed {
            usize::from(prefix[header]) + 1
        } else {
            1
        };
        // Fixed lacing has one count byte after the header; no lacing has none.
        let sample_bytes = length as usize - header - usize::from(fixed);
        if (fixed && count == 1)
            || !sample_bytes.is_multiple_of(count)
            || sample_bytes / count > limit
        {
            return Err(invalid("invalid Matroska PCM lace sizes"));
        }
        let decoded_frames = pcm.frames(sample_bytes / count)?;
        input.skip(end)?;
        for _ in 0..count {
            // Each PCM lace gets an empty placeholder with the shared frame count.
            packets.push_back(Packet {
                data: Vec::new(),
                decoded_frames,
                start_frame: 0,
                trim_start: 0,
                trim_end: 0,
            });
        }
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
        // One payload buffer holds the compressed packet after the already-read prefix.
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
    // Laced block: read the whole bounded block and let the shared lacing parser split it.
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

/// What:
///     `audio` accepts either a SimpleBlock or a BlockGroup and produces the same validated packet sequence.
///     `kind` is the element identifier already read,
///     and `end` is its byte limit.
/// Why:
///     A BlockGroup may carry DiscardPadding after its Block,
///     so this function reads all children before attaching the padding or rejecting a codec change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function audio(input: Input, selected: Track, end: bigint, kind: number, packets: Packet[], inspect: boolean): Audio | undefined {
///   if (kind === SIMPLE_BLOCK) return readBlock(...);
///   // walk BlockGroup children: Block, DiscardPadding, CodecState
/// }
/// ```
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
                // `integer(limit, true)` reads a signed EBML integer and widens it to i64 nanoseconds.
                padding = Some(input.integer(limit, true)? as i64);
            }
            CODEC_STATE => new_state = true,
            // Unknown BlockGroup children are skipped by their declared extent.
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
        // `unwrap_or(0)` leaves a group without DiscardPadding untrimmed.
        block.padding = padding.unwrap_or(0);
    }
    return Ok(group);
}
