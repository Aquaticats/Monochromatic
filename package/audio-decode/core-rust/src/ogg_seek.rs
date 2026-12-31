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
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// A position between pages with enough state to continue without decoding the prefix.
struct Resume {
    byte: u64,
    sequence: u32,
    clock: Clock,
    partial: Vec<u8>,
}

/// What:
/// Search only inside a bounded slice and accept only complete checksummed pages.
/// Why:
/// The capture pattern can also appear inside a compressed packet.
/// In TypeScript,
/// `while ((index = data.indexOf(signature)) >= 0) tryPage(index)`.
fn candidate(bytes: &[u8]) -> Option<(usize, Page)> {
    let mut rest = bytes;
    while let Some(at) = rest.windows(5).position(|tag| return tag == b"OggS\0") {
        let mut page_bytes = &rest[at..];
        if let Ok(page) = Page::read(&mut page_bytes) {
            // Measure from the start of this window through the page's last segment.
            return Some((bytes.len() - page_bytes.len(), page));
        }
        rest = &rest[at + 1..];
    }
    return None;
}

/// Never join packets or clocks from a second logical stream.
fn check_stream(
    page: &Page,
    serial: u32,
) -> io::Result<()> {
    if page.first || page.serial != serial {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Multiple Ogg streams require another reader",
        ));
    }
    return Ok(());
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

    /// Check the last page and any other complete pages in the bounded tail.
    fn tail_granule(
        &mut self,
        start: u64,
        end: u64,
    ) -> io::Result<Option<u64>> {
        let offset = start.max(end.saturating_sub(MAX_PAGE as u64));
        if end <= offset {
            return Ok(None);
        }
        self.pages.input.seek(SeekFrom::Start(offset))?;
        let mut window = vec![0; (end - offset) as usize];
        self.pages.read_exact(&mut window)?;
        let mut rest = window.as_slice();
        while let Some((size, page)) = candidate(rest) {
            check_stream(&page, self.first_expected.0)?;
            rest = &rest[size..];
            if page.last {
                if !rest.is_empty() {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "Data follows the final Ogg page",
                    ));
                }
                if page.laces.last().is_none_or(|&n| return n == u8::MAX) {
                    return Err(invalid("Final Ogg page contains no packet end"));
                }
                let granule = u64::try_from(page.granule)
                    .map_err(|_| return invalid("Final Ogg page has no sample position"))?;
                return Ok(Some(granule));
            }
        }
        // A partial source may have no end marker yet.
        return Ok(None);
    }

    /// What:
    /// Return the number of audible 48 kHz frames,
    /// excluding initial offset,
    /// pre-skip and end padding.
    /// The next packet remains unchanged.
    /// Why:
    /// The first completed audio page and a single maximum-page tail window
    /// suffice.
    /// Growing sources can call known_duration_frames without touching the tail.
    ///
    /// # Errors
    /// Reports an I/O failure,
    /// unsupported second stream or invalid clock.
    /// A missing final page yields None.
    ///
    /// In TypeScript,
    /// `duration = finalGranule - firstFrame - preSkip`.
    pub fn duration_frames(&mut self) -> io::Result<Option<u64>> {
        if self.verified_end.is_some() {
            return Ok(self.duration);
        }
        let start = self.first_byte()?;
        let initial = self.initial_pcm()?;
        let saved = self.pages.input.stream_position()?;
        let end = self.pages.input.seek(SeekFrom::End(0))?;
        if self.ended && self.duration.is_some() {
            self.pages.input.seek(SeekFrom::Start(saved))?;
            if saved != end {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "Data follows the final Ogg page",
                ));
            }
            self.verified_end = Some(end);
            return Ok(self.duration);
        }
        // Always restore the next page's cursor before propagating a probe error.
        let result = self.tail_granule(start.max(saved), end);
        self.pages.input.seek(SeekFrom::Start(saved))?;
        let Some(last) = result? else {
            return Ok(None);
        };
        let duration = last
            .checked_sub(initial + u64::from(self.header.pre_skip))
            .ok_or_else(|| return invalid("Ogg end precedes the first audible frame"))?;
        self.duration = Some(duration);
        self.verified_end = Some(end);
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
        let clock = Clock {
            previous_granule: Some(position),
            audible: initial.max(position.saturating_sub(pre_skip)),
            skip: (initial + pre_skip).saturating_sub(position) as u32,
        };
        return Ok(Resume {
            byte,
            sequence: page.sequence.wrapping_add(1),
            clock,
            partial,
        });
    }

    /// Bracket the target with verified page ends.
    /// The first probe uses the
    /// full-stream average byte rate,
    /// then bisection guarantees progress.
    fn locate(
        &mut self,
        mut lower: Resume,
        mut upper: u64,
        initial: u64,
        relative: u64,
    ) -> io::Result<Resume> {
        let goal = (initial + u64::from(self.header.pre_skip)).saturating_add(relative);
        // A split followed by one full page fits in two page widths.
        const WINDOW: u64 = 2 * MAX_PAGE as u64;
        let mut estimate = self.duration.filter(|&frames| return frames > relative);
        let mut buffer = Vec::new();
        while upper.saturating_sub(lower.byte) > WINDOW {
            let span = upper - lower.byte;
            let (offset, width) = if let Some(duration) = estimate.take() {
                // The quotient fits u64 since relative is strictly less than duration.
                let guess =
                    ((u128::from(span) * u128::from(relative)) / u128::from(duration)) as u64;
                // Start before the guessed position so the probe can end before
                // the target. Only the checksum and granule authorize a jump.
                let width = self.first_page_bytes * 2;
                (guess.saturating_sub(width), width)
            } else {
                (span / 2, WINDOW)
            };
            if offset == 0 {
                break;
            }
            let middle = lower.byte + offset;
            self.pages.input.seek(SeekFrom::Start(middle))?;
            buffer.resize((upper - middle).min(width) as usize, 0);
            self.pages.read_exact(&mut buffer)?;
            let Some((size, page)) = candidate(&buffer) else {
                upper = middle;
                continue;
            };
            check_stream(&page, self.first_expected.0)?;
            if page.last || page.granule < 0 || page.granule as u64 > goal {
                upper = middle;
            } else {
                let gap = goal - page.granule as u64;
                lower = self.after_page(page, middle + size as u64, initial)?;
                // Walk the final page at the observed cadence instead of probing
                // a second distant byte range. Irregular pages still use their actual times.
                if gap <= self.first_page_frames {
                    break;
                }
            }
        }
        return Ok(lower);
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
                self.locate(rewind, end, initial, target)?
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
