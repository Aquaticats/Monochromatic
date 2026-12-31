// SPDX-License-Identifier: LGPL-3.0-or-later
//! Ogg Opus sample positions and end trimming under RFC 7845 section 4.
//! Adapted from FFmpeg n9.1 libavformat/oggparseopus.c,
//! copyright (c) 2012 Nicolas George,
//! LGPL-2.1-or-later.

/// A page owns every packet completed by its laces.
use super::{
    Packet,
    Page,
    invalid,
};
/// Stamp the playback queue before the first packet can be heard.
use std::{
    collections::VecDeque,
    io,
};

/// Decoded positions include pre-skip.
/// The audible clock counts kept frames only.
pub(super) struct Clock {
    pub(super) previous_granule: Option<u64>,
    pub(super) audible: u64,
    pub(super) skip: u32,
}

impl Clock {
    /// What:
    /// Assign all timestamps on one page,
    /// including any final discard.
    /// Why:
    /// RFC 7845 sections 4.4 and 4.5 distinguish cropping from end padding.
    /// On a one-page stream,
    /// a large timestamp means cropping.
    /// A small one
    /// means padding and still must include all of pre-skip.
    /// In TypeScript,
    /// `base = previous ?? max(0n, granule - duration)`.
    pub(super) fn stamp(
        &mut self,
        page: &Page,
        packets: &mut VecDeque<Packet>,
        play_through_drift: bool,
    ) -> io::Result<()> {
        if packets.is_empty() {
            if page.granule != -1 || page.last {
                return Err(invalid("Ogg page has a position or end without a packet"));
            }
            return Ok(());
        }
        let Ok(granule) = u64::try_from(page.granule) else {
            return Err(invalid("Ogg audio page has no valid sample position"));
        };
        // At most 255 completions of 5,760 frames each fit on one page.
        let mut duration: u64 = 0;
        for packet in packets.iter() {
            duration += u64::from(packet.decoded_frames);
        }
        let base = match self.previous_granule {
            Some(previous) => previous,
            None => {
                // Work backwards even on the last page when an initial offset exists.
                self.audible = granule.saturating_sub(duration);
                self.audible
            }
        };
        let Some(available) = granule.checked_sub(base) else {
            return Err(invalid("Ogg sample position moved backwards"));
        };
        // RFC 7845 section 4 requires agreement before the last page.
        // In the desktop library 37 streams drifted by one frame, and a
        // consecutive page advanced by 1,254 extra frames in another stream.
        // With valid checksums, lacing, packet sizes and sequence numbers we
        // can keep all decoded frames without guessing any missing sound.
        let retained = if available == duration || (page.last && available < duration) {
            available
        } else if play_through_drift && self.previous_granule.is_some() && available != 0 {
            duration
        } else {
            return Err(invalid(
                "Ogg sample position disagrees with packet durations",
            ));
        };
        if page.last && retained < u64::from(self.skip) {
            return Err(invalid("Ogg stream ends before Opus pre-skip is complete"));
        }
        // The reported timestamp can now differ from the output clock.
        // Check the whole page once before adding individual packet lengths.
        if self.audible.checked_add(retained).is_none() {
            return Err(invalid("Ogg Opus samples exceed the playback clock"));
        }
        let mut keep_through = retained as u32;
        for packet in packets {
            let decoded = packet.decoded_frames;
            let usable = keep_through.min(decoded);
            keep_through -= usable;
            packet.start_frame = self.audible;
            packet.trim_start = self.skip.min(usable);
            self.skip -= packet.trim_start;
            packet.trim_end = decoded - usable;
            self.audible += u64::from(usable - packet.trim_start);
        }
        // A valid end trim is relative to the preceding reported position,
        // even when that position disagrees with the number of decoded frames.
        self.previous_granule = Some(granule);
        return Ok(());
    }
}
