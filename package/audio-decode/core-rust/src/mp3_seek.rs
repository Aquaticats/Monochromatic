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
/// the first decoded frame can refer to earlier compressed main data.
/// Why:
/// supply those exact bytes once without synthesizing discarded reference audio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mp3Decode, type FrameHeader, MpegVersion } from "rusty_mp3";
/// ```
use rusty_mp3::{
    Mp3Decode,
    header::{
        FrameHeader,
        MpegVersion,
    },
};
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
    BufReader,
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

/// What:
/// a bounded suffix of the main data preceding the next decoded frame.
/// Why:
/// main_data_begin counts bytes of compressed audio only.
/// Restoring this suffix
/// avoids decoding extra reference frames while preserving their exact byte alignment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reservoir = { bytes: Uint8Array };
/// ```
#[derive(Default)]
pub(super) struct Reservoir {
    /// Retain up to a full MPEG reservoir,
    /// followed by one packet when stitching the two.
    bytes: Vec<u8>,
}

impl Reservoir {
    /// Append the audio portion of a preceding packet,
    /// dropping bytes beyond pointer range.
    pub(super) fn retain(
        &mut self,
        body: &[u8],
        limit: usize,
    ) {
        let tail = &body[body.len().saturating_sub(limit)..];
        let skip = (self.bytes.len() + tail.len()).saturating_sub(limit);
        self.bytes.drain(..skip);
        self.bytes.extend_from_slice(tail);
    }

    /// What:
    /// reconstruct the very first warm-up frame using the main data it references.
    /// Why:
    /// a fresh decoder has an empty reservoir.
    /// Prepending exactly the missing bytes
    /// and clearing the pointer in a local copy leaves the Huffman input and its length
    /// identical to a sequential decode.
    /// Following packets then consume the decoder's own state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const data = concat(history.slice(-mainDataBegin), packet.main);
    /// return decoder.decode(header, { ...side, mainDataBegin: 0 }, data);
    /// ```
    pub fn decode(
        &mut self,
        decoder: &mut Mp3Decode,
        header: &FrameHeader,
        side: &[u8],
        main: &[u8],
    ) -> rusty_mp3::Result<Vec<f32>> {
        if self.bytes.is_empty() {
            return decoder.decode_frame(header, side, main);
        }
        // MPEG-1 stores nine pointer bits. MPEG-2 and 2.5 store eight.
        let mpeg1 = header.version == MpegVersion::V1;
        let distance = if mpeg1 {
            usize::from(u16::from_be_bytes([side[0], side[1]]) >> 7)
        } else {
            usize::from(side[0])
        };
        if distance == 0 || distance > self.bytes.len() {
            // Leave a genuinely truncated back-reference to the decoder's concealment logic.
            self.bytes.clear();
            return decoder.decode_frame(header, side, main);
        }
        // MPEG-1 stereo has the longest side-information section, at 32 bytes.
        let mut adjusted = [0; 32];
        adjusted[..side.len()].copy_from_slice(side);
        adjusted[0] = 0;
        if mpeg1 {
            adjusted[1] &= 0x7f;
        }
        self.bytes.drain(..self.bytes.len() - distance);
        self.bytes.extend_from_slice(main);
        let decoded = decoder.decode_frame(header, &adjusted[..side.len()], &self.bytes);
        self.bytes.clear();
        return decoded;
    }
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
        input: &mut BufReader<R>,
        frames: &mut Frames,
        wanted: u64,
        reservoir: &mut Reservoir,
        current: Option<u64>,
    ) -> io::Result<Option<u64>> {
        // Two granules rebuild the overlap and synthesis filters before presentation.
        let history = (2 * GRANULE_LINES as u64).div_ceil(frames.layout.samples);
        let before = (wanted / frames.layout.samples).saturating_sub(history);
        let earliest = before.saturating_sub(frames.layout.lookback);
        let checkpoint = usize::try_from(earliest / self.stride).unwrap_or(usize::MAX);
        let point = checkpoint.min(self.offsets.len() - 1);
        let checkpoint_number = point as u64 * self.stride;
        // A seek immediately after opening can start at the next unread packet.
        // Rewinding to packet zero would discard exactly the lookahead we need.
        let mut number = if let Some(known) = current
            && (checkpoint_number..=earliest).contains(&known)
        {
            known
        } else {
            frames.seek(input, self.offsets[point])?;
            checkpoint_number
        };
        reservoir.bytes.clear();
        while number < before {
            if number < earliest {
                self.remember(number, frames.offset);
                // Stop by the next index entry so it retains its exact byte address.
                let limit = (earliest - number).min(self.stride - number % self.stride);
                let skipped = frames.skip_buffered(input, limit)?;
                if skipped != 0 {
                    number += skipped;
                    continue;
                }
            }
            let Some(header) = frames.next(input)? else {
                // An uncounted stream can end before the requested position.
                return Ok(None);
            };
            self.remember(number, frames.offset);
            if number >= earliest {
                let main = main_start(&header);
                reservoir.retain(&frames.packet()[main..], frames.layout.reservoir);
            }
            frames.consume()?;
            number += 1;
        }
        return Ok(Some(before));
    }
}
