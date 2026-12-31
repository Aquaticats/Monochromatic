// SPDX-License-Identifier: LGPL-3.0-or-later
//! Only the first logical stream plays.
//! RFC 3533 section 4 requires complete streams joined directly at a page boundary.
//! A byte-for-byte concatenation may reuse a serial.
//! Accept its reset only at a verified end followed immediately by a fresh beginning.

use super::page::{
    Page,
    Pages,
    invalid,
};
use std::io::{
    self,
    BufReader,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Keep the final sample position and byte limit together.
/// Seeking past the byte limit could return a page from a later recording.
#[derive(Clone, Copy)]
pub(crate) struct Boundary {
    pub(crate) byte: u64,
    pub(crate) granule: u64,
}

impl Page {
    /// The last packet and its position must both be complete.
    pub(super) fn boundary(
        &self,
        byte: u64,
    ) -> io::Result<Boundary> {
        let ends_packet = match self.laces.last() {
            Some(&last) => last != u8::MAX,
            None => false,
        };
        if !ends_packet {
            return Err(invalid("Final Ogg page contains no packet end"));
        }
        let granule = match u64::try_from(self.granule) {
            Ok(granule) => granule,
            Err(_) => return Err(invalid("Final Ogg page has no sample position")),
        };
        return Ok(Boundary {
            byte,
            granule,
        });
    }
}

impl<R: Read + Seek> Pages<R> {
    /// Return the end of the first recording without consuming queued audio.
    /// A complete recording ending on the primed page needs only the length query.
    /// Longer single streams retain the bounded tail probe.
    pub(crate) fn playback_tail(
        &mut self,
        next: u64,
        finished: Option<u64>,
    ) -> io::Result<Option<Boundary>> {
        let end = self.input.seek(SeekFrom::End(0))?;
        let known = match finished {
            Some(granule) => Some(Boundary {
                byte: next,
                granule,
            }),
            None => None,
        };
        if next == end {
            return Ok(known);
        }
        let result = if known.is_some() {
            self.verify_links(next, end, known)
        } else {
            let (serial, _) = self.expected.expect("a primed audio page");
            match self.tail_granule(serial, next, end) {
                Err(error) if error.kind() == ErrorKind::Unsupported => {
                    self.verify_links(next, end, None)
                }
                answer => answer,
            }
        };
        self.input.seek(SeekFrom::Start(next))?;
        return result;
    }

    /// What:
    /// Check consecutive pages only when the physical end disagrees with the first stream.
    /// Why:
    /// A different serial at the tail alone cannot distinguish a join from interleaving.
    /// Validate checksums,
    /// sequence and continuation flags without decoding more songs.
    /// The scan is sequential with one buffered page even for many short recordings.
    /// In TypeScript,
    /// `if (page.end) { firstEnd ??= position; expectBeginning(); }`.
    #[cold]
    fn verify_links(
        &mut self,
        next: u64,
        end: u64,
        mut first: Option<Boundary>,
    ) -> io::Result<Option<Boundary>> {
        let audio = crate::prefix::trailing_start(&mut self.input, next, end)?;
        let Some(length) = audio.checked_sub(next) else {
            return Err(invalid("Short Ogg input"));
        };
        if length == 0 {
            return Ok(first);
        }
        self.input.seek(SeekFrom::Start(next))?;
        let expected = self.expected;
        let mut pages = Pages::new(BufReader::new(self.take(length)));
        if first.is_none() {
            pages.expected = expected;
        }
        let mut continued = None;
        while pages.bytes_read < length {
            let page = pages.next()?;
            if page.first && (page.last || page.laces.is_empty() || page.body.is_empty()) {
                return Err(invalid("Missing Ogg identification packet"));
            }
            if !page.laces.is_empty() {
                if let Some(required) = continued {
                    if required != page.continued {
                        return Err(invalid("Invalid Ogg packet continuation at a join"));
                    }
                }
                continued = Some(page.laces.last() == Some(&u8::MAX));
            }
            if page.last {
                first.get_or_insert(page.boundary(next + pages.bytes_read)?);
                pages.expected = None;
            }
        }
        if pages.expected.is_some() {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "Incomplete appended Ogg stream",
            ));
        }
        return Ok(first);
    }
}
