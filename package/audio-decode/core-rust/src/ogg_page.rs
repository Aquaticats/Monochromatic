// SPDX-License-Identifier: LGPL-3.0-or-later
//! Read and verify a single Ogg logical stream in page order.
//! Rust adaptation of FFmpeg n9.1 libavformat/oggdec.c ogg_read_page on 2026-12-31.
//! Luca Barbato.
//! Copyright (C) 2005 Michael Ahlberg and Måns Rullgård.
//! Original MIT notice in the package NOTICE.md.
//! RFC 3533 section 6 defines the field positions and checksum.
//! Fail on a gap instead of searching for another capture pattern.
//! Missing pages make the measured playback level unreliable.

use std::io::{
    self,
    Read,
};

/// What:
/// Make a bad-data error from a fixed diagnostic.
/// Why:
/// An input failure and a damaged stream require different handling.
/// In TypeScript,
/// `throw new InvalidData(reason)`.
pub(super) fn invalid(reason: &'static str) -> io::Error {
    return io::Error::new(io::ErrorKind::InvalidData, reason);
}

/// RFC 3533 section 6 flag bits for a continued packet and the stream boundaries.
const CONTINUED: u8 = 1;
const START: u8 = 2;
const END: u8 = 4;
/// The page header ends with a one-byte segment count.
pub(super) const HEADER_BYTES: usize = 27;
/// RFC 3533 section 6 permits at most 255 laces and 255 bytes per lace.
pub(super) const MAX_PAGE: usize = HEADER_BYTES + u8::MAX as usize * (1 + u8::MAX as usize);

/// What:
/// Precompute every eight-bit step of the Ogg checksum at compile time.
/// Why:
/// A page can carry 255 segments of 255 bytes.
/// A table avoids doing
/// eight polynomial reductions for every byte read during playback.
/// In TypeScript,
/// `const table = new Uint32Array(256)` filled once.
const fn make_crc_table() -> [u32; 256] {
    // RFC 3533 section 6 uses the non-reflected generator, starting from zero.
    const GENERATOR: u32 = 0x04c1_1db7;
    let mut table = [0; 256];
    let mut index = 0;
    while index < table.len() {
        let mut value = (index as u32) << (u32::BITS - u8::BITS);
        let mut bit = 0;
        while bit < u8::BITS {
            let carry = value & (1 << (u32::BITS - 1)) != 0;
            value <<= 1;
            if carry {
                value ^= GENERATOR;
            }
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    return table;
}

/// The header checksum field must be zero while computing the checksum.
pub(super) fn checksum(parts: &[&[u8]]) -> u32 {
    const TABLE: [u32; 256] = make_crc_table();
    let mut crc = 0u32;
    for &part in parts {
        for &byte in part {
            // The high byte selects a table entry, leaving three bytes to shift.
            let high = (crc >> (u32::BITS - u8::BITS)) as u8;
            crc = (crc << u8::BITS) ^ TABLE[usize::from(high ^ byte)];
        }
    }
    return crc;
}

/// A verified page.
/// Each lace names a segment in the contiguous body.
/// A segment shorter than 255 bytes ends one packet,
/// even when its length is zero.
pub(super) struct Page {
    pub(super) first: bool,
    pub(super) serial: u32,
    pub(super) sequence: u32,
    pub(super) continued: bool,
    pub(super) last: bool,
    /// Total decoded frames through the last completed packet,
    /// or -1 without a completion.
    pub(super) granule: i64,
    pub(super) laces: Vec<u8>,
    pub(super) body: Vec<u8>,
}

/// What:
/// Own the input with the stream serial and expected sequence number.
/// Why:
/// A continuation cannot be joined to a packet from a different stream.
/// In TypeScript,
/// `class Pages { input; expected; bytesRead = 0n }`.
pub(super) struct Pages<R> {
    pub(super) input: R,
    pub(super) bytes_read: u64,
    pub(super) expected: Option<(u32, u32)>,
}

/// What:
/// Forward each read and count what the underlying stream actually returned.
/// Why:
/// An interrupted or truncated page may already have consumed some bytes.
/// In TypeScript,
/// `const n = input.read(buffer); bytesRead += BigInt(n); return n`.
impl<R: Read> Read for Pages<R> {
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        let bytes = self.input.read(buffer)?;
        self.bytes_read = self.bytes_read.saturating_add(bytes as u64);
        return Ok(bytes);
    }
}

impl<R: Read> Pages<R> {
    /// No input is consumed until the first page request.
    pub(super) fn new(input: R) -> Self {
        return Self {
            input,
            bytes_read: 0,
            expected: None,
        };
    }

    /// Check continuity separately so a seek can inspect a page in isolation.
    pub(super) fn next(&mut self) -> io::Result<Page> {
        let page = Page::read(self)?;
        if let Some((stream, next)) = self.expected {
            if stream != page.serial {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "Interleaved Ogg streams are unsupported",
                ));
            }
            if page.first || page.sequence != next {
                return Err(invalid("Ogg page sequence is discontinuous"));
            }
        } else if !page.first || page.continued {
            return Err(invalid("Ogg input does not begin a logical stream"));
        }
        // Sequence numbers wrap after the largest unsigned 32-bit value.
        self.expected = Some((page.serial, page.sequence.wrapping_add(1)));
        return Ok(page);
    }
}

impl Page {
    /// What:
    /// Read fixed-width fields as little-endian integers and verify one page.
    /// Why:
    /// The stream's one-byte segment count bounds the body allocation,
    /// independently of any packet lengths or timestamps.
    /// In TypeScript,
    /// `readExactly(header); const fields = new DataView(header.buffer)`.
    pub(super) fn read(input: &mut impl Read) -> io::Result<Self> {
        let mut header = [0u8; HEADER_BYTES];
        // read_exact loops across short reads and rejects EOF, including a missing final page.
        input.read_exact(&mut header)?;
        if &header[..4] != b"OggS" || header[4] != 0 {
            return Err(invalid("Ogg capture pattern or page version is invalid"));
        }
        let flags = header[5];
        if flags & !(CONTINUED | START | END) != 0 {
            return Err(invalid("Ogg page has reserved flags set"));
        }
        // Each range has the exact width of its integer in the fixed-size header.
        let granule = i64::from_le_bytes(header[6..14].try_into().expect("granule width"));
        let serial = u32::from_le_bytes(header[14..18].try_into().expect("serial width"));
        let sequence = u32::from_le_bytes(header[18..22].try_into().expect("sequence width"));
        let stored_crc = u32::from_le_bytes(header[22..26].try_into().expect("checksum width"));
        let mut laces = vec![0; usize::from(header[26])];
        input.read_exact(&mut laces)?;
        let size = laces.iter().map(|&n| return usize::from(n)).sum();
        let mut body = vec![0; size];
        input.read_exact(&mut body)?;
        header[22..26].fill(0);
        if checksum(&[&header, &laces, &body]) != stored_crc {
            return Err(invalid("Ogg page checksum mismatch"));
        }
        return Ok(Self {
            first: flags & START != 0,
            serial,
            sequence,
            continued: flags & CONTINUED != 0,
            last: flags & END != 0,
            granule,
            laces,
            body,
        });
    }
}
