// SPDX-License-Identifier: LGPL-3.0-or-later
//! Sequential EBML element headers and bounded fields for Matroska.
//! EBML stores a width marker in each identifier and length.
//! Based on FFmpeg n9.1 libavformat/matroskadec.c,
//! ebml_read_num and ebml_parse.
//! Copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.

/// What:
///     Import the standard byte-reading and positioning operations.
/// Why:
///     Large pictures,
///     cues and unrelated tracks can be skipped without allocating buffers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ErrorKind, type Read, type Seek } from "io";
/// ```
use std::io::{
    self,
    BufReader,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Reuse the same width and marker interpretation as Matroska block lacing.
use crate::matroska_block::read_vint;

/// Malformed element boundaries or values prevent safe decoding of this file.
pub(super) fn invalid(reason: &'static str) -> io::Error {
    return io::Error::new(ErrorKind::InvalidData, reason);
}

/// A different demuxer may support this valid container feature.
pub(super) fn unsupported(reason: &'static str) -> io::Error {
    return io::Error::new(ErrorKind::Unsupported, reason);
}

/// What:
///     A parsed element points to the byte just past its payload.
/// Why:
///     The absolute limit applies to every child.
///     Only Segment and Cluster can be open-ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Element = { id: number, end?: bigint };
/// ```
#[derive(Clone, Copy)]
pub struct Element {
    /// Includes the marker bit as in FFmpeg's Matroska identifier table.
    pub id: u32,
    /// Absent if all data bits in the EBML size field were set.
    pub end: Option<u64>,
}

/// Checked conversion from a possibly open-ended container to a sized field.
impl Element {
    /// Reject indefinite lengths wherever the caller needs a finite boundary.
    pub fn limit(self) -> io::Result<u64> {
        return self.end.ok_or_else(|| {
            return invalid("Unexpected unknown-size Matroska element");
        });
    }
}

/// Source cursor and count of bytes actually read.
/// Skipped media never enters that count.
pub struct Input<R> {
    /// A held reader,
    /// file or in-memory source supplied by the player.
    pub(super) source: BufReader<R>,
    /// Current absolute offset,
    /// updated without querying the underlying file for each field.
    pub(super) at: u64,
    /// Bytes delivered by reads,
    /// excluding seeks.
    pub(super) read: u64,
    /// Bounded header work during duration and seek queries only.
    pub(super) budget: Option<u64>,
}

/// EBML variable integers use one through eight bytes,
/// per RFC 8794 section 4.
const MAX_WIDTH: usize = size_of::<u64>();
/// One bit per byte is spent encoding the integer's width.
const PAYLOAD_BITS: u32 = u8::BITS - 1;

/// Read elements without letting any child escape its parent.
impl<R: Read + Seek> Input<R> {
    /// Open a buffered cursor at the current byte position for metadata readers.
    /// The caller owns the input and may start at an offset within another file.
    /// After an I/O failure the handle may have moved.
    /// Discard this cursor on error.
    pub fn open(mut source: R) -> io::Result<Self> {
        let at = source.stream_position()?;
        return Ok(Self {
            source: BufReader::new(source),
            at,
            read: 0,
            budget: None,
        });
    }

    /// Current absolute byte offset,
    /// excluding bytes buffered for future reads.
    pub fn position(&self) -> u64 {
        return self.at;
    }

    /// Reposition within the buffer when possible,
    /// including jumps back to a recent packet.
    pub fn jump(
        &mut self,
        offset: u64,
    ) -> io::Result<()> {
        let delta = i128::from(offset) - i128::from(self.at);
        if let Ok(distance) = i64::try_from(delta) {
            self.source.seek_relative(distance)?;
        } else {
            self.source.seek(SeekFrom::Start(offset))?;
        }
        self.at = offset;
        return Ok(());
    }

    /// A failed underlying seek may have moved the source without returning a position.
    pub(super) fn restore(
        &mut self,
        offset: u64,
    ) -> io::Result<()> {
        self.source.seek(SeekFrom::Start(offset))?;
        self.at = offset;
        return Ok(());
    }

    /// Bound lookup work even in open-ended clusters where the first ID byte is optional.
    pub(super) fn charge(
        &mut self,
        length: u64,
    ) -> io::Result<()> {
        if let Some(allowance) = &mut self.budget {
            let Some(left) = allowance.checked_sub(length) else {
                *allowance = 0;
                return Err(unsupported(
                    "Matroska search exceeds the bounded read window",
                ));
            };
            *allowance = left;
        }
        return Ok(());
    }

    /// Check the absolute end before performing a read,
    /// even if the caller supplies the buffer.
    pub fn fill(
        &mut self,
        bytes: &mut [u8],
        limit: Option<u64>,
    ) -> io::Result<()> {
        let length = bytes.len() as u64;
        self.charge(length)?;
        let Some(after) = self.at.checked_add(length) else {
            return Err(invalid("Matroska byte position overflow"));
        };
        if let Some(end) = limit
            && after > end
        {
            return Err(invalid("Matroska field exceeds its parent"));
        }
        self.source.read_exact(bytes)?;
        self.read = self.read.saturating_add(length);
        self.at = after;
        return Ok(());
    }

    /// Skip an already checked payload or its remaining bytes,
    /// without reading its contents.
    pub fn skip(
        &mut self,
        end: u64,
    ) -> io::Result<()> {
        if end < self.at {
            return Err(invalid("Matroska element was overread"));
        }
        if self.at != end {
            self.jump(end)?;
        }
        return Ok(());
    }

    /// What:
    ///     Complete an integer from its first byte and decode the variable-width marker.
    /// Why:
    ///     The ID keeps the marker while the size uses only the data bits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const width = Math.clz32(first) - 23;
    /// const data = readVint([first, ...read(width - 1)]);
    /// ```
    fn number(
        &mut self,
        first: u8,
        limit: Option<u64>,
    ) -> io::Result<(u64, u32)> {
        // A single-byte VINT needs no more input. The ID reader restores
        // the marker, whereas a size or track number keeps just the payload.
        if first & 0x80 != 0 {
            return Ok((u64::from(first & 0x7f), 1));
        }
        if first == 0 {
            return Err(invalid("Missing Matroska integer width marker"));
        }
        let width = first.leading_zeros() as usize + 1;
        let mut bytes = [0; MAX_WIDTH];
        bytes[0] = first;
        self.fill(&mut bytes[1..width], limit)?;
        return read_vint(&mut &bytes[..width]);
    }

    /// Read one child header.
    /// EOF is valid only at a known boundary or in an open-ended parent.
    pub fn next(
        &mut self,
        limit: Option<u64>,
    ) -> io::Result<Option<Element>> {
        if limit == Some(self.at) {
            return Ok(None);
        }
        let mut head = [0];
        // With an unknown end, a zero-byte read before a new ID means normal EOF.
        if limit.is_none() {
            self.charge(1)?;
            loop {
                match self.source.read(&mut head) {
                    Ok(0) => return Ok(None),
                    Ok(_) => break,
                    Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                    Err(error) => return Err(error),
                }
            }
            self.at = self.at.checked_add(1).ok_or_else(|| {
                return invalid("Matroska byte position overflow");
            })?;
            self.read = self.read.saturating_add(1);
        } else {
            self.fill(&mut head, limit)?;
        }
        let (code, width) = self.number(head[0], limit)?;
        if width > size_of::<u32>() as u32 {
            return Err(invalid("Matroska identifier exceeds four bytes"));
        }
        let id = code as u32 | (1_u32 << (PAYLOAD_BITS * width));
        self.fill(&mut head, limit)?;
        let (size, size_width) = self.number(head[0], limit)?;
        // All ones is EBML's unknown-length sentinel, independent of the field width.
        let end = if size == (1_u64 << (PAYLOAD_BITS * size_width)) - 1 {
            None
        } else {
            let Some(finish) = self.at.checked_add(size) else {
                return Err(invalid(
                    "Matroska element size overflows the input position",
                ));
            };
            if let Some(parent) = limit
                && finish > parent
            {
                return Err(invalid("Matroska child exceeds its parent"));
            }
            Some(finish)
        };
        return Ok(Some(Element {
            id,
            end,
        }));
    }

    /// Read a big-endian integer with optional sign extension for DiscardPadding.
    pub fn integer(
        &mut self,
        end: u64,
        signed: bool,
    ) -> io::Result<u64> {
        let size = end
            .checked_sub(self.at)
            .ok_or_else(|| return invalid("Matroska integer already overread"))?;
        if size > MAX_WIDTH as u64 {
            return Err(invalid("Matroska integer exceeds eight bytes"));
        }
        let mut bytes = [0; MAX_WIDTH];
        let first = MAX_WIDTH - size as usize;
        self.fill(&mut bytes[first..], Some(end))?;
        if signed && size != 0 && bytes[first] & 0x80 != 0 {
            bytes[..first].fill(u8::MAX);
        }
        return Ok(u64::from_be_bytes(bytes));
    }

    /// Return a small known-width payload,
    /// such as an identifier string or a float.
    pub(super) fn field<const N: usize>(
        &mut self,
        end: u64,
    ) -> io::Result<[u8; N]> {
        if end - self.at != N as u64 {
            return Err(invalid("Unexpected Matroska field width"));
        }
        let mut bytes = [0; N];
        self.fill(&mut bytes, Some(end))?;
        return Ok(bytes);
    }
}
