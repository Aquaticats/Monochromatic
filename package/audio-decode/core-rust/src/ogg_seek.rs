// SPDX-License-Identifier: LGPL-3.0-or-later
//! RFC 7845 section 4.6 page bisection for a single logical stream.
//! Seek in the container clock,
//! then discard compressed packets only up to the requested
//! pre-roll position.
//! The player resets its decoder and decodes forward from there.
//! A page position counts decoded frames through its last completed packet.
//! Any unfinished suffix of that same page is the prefix of the next packet.

use super::{
    Clock,
    MAX_AUDIO_PACKET_BYTES_PER_STREAM,
    OpusReader,
    Page,
    invalid,
    page::{
        HEADER_BYTES,
        MAX_PAGE,
    },
    page_seek::Search,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// Every Opus packet spans a multiple of 2.5 ms at 48 kHz (RFC 6716 section 2.1.4).
/// Correct single-frame rounding relative to the cropped start.
/// A larger discrepancy cannot identify a packet boundary.
/// Seek from an earlier verified page and count packets instead.
fn restart_position(
    position: u64,
    initial: u64,
) -> Option<u64> {
    const STEP: u64 = super::RATE as u64 / 400;
    let remainder = position.checked_sub(initial)? % STEP;
    if remainder <= 1 {
        return Some(position - remainder);
    }
    if remainder == STEP - 1 {
        return position.checked_add(1);
    }
    return None;
}

/// A position between pages with enough state to continue without decoding the prefix.
struct Resume {
    byte: u64,
    sequence: u32,
    clock: Clock,
    partial: Vec<u8>,
}

impl<R: Read + Seek> OpusReader<R> {
    /// Resolve the absolute audio offset only on the first seek.
    /// A caller may have opened this stream inside a larger byte source.
    fn first_byte(&mut self) -> io::Result<u64> {
        if let Some(position) = self.audio_start {
            return Ok(position);
        }
        let consumed = self.pages.bytes_read - self.header_bytes;
        let position = self.pages.input.stream_position()?;
        let offset = position
            .checked_sub(consumed)
            .ok_or_else(|| return invalid("Ogg input position precedes its headers"))?;
        self.audio_start = Some(offset);
        return Ok(offset);
    }

    /// Obtain the offset from the first page with completed packets,
    /// retaining those packets.
    fn initial_pcm(&mut self) -> io::Result<u64> {
        // At most one maximal page plus one header and lace per 255-byte continuation.
        // Empty pages must not turn a metadata query into an unbounded scan.
        const SEGMENT: usize = u8::MAX as usize;
        const PREFIX_LIMIT: usize =
            MAX_PAGE + (MAX_AUDIO_PACKET_BYTES_PER_STREAM / SEGMENT) * (HEADER_BYTES + 1 + SEGMENT);
        let before = self.pages.bytes_read;
        while self.first_frame.is_none() {
            if self.ended || self.pages.bytes_read - before >= PREFIX_LIMIT as u64 {
                return Err(invalid(
                    "No complete Opus packet at the start of the stream",
                ));
            }
            self.read_page()?;
        }
        return Ok(self.first_frame.expect("a completed packet set the offset"));
    }

    /// What:
    /// Return the number of audible 48 kHz frames,
    /// excluding initial offset,
    /// pre-skip and end padding.
    /// The next packet remains unchanged.
    /// Why:
    /// A single stream needs only its first completed audio page and a tail window.
    /// Joined recordings are checked for a clean boundary before publishing the duration.
    /// Growing sources can call known_duration_frames without touching the tail.
    ///
    /// # Errors
    /// Reports an I/O failure,
    /// interleaved stream or invalid clock.
    /// A missing final page yields None.
    ///
    /// In TypeScript,
    /// `duration = finalGranule - firstFrame - preSkip`.
    pub fn duration_frames(&mut self) -> io::Result<Option<u64>> {
        if self.verified_end.is_some() {
            return Ok(self.duration);
        }
        // Record the audio offset before out-of-order reads enter the byte counter.
        self.first_byte()?;
        let initial = self.initial_pcm()?;
        let saved = self.pages.input.stream_position()?;
        let finished = if self.ended && self.duration.is_some() {
            self.clock.previous_granule
        } else {
            None
        };
        let Some(last) = self.pages.playback_tail(saved, finished)? else {
            return Ok(None);
        };
        let duration = last
            .granule
            .checked_sub(initial + u64::from(self.header.pre_skip))
            .ok_or_else(|| return invalid("Ogg end precedes the first audible frame"))?;
        self.duration = Some(duration);
        self.verified_end = Some(last.byte);
        return Ok(self.duration);
    }

    /// What:
    /// Start after a verified page,
    /// preserving its trailing incomplete packet.
    /// Why:
    /// A seek cannot decode a continuation on its own,
    /// or repeat pre-skip.
    /// In TypeScript,
    /// `const prefix = body.subarray(body.length - trailingBytes)`.
    fn after_page(
        &self,
        page: Page,
        byte: u64,
        initial: u64,
    ) -> io::Result<Resume> {
        let position = page.granule as u64;
        let pre_skip = u64::from(self.header.pre_skip);
        if position < initial {
            return Err(invalid("Ogg seek position precedes the start"));
        }
        let segments = page
            .laces
            .iter()
            .rev()
            .take_while(|&&size| return size == u8::MAX)
            .count();
        let trailing = segments * usize::from(u8::MAX);
        if trailing > MAX_AUDIO_PACKET_BYTES_PER_STREAM || segments == page.laces.len() {
            return Err(invalid("Ogg seek page has no complete Opus packet"));
        }
        let partial = page.body[page.body.len() - trailing..].to_vec();
        let decoded = if self.play_through_drift {
            restart_position(position, initial)
                .ok_or_else(|| return invalid("Unaligned Opus seek page"))?
        } else {
            position
        };
        let clock = Clock {
            previous_granule: Some(position),
            audible: initial.max(decoded.saturating_sub(pre_skip)),
            skip: (initial + pre_skip).saturating_sub(decoded) as u32,
        };
        return Ok(Resume {
            byte,
            sequence: page.sequence.wrapping_add(1),
            clock,
            partial,
        });
    }

    /// Reinstall page continuity and discard packets buffered at the old position.
    fn resume(
        &mut self,
        point: Resume,
    ) -> io::Result<()> {
        self.pages.input.seek(SeekFrom::Start(point.byte))?;
        self.pages.expected = Some((self.first_expected.0, point.sequence));
        self.partial = point.partial;
        self.clock = point.clock;
        self.ready.clear();
        self.ended = false;
        return Ok(());
    }

    /// What:
    /// Seek to a packet at or before an audible frame relative to this track.
    /// The caller subtracts decoder pre-roll before seeking and decodes to the exact frame.
    /// Why:
    /// Packet timestamps and trims must match linear playback,
    /// including the
    /// completely discarded packets at frame zero.
    /// No length probe is needed for rewind.
    ///
    /// # Errors
    /// Propagates source errors and inconsistent page or packet timing.
    ///
    /// In TypeScript,
    /// `reader.seekToFrame(max(0, frame - preRoll))`.
    pub fn seek_to_frame(
        &mut self,
        relative: u64,
    ) -> io::Result<()> {
        let rewind = Resume {
            byte: self.first_byte()?,
            sequence: self.first_expected.1,
            partial: Vec::new(),
            clock: Clock {
                previous_granule: None,
                audible: 0,
                skip: u32::from(self.header.pre_skip),
            },
        };
        if relative == 0 {
            return self.resume(rewind);
        }
        let initial = self.initial_pcm()?;
        let target = self.duration.map_or(relative, |frames| {
            return relative.min(frames.saturating_sub(1));
        });
        let wanted = initial.saturating_add(target);
        let buffered = self.ready.front().is_some_and(|packet| {
            return packet.start_frame <= wanted && wanted < self.clock.audible;
        });
        if !buffered {
            let pre_skip = u64::from(self.header.pre_skip);
            let point = if target < self.first_page_frames.saturating_sub(pre_skip) {
                rewind
            } else {
                let end = match self.verified_end {
                    Some(known) => known,
                    None => self.pages.input.seek(SeekFrom::End(0))?,
                };
                let search = Search {
                    start: rewind.byte,
                    end,
                    serial: self.first_expected.0,
                    relative: target,
                    goal: (initial + pre_skip).saturating_add(target),
                    duration: self.duration,
                    page_bytes: self.first_page_bytes,
                    page_frames: self.first_page_frames,
                };
                let playback = self.play_through_drift;
                let goal = search.goal;
                match self.pages.locate(search, |page| {
                    return !playback
                        || restart_position(page.granule as u64, initial)
                            .is_some_and(|frame| return frame <= goal);
                })? {
                    Some((byte, page)) => self.after_page(page, byte, initial)?,
                    None => rewind,
                }
            };
            self.resume(point)?;
            while !self.ended && self.clock.audible <= wanted {
                self.read_page()?;
            }
        }
        // Keep the packet containing the requested frame, never trim it here.
        while self
            .ready
            .get(1)
            .is_some_and(|next| return next.start_frame <= wanted)
        {
            self.ready.pop_front();
        }
        return Ok(());
    }
}
