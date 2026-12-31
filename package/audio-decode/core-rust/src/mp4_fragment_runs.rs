//! ISO/IEC 14496-12 track fragment header (tfhd) and track run (trun).
//! Compare FFmpeg n9.1 libavformat/mov.c mov_read_tfhd and mov_read_trun.
//! The base for an implicit offset follows the previous track fragment.
//! A later trun without a data offset starts where the previous run finished.

use super::{
    PendingFragment,
    TrackDefaults,
};
use crate::mp4::{
    boxes::{
        field,
        word,
    },
    invalid,
    unsupported,
};
use std::io;

// ISO/IEC 14496-12 section 8.8.7, Track Fragment Header Box.
const BASE: u32 = 0x000001;
const DESCRIPTION: u32 = 0x000002;
const DURATION: u32 = 0x000008;
const SIZE: u32 = 0x000010;
const FLAGS: u32 = 0x000020;
const EMPTY: u32 = 0x010000;
const MOOF: u32 = 0x020000;
// ISO/IEC 14496-12 section 8.8.8, Track Fragment Run Box.
const DATA_OFFSET: u32 = 0x000001;
const FIRST_FLAGS: u32 = 0x000004;
const DURATION_ROW: u32 = 0x000100;
const SIZE_ROW: u32 = 0x000200;
const FLAGS_ROW: u32 = 0x000400;
const COMPOSITION: u32 = 0x000800;
const ROW: u32 = DURATION_ROW | SIZE_ROW | FLAGS_ROW | COMPOSITION;
const VERSION_ONE: u32 = 1 << 24;

fn take(bytes: &mut &[u8]) -> io::Result<u32> {
    let value = word(bytes, 0)?;
    *bytes = &bytes[size_of::<u32>()..];
    return Ok(value);
}

/// The next implicit offset is local to one track fragment.
/// Decode times and byte locations are retained for the selected track only.
pub(super) struct TrackFragment {
    base_offset: u64,
    pub(super) next_offset: u64,
    default_duration: u32,
    default_size: u32,
    empty_samples: bool,
    selected: bool,
}

/// A run with no explicit size field can represent billions of packets.
/// Its index uses one fixed width and never allocates per packet.
pub(super) struct TrackRun {
    pub(super) first_packet: u32,
    pub(super) start_offset: u64,
    pub(super) end_offset: u64,
    fixed_size: u32,
    variable_offsets: Vec<u64>,
}

impl TrackRun {
    pub(super) fn packet_range(
        &self,
        number: u32,
    ) -> (u64, usize) {
        let relative = number - self.first_packet;
        if self.variable_offsets.is_empty() {
            return (
                self.start_offset + u64::from(relative) * u64::from(self.fixed_size),
                self.fixed_size as usize,
            );
        }
        let index = relative as usize;
        let before = self.variable_offsets[index];
        return (
            self.start_offset + before,
            (self.variable_offsets[index + 1] - before) as usize,
        );
    }
}

impl TrackFragment {
    /// Explicit base offsets are relative to the beginning of the input file.
    pub(super) fn parse(
        head: &[u8],
        defaults: &TrackDefaults,
        selected: bool,
        origin: u64,
        moof: u64,
        implicit: u64,
    ) -> io::Result<Self> {
        let flags = word(head, 0)?;
        if flags & !(BASE | DESCRIPTION | DURATION | SIZE | FLAGS | EMPTY | MOOF) != 0 {
            return Err(unsupported("unknown MP4 fragment header flags"));
        }
        let Some(mut fields) = head.get(8..) else {
            return Err(invalid("short MP4 fragment header"));
        };
        let base_offset = if flags & BASE != 0 {
            let value = u64::from_be_bytes(field(fields, 0)?);
            fields = &fields[size_of::<u64>()..];
            let Some(next) = origin.checked_add(value) else {
                return Err(invalid("MP4 fragment base overflow"));
            };
            next
        } else if flags & MOOF != 0 {
            moof
        } else {
            implicit
        };
        let description = if flags & DESCRIPTION == 0 {
            defaults.description
        } else {
            take(&mut fields)?
        };
        let duration = if flags & DURATION == 0 {
            defaults.duration
        } else {
            take(&mut fields)?
        };
        let size = if flags & SIZE == 0 {
            defaults.size
        } else {
            take(&mut fields)?
        };
        if flags & FLAGS != 0 {
            take(&mut fields)?;
        }
        if !fields.is_empty() || (selected && description != 1) {
            return Err(unsupported("unexpected MP4 fragment description"));
        }
        return Ok(Self {
            base_offset,
            next_offset: base_offset,
            default_duration: duration,
            default_size: size,
            empty_samples: flags & EMPTY != 0,
            selected,
        });
    }

    /// What:
    /// Check every encoded row before allocating offset or timing tables.
    /// Why:
    /// A count with no explicit rows can legitimately be very large.
    /// It takes constant work.
    /// A count with rows must fit exactly inside trun.
    /// In TypeScript,
    /// `if (count * rowBytes !== rest.length) throw badRun()`.
    pub(super) fn add_run(
        &mut self,
        mut body: &[u8],
        pending: &mut PendingFragment,
        packet_limit: usize,
    ) -> io::Result<()> {
        let flags = take(&mut body)?;
        let count = take(&mut body)?;
        if flags & !(VERSION_ONE | DATA_OFFSET | FIRST_FLAGS | ROW) != 0
            || flags & FIRST_FLAGS != 0 && flags & FLAGS_ROW != 0
            || self.empty_samples && count > 0
        {
            return Err(unsupported("unsupported MP4 track run flags"));
        }
        let start = if flags & DATA_OFFSET != 0 {
            let relative = i64::from(take(&mut body)? as i32);
            let Some(start) = self.base_offset.checked_add_signed(relative) else {
                return Err(invalid("MP4 fragment offset overflow"));
            };
            start
        } else {
            self.next_offset
        };
        if flags & FIRST_FLAGS != 0 {
            take(&mut body)?;
        }
        let width = (flags & ROW).count_ones() as usize * size_of::<u32>();
        if (count as usize).checked_mul(width) != Some(body.len()) {
            return Err(invalid("MP4 fragment count does not fit its table"));
        }
        if count == 0 {
            self.next_offset = start;
            return Ok(());
        }
        let variable = flags & SIZE_ROW != 0;
        let mut offsets = Vec::new();
        let mut largest = if variable { 0 } else { self.default_size };
        let mut bytes = u64::from(largest) * u64::from(count);
        if !variable && largest == 0 {
            return Err(invalid("missing MP4 fragment sample size"));
        }
        if self.selected && variable {
            offsets
                .try_reserve_exact(count as usize + 1)
                .map_err(io::Error::other)?;
            offsets.push(0);
        }
        if self.selected && flags & DURATION_ROW == 0 {
            pending.add_timing(count, self.default_duration)?;
        }
        if width > 0 {
            for row in body.chunks_exact(width) {
                let mut at = 0;
                if flags & DURATION_ROW != 0 {
                    if self.selected {
                        pending.add_timing(1, word(row, at)?)?;
                    }
                    at += size_of::<u32>();
                }
                if variable {
                    let size = word(row, at)?;
                    if size == 0 {
                        return Err(invalid("empty MP4 fragment sample"));
                    }
                    largest = largest.max(size);
                    bytes += u64::from(size);
                    if self.selected {
                        offsets.push(bytes);
                    }
                }
                if self.selected
                    && flags & COMPOSITION != 0
                    && word(row, width - size_of::<u32>())? != 0
                {
                    return Err(unsupported("nonzero MP4 audio composition offset"));
                }
            }
        }
        let Some(next) = start.checked_add(bytes) else {
            return Err(invalid("MP4 fragment data overflow"));
        };
        self.next_offset = next;
        if self.selected {
            if largest as usize > packet_limit {
                return Err(unsupported("oversized MP4 fragment packet"));
            }
            if let Some(last) = pending.packet_runs.last()
                && last.end_offset > start
            {
                return Err(invalid("overlapping MP4 audio runs"));
            }
            pending.largest_packet = pending.largest_packet.max(largest as usize);
            pending
                .packet_runs
                .try_reserve(1)
                .map_err(io::Error::other)?;
            pending.packet_runs.push(TrackRun {
                first_packet: pending.next_packet,
                start_offset: start,
                end_offset: self.next_offset,
                fixed_size: self.default_size,
                variable_offsets: offsets,
            });
            let Some(number) = pending.next_packet.checked_add(count) else {
                return Err(invalid("too many MP4 fragment samples"));
            };
            pending.next_packet = number;
        }
        return Ok(());
    }
}
