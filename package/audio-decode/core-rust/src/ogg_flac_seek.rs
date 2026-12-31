// SPDX-License-Identifier: LGPL-3.0-or-later
//! Ogg FLAC seeks resume at the first full packet after a verified granule.
//! A frame has no dependency on the preceding frame's predictor history.

use super::Playback;
/// Use the shared checksum-verified page search from Opus and Vorbis.
use crate::ogg::{
    page::invalid,
    page_seek::Search,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

impl<R: Read + Seek> Playback<R> {
    /// Require one stream through the file's final page.
    /// A serial change or
    /// trailing logical stream cannot supply this stream's duration.
    pub(super) fn inspect_tail(&mut self) -> io::Result<()> {
        let end = self.pages.input.seek(SeekFrom::End(0))?;
        if self.last {
            if self.next_byte != end
                && crate::prefix::trailing_start(&mut self.pages.input, self.next_byte, end)?
                    != self.next_byte
            {
                return Err(invalid("data follows the last Ogg FLAC page"));
            }
        } else {
            let tail = self
                .pages
                .tail_granule(self.expected.0, self.next_byte, end);
            self.pages.input.seek(SeekFrom::Start(self.next_byte))?;
            let granule =
                tail?.ok_or_else(|| return invalid("Ogg FLAC final granule is unavailable"))?;
            if granule < self.through
                || self.duration.is_some_and(|length| return length != granule)
            {
                return Err(invalid("Ogg FLAC final granule disagrees with STREAMINFO"));
            }
            self.duration = Some(granule);
        }
        self.file_end = Some(if self.last { self.next_byte } else { end });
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
        if self.duration.is_some_and(|end| return target >= end) {
            self.cursor = self.packets.len();
            return Ok(());
        }
        if self
            .packets
            .first()
            .is_some_and(|first| return first.start <= target && target < self.through)
        {
            self.cursor = self
                .packets
                .partition_point(|packet| return packet.end <= target);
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
            self.pages.locate(search, |page| {
                return page.laces.last().is_some_and(|&n| return n != u8::MAX);
            })?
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
