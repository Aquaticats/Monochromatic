// SPDX-License-Identifier: LGPL-3.0-or-later
//! Sample-accurate Layer III seeks without assuming constant frame sizes.
//! Unlike an approximate Xing percentage offset,
//! a previous frame boundary identifies
//! exactly which samples a decoder must discard after a seek.
//! Follow ISO/IEC 11172-3 Layer III main_data_begin and the prior player's accurate-seek
//! behavior.
//! Count actual main-data bytes because headers and checksums cannot supply audio.

/// What:
/// the same packet reader serves seeks and playback.
/// Why:
/// both must count skipped metadata and damaged bytes identically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Frames, mainStart } from "./mp3_frames";
/// ```
use super::frames::{
    Frames,
    main_start,
};
/// What:
/// MPEG Layer III divides a packet into granules of 576 samples per channel.
/// Why:
/// both the overlap and synthesis filter histories must be rebuilt before the target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRANULE_LINES } from "rusty_mp3/frame";
/// ```
use rusty_mp3::frame::GRANULE_LINES;
/// What:
/// the queue holds reference packets while the reader counts back-pointer bytes.
/// Why:
/// older entries fall away once newer frames can supply the entire bit reservoir.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const history: ReferenceFrame[] = [];
/// ```
use std::collections::VecDeque;
/// What:
/// borrow the same reader for sequential packet scans and absolute seeks.
/// Why:
/// an interruption must propagate to the host without opening the file again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
/// retained packet boundaries discovered by decoding or seeking.
/// Why:
/// keep about one address per second,
/// so a second distant seek need not rescan
/// the prefix and a long recording does not require an allocation for every packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Index = { stride: bigint, offsets: bigint[] };
/// ```
pub(super) struct Index {
    /// Number of MPEG packets covering one second at this sample rate,
    /// rounded up.
    stride: u64,
    /// Byte addresses for packet zero,
    /// packet stride,
    /// and subsequent multiples.
    offsets: Vec<u64>,
}

/// One prior frame with its absolute position and reservoir contribution.
struct Reference {
    /// Zero-based packet number after the optional metadata frame.
    number: u64,
    /// Start of the frame header in the source.
    offset: u64,
    /// Size of the main data without headers,
    /// checksums or side information.
    payload: usize,
}

/// Grow the sparse index only from observed frame boundaries.
impl Index {
    /// The first known audio position is immediately after any stream information frame.
    pub fn new(frames: &Frames) -> Self {
        let stride = u64::from(frames.layout.rate).div_ceil(frames.layout.samples);
        return Self {
            stride,
            offsets: vec![frames.offset],
        };
    }

    /// Preserve the first observation of each indexed frame.
    pub fn remember(
        &mut self,
        number: u64,
        offset: u64,
    ) {
        if number == self.offsets.len() as u64 * self.stride {
            self.offsets.push(offset);
        }
    }

    /// What:
    /// seek to enough earlier packets for the bit reservoir and synthesis filters.
    /// Why:
    /// starting at the exact target packet would remove information the target uses.
    /// The caller will discard samples before the exact requested sample.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const first = Math.max(0, targetPacket - filterHistory);
    /// return findReferenceFrames(first, reservoirCapacity);
    /// ```
    pub fn locate<R: Read + Seek>(
        &mut self,
        input: &mut R,
        frames: &mut Frames,
        wanted: u64,
    ) -> io::Result<Option<u64>> {
        // Two granules rebuild the hybrid overlap and the synthesis filter before presentation.
        let history = (2 * GRANULE_LINES as u64).div_ceil(frames.layout.samples);
        let before = (wanted / frames.layout.samples).saturating_sub(history);
        if before == 0 {
            frames.seek(input, self.offsets[0])?;
            return Ok(Some(0));
        }
        // Begin one index interval back. Very low bitrates can need another interval.
        let checkpoint = usize::try_from(before / self.stride)
            .unwrap_or(usize::MAX)
            .saturating_sub(1);
        let mut point = checkpoint.min(self.offsets.len() - 1);
        loop {
            frames.seek(input, self.offsets[point])?;
            let mut references = VecDeque::new();
            let mut bytes = 0;
            for number in point as u64 * self.stride..before {
                let Some(header) = frames.next(input)? else {
                    // An uncounted stream can end before the requested position.
                    return Ok(None);
                };
                self.remember(number, frames.offset);
                let payload = header.frame_size() - main_start(&header);
                references.push_back(Reference {
                    number,
                    offset: frames.offset,
                    payload,
                });
                bytes += payload;
                // Keep only the shortest suffix able to fill the bit reservoir.
                while let Some(front) = references.front() {
                    if bytes - front.payload < frames.layout.reservoir {
                        break;
                    }
                    bytes -= front.payload;
                    references.pop_front();
                }
                frames.consume()?;
            }
            if bytes < frames.layout.reservoir && point != 0 {
                point -= 1;
                continue;
            }
            if let Some(first) = references.front() {
                frames.seek(input, first.offset)?;
                return Ok(Some(first.number));
            }
            // Already at the beginning of the filter history.
            return Ok(Some(before));
        }
    }
}
