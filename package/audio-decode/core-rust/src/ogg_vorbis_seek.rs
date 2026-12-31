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
    let mut complete = 0;
    for &size in &page.laces {
        if size != u8::MAX {
            complete += 1;
        }
    }
    return complete > usize::from(page.continued);
}

impl<R: Read + Seek> Playback<R> {
    /// What:
    /// Check a complete source's final position without losing the primed page.
    /// Why:
    /// The first recording supplies both the audible duration and the seek limit.
    /// In TypeScript,
    /// `duration = lastGranule - origin`.
    pub(super) fn inspect_tail(&mut self) -> io::Result<()> {
        let initial = self
            .origin
            .expect("a decoded packet established the origin");
        let finished = self.last.then_some(initial + self.through);
        let Some(last) = self.pages.playback_tail(self.next_byte, finished)? else {
            return Err(invalid("Missing final Ogg Vorbis page"));
        };
        let Some(length) = last.granule.checked_sub(initial) else {
            return Err(invalid("Vorbis duration precedes the track start"));
        };
        if length < self.through {
            return Err(invalid("Vorbis duration precedes the first completed page"));
        }
        self.duration = Some(length);
        self.file_end = Some(last.byte);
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
            let Some(through) = (page.granule as u64)
                .checked_sub(self.origin.unwrap_or_default())
            else {
                return Err(invalid("Vorbis seek page precedes the track"));
            };
            self.through = through;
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
        if let Some(end) = self.duration {
            if target >= end {
                return Ok(());
            }
        }
        let cached = match self.packets.first() {
            Some(first) => first.start <= target && target < self.through,
            None => false,
        };
        if !cached {
            self.restart(target)?;
            while !self.last && self.through <= target {
                self.advance()?;
            }
        }
        let mut cursor = 0;
        while cursor < self.packets.len() {
            let packet = &self.packets[cursor];
            if packet.start + u64::from(packet.frames) > target {
                break;
            }
            cursor += 1;
        }
        self.cursor = cursor;
        if cursor == self.packets.len() {
            return Ok(());
        }
        let primer = if cursor == 0 {
            self.prior.as_ref()
        } else {
            self.packets.get(cursor - 1)
        };
        let Some(preceding) = primer else {
            return Err(invalid("No Vorbis overlap before seek"));
        };
        self.decoder.reset();
        self.decoder.decode(&preceding.bytes)?;
        return Ok(());
    }
}
