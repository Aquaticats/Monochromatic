// SPDX-License-Identifier: LGPL-3.0-or-later
//! Count the ordinary,
//! unlaced audio SimpleBlocks already in the read buffer.
//! The regular reader handles every boundary,
//! other track,
//! lace and BlockGroup.
//! The timestamp,
//! trim,
//! packet validation and lookup budget are shared.

use super::super::{
    Packet,
    Reader,
    packets::{
        LACING,
        SIMPLE_BLOCK,
    },
};
use crate::matroska_block::read_vint;
use oxideav_opus::MAX_AUDIO_PACKET_BYTES_PER_STREAM;
use std::io::{
    self,
    BufRead,
    Read,
    Seek,
};

/// What:
/// Borrow the payload only if its complete header and data are in the same slice.
/// Why:
/// No refill or cursor movement is safe until the parent and lookup bounds are checked.
/// In TypeScript,
/// `return buffered.subarray(header, end)`.
fn simple(
    bytes: &[u8],
    track: u64,
) -> Option<(i16, &[u8], usize)> {
    let (&id, mut rest) = bytes.split_first()?;
    if u32::from(id) != SIMPLE_BLOCK {
        return None;
    }
    let (size, width) = read_vint(&mut rest).ok()?;
    // RFC 8794 section 6.2 reserves the all-ones value for unknown size.
    if size == (1_u64 << (width * (u8::BITS - 1))) - 1 {
        return None;
    }
    let (mut body, after) = rest.split_at_checked(usize::try_from(size).ok()?)?;
    let (number, _) = read_vint(&mut body).ok()?;
    let &[high, low, flags, ref data @ ..] = body else {
        return None;
    };
    if number != track || flags & LACING != 0 || data.len() > MAX_AUDIO_PACKET_BYTES_PER_STREAM {
        return None;
    }
    return Some((
        i16::from_be_bytes([high, low]),
        data,
        bytes.len() - after.len(),
    ));
}

impl<R: Read + Seek> Reader<R> {
    /// What:
    /// Measure complete packets without copying or queuing their compressed bytes.
    /// Why:
    /// A recording with a packet every 2.5 ms can have hundreds in its last cluster.
    /// In TypeScript,
    /// `while (block = bufferedBlock()) clock.stamp(block)`.
    pub(in crate::matroska) fn measure_buffered_blocks(&mut self) -> io::Result<()> {
        let Some(cluster) = self.cluster else {
            return Ok(());
        };
        let Some(time) = cluster.time else {
            return Ok(());
        };
        let limit = cluster.end.or(self.end).unwrap_or(u64::MAX);
        let available = limit
            .saturating_sub(self.input.at)
            .min(self.input.budget.unwrap_or(u64::MAX));
        if available == 0 {
            return Ok(());
        }
        // A skipped video frame can land outside the current buffer. Refill
        // at the next block, before falling back to per-packet reads.
        let buffer = self.input.source.fill_buf()?;
        let bytes = &buffer[..available.min(buffer.len() as u64) as usize];
        let mut consumed = 0;
        while let Some((relative, data, length)) = simple(&bytes[consumed..], self.track.number) {
            let mut packet = Packet {
                data: Vec::new(),
                decoded_frames: self.track.codec.frames(data)?,
                start_frame: 0,
                trim_start: 0,
                trim_end: 0,
            };
            let previous = self.clock;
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
        self.input.charge(consumed as u64)?;
        self.input.source.consume(consumed);
        self.input.at += consumed as u64;
        self.input.read = self.input.read.saturating_add(consumed as u64);
        return Ok(());
    }
}
