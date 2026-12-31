// SPDX-License-Identifier: LGPL-3.0-or-later
//! Ogg FLAC seeks resume at the first full packet after a verified granule.
//! A frame has no dependency on the preceding frame's predictor history.

use super::Playback;
/// Use the shared checksum-verified page search from Opus and Vorbis.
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

/// True when the page ends its last lace with a completed packet.
fn ends_packet(page: &Page) -> bool {
    return match page.laces.last() {
        Some(&lace) => lace != u8::MAX,
        None => false,
    };
}

impl<R: Read + Seek> Playback<R> {
    /// Only the first stream's final granule can confirm its STREAMINFO duration.
    pub(super) fn inspect_tail(&mut self) -> io::Result<()> {
        let Some(last) = self
            .pages
            .playback_tail(self.next_byte, self.last.then_some(self.through))?
        else {
            return Err(invalid("Ogg FLAC final granule is unavailable"));
        };
        if last.granule < self.through {
            return Err(invalid("Ogg FLAC final granule disagrees with STREAMINFO"));
        }
        if let Some(length) = self.duration {
            if length != last.granule {
                return Err(invalid("Ogg FLAC final granule disagrees with STREAMINFO"));
            }
        }
        self.duration = Some(last.granule);
        self.file_end = Some(last.byte);
        return Ok(());
    }

    /// Seek to the nearest original sample frame.
    /// Repeated seeks inside the
    /// current page do not reposition the source or rebuild compressed packets.
    ///
    /// # Errors
    ///
    /// Returns non-finite positions and I/O or framing errors during the page search.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        if !seconds.is_finite() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "non-finite Ogg FLAC seek",
            ));
        }
        let target = (seconds * f64::from(self.rate())).round() as u64;
        if target == 0 && self.pending.is_some() {
            return Ok(());
        }
        self.pending = None;
        self.target = target;
        if let Some(end) = self.duration {
            if target >= end {
                self.cursor = self.packets.len();
                return Ok(());
            }
        }
        let cached = match self.packets.first() {
            Some(first) => first.start <= target && target < self.through,
            None => false,
        };
        if cached {
            let mut low = 0;
            let mut high = self.packets.len();
            while low < high {
                let middle = low + (high - low) / 2;
                if self.packets[middle].end <= target {
                    low = middle + 1;
                } else {
                    high = middle;
                }
            }
            self.cursor = low;
            return Ok(());
        }
        // Forward seeks on a held stream walk only the requested pages.
        if target >= self.through && self.file_end.is_none() {
            self.cursor = self.packets.len();
            return Ok(());
        }
        let anchor = if let Some(end) = self.file_end
            && target >= self.first_page_frames
        {
            let search = Search {
                start: self.start,
                end,
                serial: self.expected.0,
                goal: target,
                relative: target,
                duration: self.duration,
                page_bytes: self.first_page_bytes,
                page_frames: self.first_page_frames,
            };
            // A lace of 255 leaves a partial packet. An independent restart
            // requires an anchor ending on a complete packet boundary.
            self.pages.locate(search, ends_packet)?
        } else {
            None
        };
        let (offset, expected, through) = match anchor {
            Some((after, page)) => (
                after,
                (page.serial, page.sequence.wrapping_add(1)),
                page.granule as u64,
            ),
            None => (self.start, self.expected, 0),
        };
        self.pages.input.seek(SeekFrom::Start(offset))?;
        self.pages.expected = Some(expected);
        self.next_byte = offset;
        self.through = through;
        self.last = false;
        self.partial.clear();
        self.packets.clear();
        self.cursor = 0;
        return Ok(());
    }
}
