// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Count the ordinary,
//!     unlaced audio SimpleBlocks already in the read buffer.
//!     The regular reader handles every boundary,
//!     other track,
//!     lace and BlockGroup.
//!     This shortcut only reads the timestamp,
//!     trim,
//!     packet validation and lookup budget.
//! Why:
//!     A Matroska recording with a packet every 2.5 ms can have hundreds of packets in its final cluster,
//!     and a duration query should not allocate and queue all of them.
//!     Counting what the buffered block reader can see in place keeps the end-of-stream
//!     duration lookup fast without changing the playback path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function simple(bytes: Uint8Array, track: bigint): [number, Uint8Array, number] | undefined;
//! function measureBufferedBlocks(reader: Reader): void;
//! ```

/// What:
///     `super::super` names the grandparent `matroska` module;
///     the immediate parent `matroska_seek` declares this file as a child module.
///     From `matroska` this file imports `Reader` (the stream state),
///     `Packet` (one compressed packet's bytes and timing),
///     and the `packets` module's `SIMPLE_BLOCK` (element ID `0xa3`) and
///     `LACING` (the flag bits marking a laced block).
/// Why:
///     The buffered scan is a seek/duration helper,
///     and it must stamp packets through the same clock and index types as the regular reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reader, Packet } from './matroska.ts';
/// import { SIMPLE_BLOCK, LACING } from './matroska_packets.ts';
/// ```
use super::super::{
    Packet,
    Reader,
    packets::{
        LACING,
        SIMPLE_BLOCK,
    },
};
/// What:
///     `crate::matroska_block::read_vint` reads the variable-width integer Matroska uses for lengths and track numbers.
/// Why:
///     A SimpleBlock header stores its size and track number as EBML variable integers,
///     and this file must advance exactly as many bytes as the main block parser does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readVint } from '../matroska_block.ts';
/// ```
use crate::matroska_block::read_vint;
/// What:
///     `oxideav_opus::MAX_AUDIO_PACKET_BYTES_PER_STREAM` is the maximum compressed Opus packet size.
/// Why:
///     The bounded block check rejects a block whose payload exceeds it,
///     matching the limit the full block parser enforces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_AUDIO_PACKET_BYTES_PER_STREAM } from 'oxideav-opus';
/// ```
use oxideav_opus::MAX_AUDIO_PACKET_BYTES_PER_STREAM;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` supplies `io::Result` and `io::Error`,
///     `BufRead` is the trait whose `fill_buf` and `consume` expose the buffered bytes,
///     and `Read` and `Seek` are the caller's source traits.
///     `BufRead`'s siblings `Read` and `Seek` cannot see the buffer without copying.
/// Why:
///     The shortcut must inspect the bytes the source has already buffered
///     before deciding to fall back to the per-packet reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a stream reader with an internal buffer
/// // exposes its current chunk and advances by a byte count.
/// ```
use std::io::{
    self,
    BufRead,
    Read,
    Seek,
};

/// What:
///     `simple` borrows the payload only when its complete header and data are in the same slice.
///     It returns a tuple of the signed relative timestamp in cluster ticks,
///     the borrowed payload slice and the total byte length consumed from `bytes`.
///     `Option<(...)>` is `T | undefined`;
///     `None` means the regular reader must handle this block.
///     `&[u8]` borrows bytes read-only while its sibling `Vec<u8>` owns a copy.
/// Why:
///     No refill or cursor movement is safe until the parent and lookup bounds are checked,
///     so this parser only reports a block that is wholly present in the buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function simple(bytes: Uint8Array, track: bigint): [number, Uint8Array, number] | undefined {
///   if (bytes[0] !== 0xa3) return undefined;
///   const { size, width } = readVint(bytes, 1);
///   if (size === (1n << BigInt(width * 7)) - 1n) return undefined;
///   // read track number, timestamp and flags, reject lacing, return payload and consumed length
/// }
/// ```
fn simple(
    bytes: &[u8],
    track: u64,
) -> Option<(i16, &[u8], usize)> {
    // `split_first` peels the first element ID byte and advances the borrowed remainder.
    let (&id, mut rest) = bytes.split_first()?;
    if u32::from(id) != SIMPLE_BLOCK {
        return None;
    }
    // `read_vint` returns the value and how many bytes it used, or an error for a truncated integer.
    let (size, width) = read_vint(&mut rest).ok()?;
    // RFC 8794 section 6.2 reserves the all-ones value for unknown size.
    if size == (1_u64 << (width * (u8::BITS - 1))) - 1 {
        return None;
    }
    // `split_at_checked` splits the block body from the bytes after it, or returns `None` if too short.
    let (mut body, after) = rest.split_at_checked(usize::try_from(size).ok()?)?;
    let (number, _) = read_vint(&mut body).ok()?;
    // The slice pattern names the two timestamp bytes, flags and the remaining payload.
    let &[high, low, flags, ref data @ ..] = body else {
        return None;
    };
    if number != track || flags & LACING != 0 || data.len() > MAX_AUDIO_PACKET_BYTES_PER_STREAM {
        return None;
    }
    // `i16::from_be_bytes` turns the two timestamp bytes into a signed cluster-relative tick count.
    return Some((
        i16::from_be_bytes([high, low]),
        data,
        // The consumed length is everything up to the end of this block.
        bytes.len() - after.len(),
    ));
}

/// What:
///     The `impl<R: Read + Seek> Reader<R>` block adds the buffered duration scan.
/// Why:
///     It needs the reader's source buffer,
///     clock,
///     track and index together,
///     so it belongs on `Reader` beside the regular packet loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reader<R> { /* method below */ }
/// ```
impl<R: Read + Seek> Reader<R> {
    /// What:
    ///     `measure_buffered_blocks` counts complete packets without copying or queuing their compressed bytes.
    ///     It reads every plain unlaced SimpleBlock already sitting in the BufReader
    ///     and advances the cursor,
    ///     clock and index exactly as the full reader would.
    /// Why:
    ///     A recording with a packet every 2.5 ms can have hundreds in its last cluster,
    ///     so duplicating each payload would waste memory and allocations during a duration query.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// measureBufferedBlocks(): void {
    ///   const bytes = this.source.peekBuffer(limit);
    ///   while (let block = simple(bytes.subarray(consumed), track)) clock.stamp(block);
    ///   this.source.consume(consumed);
    /// }
    /// ```
    pub(in crate::matroska) fn measure_buffered_blocks(&mut self) -> io::Result<()> {
        // Without an open cluster or its Timestamp, blocks cannot be placed on the clock yet.
        let Some(cluster) = self.cluster else {
            return Ok(());
        };
        let Some(time) = cluster.time else {
            return Ok(());
        };
        // Stop at the cluster end, the segment end or end of input, whichever comes first.
        let limit = cluster.end.or(self.end).unwrap_or(u64::MAX);
        // `saturating_sub` and `min` clamp the scan to both the container end and the lookup budget.
        let available = limit
            .saturating_sub(self.input.at)
            .min(self.input.budget.unwrap_or(u64::MAX));
        if available == 0 {
            return Ok(());
        }
        // A skipped video frame can land outside the current buffer. Refill
        // at the next block, before falling back to per-packet reads.
        let buffer = self.input.source.fill_buf()?;
        // Borrow only the buffered prefix that lies inside this cluster and budget.
        let bytes = &buffer[..available.min(buffer.len() as u64) as usize];
        let mut consumed = 0;
        while let Some((relative, data, length)) = simple(&bytes[consumed..], self.track.number) {
            // `Vec::new()` allocates no storage: the duration pass discards the packet bytes.
            let mut packet = Packet {
                data: Vec::new(),
                decoded_frames: self.track.codec.frames(data)?,
                start_frame: 0,
                trim_start: 0,
                trim_end: 0,
            };
            let previous = self.clock;
            // `from_mut` turns one packet reference into a one-element mutable slice for `stamp`.
            self.clock
                .stamp(time, relative, 0, std::slice::from_mut(&mut packet))?;
            self.index.record(
                packet.start_frame,
                self.input.at + consumed as u64,
                cluster,
                previous,
            );
            consumed += length;
        }
        // Charge the lookup budget and advance the buffer and logical cursor only for accepted bytes.
        self.input.charge(consumed as u64)?;
        self.input.source.consume(consumed);
        self.input.at += consumed as u64;
        self.input.read = self.input.read.saturating_add(consumed as u64);
        return Ok(());
    }
}
