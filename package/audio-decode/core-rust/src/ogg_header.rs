// SPDX-License-Identifier: LGPL-3.0-or-later
//! Mandatory Ogg Opus headers from RFC 7845 sections 3 and 5.
//! Adapted 2026-12-31 from FFmpeg n9.1 libavformat/oggparseopus.c.
//! Copyright (c) 2012 Nicolas George.
//! Original licence LGPL-2.1-or-later.
//! Check comment fields across page boundaries without retaining metadata.

use super::page::{
    Page,
    Pages,
    invalid,
};
use oxideav_opus::{
    OPUS_TAGS_MAGIC,
    OPUS_TAGS_MAX_LEN,
    OpusHead,
};
use std::io::{
    self,
    Read,
};

/// What:
/// Stream-wide settings,
/// independent of any one audio packet.
/// Why:
/// Opus may switch coded channel counts without changing its output layout.
/// In TypeScript,
/// `type OpusHeader = { channels: number, preSkip: number, inputRate: number, outputGainQ8: number }`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpusHeader {
    /// Output layout for every packet,
    /// mono or stereo.
    pub channels: u8,
    /// Decoded frames per channel to discard from the beginning at 48 kHz.
    /// Each packet already accounts for its share in trim_start.
    pub pre_skip: u16,
    /// Original encoder input rate in Hz,
    /// zero when unspecified.
    /// The output clock is 48 kHz.
    pub input_rate: u32,
    /// Gain to apply after decoding,
    /// in signed 1/256 dB units.
    pub output_gain_q8: i16,
}

/// What:
/// Check whether a page finishes its only packet.
/// Why:
/// The ID and comment packets each end on a page boundary.
/// In TypeScript,
/// `return laces.at(-1) < 255` after checking all preceding laces.
pub(super) fn header_ends(page: &Page) -> io::Result<bool> {
    let Some((&last, prior)) = page.laces.split_last() else {
        return Err(invalid("Ogg Opus header page has no segments"));
    };
    if page.last {
        return Err(invalid(
            "Ogg Opus headers require separate pages before audio",
        ));
    }
    for &lace in prior {
        if lace != u8::MAX {
            return Err(invalid(
                "Ogg Opus headers require separate pages before audio",
            ));
        }
    }
    let complete = last != u8::MAX;
    // A page completing a header has position zero. A fragment has no position.
    let expected = if complete { 0 } else { -1 };
    if page.granule != expected {
        return Err(invalid(
            "Ogg Opus header page has the wrong sample position",
        ));
    }
    return Ok(complete);
}

/// What:
/// A cursor borrows the page reader while consuming only the OpusTags packet.
/// Why:
/// A cover in a tag can span many pages.
/// Retain only the current page.
/// In TypeScript,
/// `class Comments { pages; body; offset; complete; totalBytes }`.
struct Comments<'a, R> {
    pages: &'a mut Pages<R>,
    body: Vec<u8>,
    offset: usize,
    complete: bool,
    total_bytes: usize,
}

impl<R: Read> Comments<'_, R> {
    /// Read one fragment without losing the packet boundary.
    fn advance(&mut self) -> io::Result<()> {
        if self.complete {
            return Err(invalid("OpusTags field exceeds the comment packet"));
        }
        let page = self.pages.next()?;
        if page.continued != (self.total_bytes != 0) {
            return Err(invalid("OpusTags continuation flag is inconsistent"));
        }
        self.complete = header_ends(&page)?;
        // RFC 7845 section 5.2 caps accepted comment data at 120 MiB.
        // At most one additional Ogg page can enter this sum before checking it.
        self.total_bytes += page.body.len();
        if self.total_bytes > OPUS_TAGS_MAX_LEN {
            return Err(invalid("OpusTags packet exceeds the RFC 7845 size limit"));
        }
        self.body = page.body;
        self.offset = 0;
        return Ok(());
    }

    /// Read one length or count,
    /// including a field split across two pages.
    fn word(&mut self) -> io::Result<u32> {
        let mut bytes = [0; size_of::<u32>()];
        for byte in &mut bytes {
            // A zero-byte terminating segment can occupy a page alone.
            while self.offset == self.body.len() {
                self.advance()?;
            }
            *byte = self.body[self.offset];
            self.offset += 1;
        }
        return Ok(u32::from_le_bytes(bytes));
    }

    /// Check a vendor or user field against the actual packet without allocating it.
    fn skip_field(&mut self) -> io::Result<()> {
        let mut remaining = self.word()? as usize;
        while remaining != 0 {
            if self.offset == self.body.len() {
                self.advance()?;
            }
            let consumed = remaining.min(self.body.len() - self.offset);
            self.offset += consumed;
            remaining -= consumed;
        }
        return Ok(());
    }

    /// Validate the required fields,
    /// then discard any optional padding or extension.
    fn finish(&mut self) -> io::Result<()> {
        self.advance()?;
        // A non-final first page contains at least one 255-byte segment.
        if !self.body.starts_with(OPUS_TAGS_MAGIC) {
            return Err(invalid("Missing OpusTags signature"));
        }
        self.offset = OPUS_TAGS_MAGIC.len();
        self.skip_field()?;
        let count = self.word()?;
        // Each iteration consumes a complete length word or reports an error.
        for _ in 0..count {
            self.skip_field()?;
        }
        while !self.complete {
            self.advance()?;
        }
        return Ok(());
    }
}

/// What:
/// Parse the ID packet,
/// then advance past the mandatory comment header.
/// Why:
/// The packet decoder only accepts a single Opus stream.
///
/// In TypeScript,
/// `const header = parseOpusHead(readPage()); skipComments(); return header`.
pub(super) fn read<R: Read>(
    pages: &mut Pages<R>,
    id: Page,
) -> io::Result<OpusHeader> {
    if !header_ends(&id)? {
        return Err(invalid("OpusHead must fit on the first Ogg page"));
    }
    let header = OpusHeader::parse(&id.body)?;
    // A separate cursor lends the reader back immediately after the header.
    Comments {
        pages,
        body: Vec::new(),
        offset: 0,
        complete: false,
        total_bytes: 0,
    }
    .finish()?;
    return Ok(header);
}

impl OpusHeader {
    /// What:
    /// Parse the Opus identification record shared by Ogg and Matroska.
    /// Why:
    /// Use the same channel and gain interpretation in both readers.
    /// In TypeScript,
    /// `const header = OpusHeader.parse(bytes)`.
    pub(crate) fn parse(bytes: &[u8]) -> io::Result<Self> {
        let parsed = match OpusHead::parse(bytes) {
            Ok(parsed) => parsed,
            Err(_) => return Err(invalid("Invalid OpusHead packet")),
        };
        if parsed.mapping_family != 0 {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Opus playback requires channel mapping family zero",
            ));
        }
        return Ok(Self {
            channels: parsed.channel_count,
            pre_skip: parsed.pre_skip,
            input_rate: parsed.input_sample_rate,
            output_gain_q8: parsed.output_gain_q7_8,
        });
    }
}
