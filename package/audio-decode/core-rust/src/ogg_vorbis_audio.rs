// SPDX-License-Identifier: LGPL-3.0-or-later
//! Place complete Vorbis packets on the audible timeline.
//! Vorbis I appendix A.2 allows a nonzero starting position,
//! an initial partial overlap to discard,
//! and a final partial block.
//! PCM frame counts are independent of channel count.

use super::{
    Packet,
    Playback,
    packets,
};
use crate::ogg::page::{
    HEADER_BYTES,
    Page,
    invalid,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

impl<R: Read + Seek> Playback<R> {
    /// What:
    /// Verify a complete page before changing the packet clock.
    /// Why:
    /// A partial read from a held source must not leave the next retry
    /// inside a page.
    /// Count bytes here to avoid a position query per page.
    /// In TypeScript,
    /// `const page = readOrRestore(input, nextByte)`.
    fn next_page(&mut self) -> io::Result<Page> {
        let before = self.pages.bytes_read;
        let page = match self.pages.next() {
            Ok(page) => page,
            Err(error) => {
                if self.pages.bytes_read != before {
                    self.pages.input.seek(SeekFrom::Start(self.next_byte))?;
                }
                return Err(error);
            }
        };
        let Some(next_byte) = self
            .next_byte
            .checked_add(self.pages.bytes_read - before)
        else {
            return Err(invalid("Ogg Vorbis page position overflow"));
        };
        self.next_byte = next_byte;
        return Ok(page);
    }

    /// Count a packet's completed frames from the two neighboring transform sizes.
    /// Only the first audio packet has no predecessor.
    fn unpack(
        &mut self,
        raw: Vec<Vec<u8>>,
    ) -> io::Result<u64> {
        // Keep exactly one complete predecessor for a restart at the next page.
        if let Some(previous) = self.packets.pop() {
            self.prior = Some(previous);
        }
        self.packets.clear();
        self.packets.reserve(raw.len());
        self.cursor = 0;
        let mut previous = match &self.prior {
            Some(packet) => Some(packet.block),
            None => None,
        };
        let mut total = 0;
        for bytes in raw {
            let block = self.decoder.block_size(&bytes)?;
            let frames = match previous {
                Some(last) => (last + block) / 4,
                None => 0,
            };
            previous = Some(block);
            self.largest = self.largest.max(bytes.len() as u64);
            total += u64::from(frames);
            self.packets.push(Packet {
                bytes,
                block,
                start: 0,
                skip: 0,
                frames,
            });
        }
        return Ok(total);
    }

    /// What:
    /// Infer the initial offset and remove a leading partial overlap.
    /// Why:
    /// A one-page stream uses a smaller granule for end padding.
    /// Only a nonfinal page ending with the second audio packet may crop the start.
    /// In TypeScript,
    /// `initial = max(0, granule - completedFrames)`.
    fn initial_skip(
        &mut self,
        page: &Page,
        granule: u64,
        total: u64,
    ) -> io::Result<u64> {
        if self.origin.is_some() {
            return Ok(0);
        }
        let origin = granule.saturating_sub(total);
        let skip = if page.last {
            0
        } else {
            total.saturating_sub(granule)
        };
        if skip > 0 && (self.packets.len() + usize::from(self.prior.is_some()) != 2) {
            return Err(invalid(
                "Vorbis start trim extends beyond the first overlap",
            ));
        }
        self.origin = Some(origin);
        if self.first_page_bytes == 0 {
            let bytes = HEADER_BYTES + page.laces.len() + page.body.len();
            self.first_page_bytes = bytes as u64;
            self.first_page_frames = total - skip;
        }
        return Ok(skip);
    }

    /// Install the next group of packets once at least one has completed.
    /// A complete priming packet with no frames can occupy a page on its own.
    pub(super) fn advance(&mut self) -> io::Result<()> {
        let (page, raw) = loop {
            let next = self.next_page()?;
            let raw = packets::assemble(&next, &mut self.partial)?;
            if !raw.is_empty() {
                break (next, raw);
            }
            if next.last || next.granule != -1 || next.laces.is_empty() {
                return Err(invalid(
                    "Empty Ogg Vorbis audio page has no valid continuation",
                ));
            }
        };
        let Ok(granule) = u64::try_from(page.granule) else {
            return Err(invalid("Missing Ogg Vorbis sample position"));
        };
        let total = self.unpack(raw)?;
        if total == 0 {
            if page.last || granule != 0 {
                return Err(invalid(
                    "Ogg Vorbis priming packet cannot end the recording",
                ));
            }
            return Ok(());
        }
        let mut skip = self.initial_skip(&page, granule, total)?;
        let origin = self
            .origin
            .expect("the first overlap established an origin");
        let Some(end) = granule.checked_sub(origin) else {
            return Err(invalid("Ogg Vorbis granule precedes the track"));
        };
        let Some(mut available) = end.checked_sub(self.through) else {
            return Err(invalid("Ogg Vorbis granule moved backwards"));
        };
        if available > total - skip || (!page.last && available != total - skip) {
            return Err(invalid(
                "Ogg Vorbis page duration disagrees with its packets",
            ));
        }
        // Frames beyond the final page's declared length are padding.
        for packet in &mut self.packets {
            let drop = skip.min(u64::from(packet.frames));
            skip -= drop;
            packet.skip = drop as u32;
            packet.start = self.through;
            let keep = available.min(u64::from(packet.frames) - drop);
            packet.frames = keep as u32;
            self.through += keep;
            available -= keep;
        }
        self.last = page.last;
        if page.last {
            self.duration = Some(self.through);
        }
        return Ok(());
    }

    /// Decode through any fully discarded packets.
    /// Even the initial packet must be consumed to prime the overlap.
    pub(super) fn audible(&mut self) -> io::Result<Vec<f32>> {
        loop {
            if self.cursor == self.packets.len() {
                if self.last {
                    return Ok(Vec::new());
                }
                self.advance()?;
            }
            let packet = &self.packets[self.cursor];
            let mut samples = self.decoder.decode(&packet.bytes)?;
            self.cursor += 1;
            let width = self.decoder.channels();
            let wanted = self.requested.saturating_sub(packet.start);
            if wanted >= u64::from(packet.frames) {
                continue;
            }
            let first = (packet.skip as usize + wanted as usize) * width;
            let after = (packet.skip as usize + packet.frames as usize) * width;
            if after > samples.len() {
                return Err(invalid(
                    "Vorbis decoder returned fewer samples than the packet clock",
                ));
            }
            if first != 0 {
                samples.copy_within(first..after, 0);
            }
            samples.truncate(after - first);
            return Ok(samples);
        }
    }
}
