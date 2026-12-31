// SPDX-License-Identifier: LGPL-3.0-or-later
//! Shared physical page search for Ogg Vorbis and Opus.
//! RFC 7845 section 4.6 describes the weighted bisection.
//! The codec supplies its clock and decides whether a page can restart its decoder.

use super::chain::Boundary;
use super::page::{
    MAX_PAGE,
    Page,
    Pages,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// What:
/// Search only inside a bounded slice and accept only complete checksummed pages.
/// Why:
/// The capture pattern can also appear inside a compressed packet.
/// In TypeScript,
/// `while ((index = data.indexOf(signature)) >= 0) tryPage(index)`.
/// Five-byte capture pattern from RFC 3533 section 6:
/// the four signature bytes plus the stream-structure version byte,
/// which is zero for every supported page.
const SIGNATURE: [u8; 5] = *b"OggS\0";

/// True when a five-byte window is the Ogg capture pattern with version zero.
fn signature(tag: &[u8]) -> bool {
    return tag == SIGNATURE;
}

fn candidate(bytes: &[u8]) -> Option<(usize, Page)> {
    let mut rest = bytes;
    while let Some(at) = rest.windows(SIGNATURE.len()).position(signature) {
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

/// What:
/// The verified byte range,
/// target position and first observed page cadence.
/// Why:
/// A useful first estimate saves remote reads,
/// but only a valid page
/// can establish a position.
/// No estimate is required for partial streams.
/// In TypeScript,
/// a search includes byte bounds,
/// sample bounds and the stream serial.
pub(crate) struct Search {
    pub(crate) serial: u32,
    pub(crate) start: u64,
    pub(crate) end: u64,
    pub(crate) goal: u64,
    pub(crate) relative: u64,
    pub(crate) duration: Option<u64>,
    pub(crate) page_bytes: u64,
    pub(crate) page_frames: u64,
}

impl<R: Read + Seek> Pages<R> {
    /// Check the last page and any other complete pages in the bounded tail.
    pub(crate) fn tail_granule(
        &mut self,
        serial: u32,
        start: u64,
        end: u64,
    ) -> io::Result<Option<Boundary>> {
        let physical = self.tail_in(serial, start, end);
        match &physical {
            Ok(Some(_)) => return physical,
            Err(error)
                if !matches!(
                    error.kind(),
                    io::ErrorKind::Unsupported | io::ErrorKind::InvalidData
                ) =>
            {
                return physical;
            }
            _ => {}
        }
        // A trailing artwork tag can be longer than the entire final-page
        // window. Reposition only after a recognized, bounded tag chain.
        // The new end must still land exactly after one validated final page.
        let audio_end = crate::prefix::trailing_start(&mut self.input, start, end)?;
        if audio_end == end {
            return physical;
        }
        return self.tail_in(serial, start, audio_end);
    }

    /// The normal path reads one bounded window,
    /// with no separate tag lookup.
    fn tail_in(
        &mut self,
        serial: u32,
        start: u64,
        end: u64,
    ) -> io::Result<Option<Boundary>> {
        let offset = start.max(end.saturating_sub(MAX_PAGE as u64));
        if end <= offset {
            return Ok(None);
        }
        self.input.seek(SeekFrom::Start(offset))?;
        let mut window = vec![0; (end - offset) as usize];
        self.read_exact(&mut window)?;
        let mut rest = window.as_slice();
        while let Some((size, page)) = candidate(rest) {
            check_stream(&page, serial)?;
            rest = &rest[size..];
            if page.last {
                if !rest.is_empty() {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "Data follows the final Ogg page",
                    ));
                }
                return page.boundary(end).map(Some);
            }
        }
        // A partial source may have no end marker yet.
        return Ok(None);
    }

    /// Locate a verified restart point before the goal or use the first audio page.
    pub(crate) fn locate(
        &mut self,
        search: Search,
        usable: impl Fn(&Page) -> bool,
    ) -> io::Result<Option<(u64, Page)>> {
        let mut lower = search.start;
        let mut upper = search.end;
        let goal = search.goal;
        let relative = search.relative;
        let mut anchor = None;
        // A split followed by one full page fits in two page widths.
        const WINDOW: u64 = 2 * MAX_PAGE as u64;
        let mut estimate = match search.duration {
            Some(frames) if frames > relative => Some(frames),
            _ => None,
        };
        let mut buffer = Vec::new();
        while upper.saturating_sub(lower) > WINDOW {
            let span = upper - lower;
            let (offset, width) = if let Some(duration) = estimate.take() {
                // The quotient fits u64 since relative is strictly less than duration.
                let guess =
                    ((u128::from(span) * u128::from(relative)) / u128::from(duration)) as u64;
                // Start before the guessed position so the probe can end before
                // the target. Only the checksum and granule authorize a jump.
                let width = search.page_bytes * 2;
                (guess.saturating_sub(width), width)
            } else {
                (span / 2, WINDOW)
            };
            if offset == 0 {
                break;
            }
            let middle = lower + offset;
            self.input.seek(SeekFrom::Start(middle))?;
            buffer.resize((upper - middle).min(width) as usize, 0);
            self.read_exact(&mut buffer)?;
            let Some((size, page)) = candidate(&buffer) else {
                upper = middle;
                continue;
            };
            check_stream(&page, search.serial)?;
            if page.last || page.granule < 0 || page.granule as u64 > goal || !usable(&page) {
                upper = middle;
            } else {
                let gap = goal - page.granule as u64;
                lower = middle + size as u64;
                anchor = Some((lower, page));
                // Walk the final page at the observed cadence instead of probing
                // a second distant byte range. Irregular pages still use their actual times.
                if gap <= search.page_frames {
                    break;
                }
            }
        }
        return Ok(anchor);
    }
}
