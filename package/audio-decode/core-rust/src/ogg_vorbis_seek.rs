// SPDX-License-Identifier: LGPL-3.0-or-later
//! Restart Vorbis synthesis without decoding every earlier packet.
//! A complete preceding block is necessary and sufficient for Vorbis I overlap-add.
//! The actual target packet retains its normal timing and only the leading
//! samples before the requested frame are discarded.

use super::{
    Packet,
    Playback,
    packets,
};
use crate::ogg::{
    page::{
        Page,
        invalid,
    },
    page_seek::Search,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// If the first packet crosses into this page it cannot prime synthesis on
/// its own.
/// Require at least one other completed packet on that page.
fn restartable(page: &Page) -> bool {
    let complete = page.laces.iter().filter(|&&n| return n != u8::MAX).count();
    return complete > usize::from(page.continued);
}

impl<R: Read + Seek> Playback<R> {
    /// What:
    /// Check a complete source's final position without losing the primed page.
    /// Why:
    /// Chained,
    /// interleaved or incomplete files must fall back before
    /// a single-stream reader publishes a misleading duration.
    /// In TypeScript,
    /// `duration = lastGranule - origin`.
    pub(super) fn inspect_tail(&mut self) -> io::Result<()> {
        let end = self.pages.input.seek(SeekFrom::End(0))?;
        if self.last {
            if self.next_byte != end
                && crate::prefix::trailing_start(&mut self.pages.input, self.next_byte, end)?
                    != self.next_byte
            {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "Data follows the last Ogg Vorbis page",
                ));
            }
        } else {
            let result = self
                .pages
                .tail_granule(self.first_expected.0, self.next_byte, end);
            self.pages.input.seek(SeekFrom::Start(self.next_byte))?;
            let last = result?.ok_or_else(|| return invalid("Missing final Ogg Vorbis page"))?;
            let initial = self
                .origin
                .expect("a decoded packet established the origin");
            let length = last
                .checked_sub(initial)
                .ok_or_else(|| return invalid("Vorbis duration precedes the track start"))?;
            if length < self.through {
                return Err(invalid("Vorbis duration precedes the first completed page"));
            }
            self.duration = Some(length);
        }
        self.file_end = Some(if self.last { self.next_byte } else { end });
        return Ok(());
    }

    /// Locate a verified packet boundary,
    /// avoiding any end query on a held
    /// track when the requested frame belongs to its first page.
    fn restart(
        &mut self,
        target: u64,
    ) -> io::Result<()> {
        // A failed read after a rewind may have left the first page unavailable.
        // Retry from that page until the initial clock can be established again.
        let found = if self.origin.is_none() || target < self.first_page_frames {
            None
        } else {
            let end = match self.file_end {
                Some(known) => known,
                None => self.pages.input.seek(SeekFrom::End(0))?,
            };
            let search = Search {
                start: self.audio_start,
                end,
                serial: self.first_expected.0,
                relative: target,
                goal: self.origin.unwrap_or_default().saturating_add(target),
                duration: self.duration,
                page_bytes: self.first_page_bytes,
                page_frames: self.first_page_frames,
            };
            self.pages.locate(search, restartable)?
        };
        self.cursor = 0;
        self.last = false;
        self.packets.clear();
        self.partial.clear();
        self.prior = None;
        if let Some((after, mut page)) = found {
            // Discard a partial initial packet. restartable proved the final
            // completed packet is whole, even when the page starts mid-packet.
            page.continued = false;
            let mut complete = packets::assemble(&page, &mut self.partial)?;
            let bytes = complete
                .pop()
                .expect("a restart page ends a complete packet");
            let block = self.decoder.block_size(&bytes)?;
            self.prior = Some(Packet {
                bytes,
                block,
                start: 0,
                skip: 0,
                frames: 0,
            });
            self.through = (page.granule as u64)
                .checked_sub(self.origin.unwrap_or_default())
                .ok_or_else(|| return invalid("Vorbis seek page precedes the track"))?;
            self.next_byte = after;
            self.pages.expected = Some((page.serial, page.sequence.wrapping_add(1)));
        } else {
            // Recompute any initial crop from the first packet pair.
            self.origin = None;
            self.through = 0;
            self.next_byte = self.audio_start;
            self.pages.expected = Some(self.first_expected);
        }
        self.pages.input.seek(SeekFrom::Start(self.next_byte))?;
        return Ok(());
    }

    /// What:
    /// Reconstruct the previous window,
    /// then resume inside the target packet.
    /// Why:
    /// Even when a position falls within a cached page,
    /// the previous
    /// synthesis state may belong to the opposite end of that page.
    ///
    /// # Errors
    /// Propagates input or packet errors.
    /// A nonfinite position is invalid.
    /// A request at or beyond the audible duration returns EOF on the next read.
    ///
    /// In TypeScript,
    /// `source.seekSeconds(seconds)`.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        if !seconds.is_finite() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Vorbis seek position is not finite",
            ));
        }
        let target = (seconds * f64::from(self.rate())).round() as u64;
        self.requested = target;
        if self.pending.is_some() && target == 0 {
            return Ok(());
        }
        self.pending = None;
        if self.duration.is_some_and(|end| return target >= end) {
            return Ok(());
        }
        let cached = self.packets.first().is_some_and(|first| {
            return first.start <= target && target < self.through;
        });
        if !cached {
            self.restart(target)?;
            while !self.last && self.through <= target {
                self.advance()?;
            }
        }
        let cursor = self.packets.partition_point(|packet| {
            return packet.start + u64::from(packet.frames) <= target;
        });
        self.cursor = cursor;
        if cursor == self.packets.len() {
            return Ok(());
        }
        let primer = if cursor == 0 {
            self.prior.as_ref()
        } else {
            self.packets.get(cursor - 1)
        };
        let preceding = primer.ok_or_else(|| return invalid("No Vorbis overlap before seek"))?;
        self.decoder.reset();
        self.decoder.decode(&preceding.bytes)?;
        return Ok(());
    }
}
