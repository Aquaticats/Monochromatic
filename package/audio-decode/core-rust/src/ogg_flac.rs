// SPDX-License-Identifier: LGPL-3.0-or-later
//! FLAC in Ogg mapping 1.0.
//! Each packet after the metadata contains one
//! FLAC frame.
//! A page's granule is the total number of sample frames through
//! its last completed packet.
//! The Ogg reader validates serials,
//! sequence and CRC.
//! Adapted from FFmpeg n9.1 libavformat/oggparseflac.c (copyright 2005
//! Matthieu CASTET) and the Ogg mapping in RFC 9639 section 10.

/// What:
/// share the native FLAC decoder and the Ogg page parser with the other transports.
/// Why:
/// both their framing checks still apply,
/// including the FLAC frame checksum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StreamInfo, frameHeader } from "./flac";
/// import { assemble } from "./ogg_vorbis";
/// ```
use crate::{
    flac::{
        StreamInfo,
        frame_header,
    },
    ogg::page::{
        Page,
        Pages,
        invalid,
    },
    ogg_vorbis::assemble,
    playback::{
        Opened,
        Track,
    },
};
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Granule positioning is independent of the marker and packet parsing.
#[path = "ogg_flac_seek.rs"]
mod seek;

/// Ogg-FLAC mapping identifier.
/// Native FLAC has a different,
/// lowercase signature.
pub(crate) const MARKER: &[u8] = b"\x7fFLAC";

/// What:
/// immutable stream parameters and the first Vorbis comment block.
/// Why:
/// File details and playback must accept the same metadata layouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { info: parseStreamInfo(header), comment: metadata[0] };
/// ```
pub(crate) fn headers<R: Read>(
    pages: &mut Pages<R>,
    id: &Page,
) -> io::Result<(StreamInfo, Vec<u8>)> {
    // The 51-byte identification packet is the only packet on the first page.
    // It contains a version, a big-endian header packet count, the native FLAC
    // marker and the complete STREAMINFO metadata block.
    if id.last
        || id.granule != 0
        || id.laces != [51]
        || !id.body.starts_with(MARKER)
        || id.body[5..7] != [1, 0]
        || &id.body[9..17] != b"fLaC\x00\x00\x00\x22"
    {
        return Err(invalid("invalid Ogg FLAC identification packet"));
    }
    let info = StreamInfo::read(&id.body[17..])?;
    let count = u16::from_be_bytes([id.body[7], id.body[8]]);
    let mut read = 0_u16;
    let mut partial = Vec::new();
    let mut comment = None;
    loop {
        let page = pages.next()?;
        if page.last || page.laces.is_empty() {
            return Err(invalid("missing Ogg FLAC metadata"));
        }
        let mut complete = assemble(&page, &mut partial)?.into_iter();
        if page.granule != 0 && !(complete.len() == 0 && page.granule == -1) {
            return Err(invalid("nonzero Ogg FLAC metadata granule"));
        }
        while let Some(packet) = complete.next() {
            let Some(&[tag, a, b, c]) = packet.first_chunk::<4>() else {
                return Err(invalid("short FLAC metadata block"));
            };
            let size = u32::from_be_bytes([0, a, b, c]) as usize;
            if packet.len() != 4 + size || matches!(tag & 127, 0 | 127) {
                return Err(invalid("invalid FLAC metadata type or size"));
            }
            let Some(next_read) = read.checked_add(1) else {
                return Err(invalid("Ogg FLAC header count overflow"));
            };
            read = next_read;
            let last = tag & 128 != 0;
            if count != 0 && last != (read == count) {
                return Err(invalid("inconsistent Ogg FLAC header count"));
            }
            if comment.is_none() {
                if tag & 127 != 4 {
                    return Err(invalid("Ogg FLAC requires a Vorbis comment header"));
                }
                comment = Some(packet);
            }
            if last {
                if !partial.is_empty() || complete.len() != 0 {
                    return Err(invalid("Ogg FLAC audio must start on a new page"));
                }
                return Ok((info, comment.expect("first comment block was checked")));
            }
        }
    }
}

/// Frame bytes stay cached only for the current verified page.
struct Packet {
    bytes: Vec<u8>,
    start: u64,
    end: u64,
}

/// A positioned Ogg stream.
/// Whole and held inputs use the same packet decoder.
pub struct Playback<R> {
    pages: Pages<R>,
    info: StreamInfo,
    /// Position and serial after the last header page.
    start: u64,
    expected: (u32, u32),
    /// Furthest requested position and the end of the current page,
    /// both in frames.
    target: u64,
    through: u64,
    duration: Option<u64>,
    /// The file end is queried only for complete input.
    file_end: Option<u64>,
    next_byte: u64,
    first_page_bytes: u64,
    first_page_frames: u64,
    /// Preserve only unfinished packet bytes across pages.
    partial: Vec<u8>,
    packets: Vec<Packet>,
    cursor: usize,
    last: bool,
    largest: u64,
    pending: Option<Vec<f32>>,
}

/// The shared Ogg dispatcher has already verified the first page.
pub(crate) fn probe<R: Read + Seek>(
    mut pages: Pages<R>,
    id: Page,
    origin: u64,
    complete: bool,
) -> io::Result<Opened<R>> {
    let info = match headers(&mut pages, &id) {
        Ok((info, _)) => info,
        Err(error) => return crate::ogg_vorbis::recover(pages.input, origin, error),
    };
    let Some(start) = origin.checked_add(pages.bytes_read) else {
        return Err(invalid("Ogg FLAC position overflow"));
    };
    let mut player = Box::new(Playback {
        expected: pages.expected.expect("verified header stream"),
        start,
        pages,
        info,
        target: 0,
        through: 0,
        duration: (info.total != 0).then_some(info.total),
        file_end: None,
        next_byte: start,
        first_page_bytes: 0,
        first_page_frames: 0,
        partial: Vec::new(),
        packets: Vec::new(),
        cursor: 0,
        last: false,
        largest: 0,
        pending: None,
    });
    if let Err(error) = player.prime(complete) {
        return crate::ogg_vorbis::recover(player.pages.input, origin, error);
    }
    return Ok(Opened::Ready(Box::new(Track::OggFlac(player))));
}

impl<R: Read + Seek> Playback<R> {
    /// Verify a complete packet before the host commits to this reader.
    fn prime(
        &mut self,
        complete: bool,
    ) -> io::Result<()> {
        let first = self.next_chunk()?;
        if first.is_empty() {
            return Err(invalid("Ogg FLAC contains no audio"));
        }
        self.pending = Some(first);
        self.first_page_bytes = self.next_byte - self.start;
        self.first_page_frames = self.through;
        if complete {
            self.inspect_tail()?;
        }
        return Ok(());
    }

    /// Preserve the current decoded page until the next page has passed checksum validation.
    fn advance(&mut self) -> io::Result<()> {
        let before = self.pages.bytes_read;
        let page = match self.pages.next() {
            Ok(value) => value,
            Err(error) => {
                if error.kind() == ErrorKind::WouldBlock {
                    self.pages.input.seek(SeekFrom::Start(self.next_byte))?;
                }
                return Err(error);
            }
        };
        let Some(next_byte) = self.next_byte.checked_add(self.pages.bytes_read - before) else {
            return Err(invalid("Ogg page position overflow"));
        };
        self.next_byte = next_byte;
        let completed = assemble(&page, &mut self.partial)?;
        self.packets.clear();
        self.cursor = 0;
        for bytes in completed {
            let frame = frame_header(&bytes, self.info.bits_per_sample)?;
            let start = self.through;
            let Some(end) = start.checked_add(u64::from(frame.samples)) else {
                return Err(invalid("Ogg FLAC sample overflow"));
            };
            if let Some(length) = self.duration {
                if end > length {
                    return Err(invalid("Ogg FLAC frames exceed the stream duration"));
                }
            }
            self.largest = self.largest.max(bytes.len() as u64);
            self.packets.push(Packet {
                bytes,
                start,
                end,
            });
            self.through = end;
        }
        // A page spanning part of a packet has no completed sample position.
        if self.packets.is_empty() && !page.last {
            if page.granule != -1 {
                return Err(invalid("Ogg FLAC fragment has a granule"));
            }
        } else if u64::try_from(page.granule).ok() != Some(self.through) {
            return Err(invalid("Ogg FLAC granule disagrees with the audio packets"));
        }
        if page.last {
            if let Some(end) = self.duration {
                if end != self.through {
                    return Err(invalid("Ogg FLAC duration mismatch"));
                }
            }
            self.duration = Some(self.through);
            self.last = true;
        }
        return Ok(());
    }

    /// Original output rate from STREAMINFO.
    pub fn rate(&self) -> u32 {
        return self.info.sample_rate;
    }
    /// Number of interleaved channels.
    pub fn channels(&self) -> u16 {
        return self.info.channels;
    }
    /// Use the original sample count if present,
    /// otherwise the final page granule.
    pub fn duration_secs(&self) -> f64 {
        return self.duration.unwrap_or_default() as f64 / f64::from(self.rate());
    }
    /// Largest complete packet encountered so far.
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.largest;
    }

    /// Decode one FLAC frame.
    /// A position within the frame trims its leading samples.
    ///
    /// # Errors
    ///
    /// Reports storage failures,
    /// corrupt Ogg pages and invalid FLAC frames.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        if let Some(first) = self.pending.take() {
            return Ok(first);
        }
        loop {
            if let Some(packet) = self.packets.get(self.cursor) {
                self.cursor += 1;
                if self.target >= packet.end {
                    continue;
                }
                return self.info.decode_packet(
                    &packet.bytes,
                    self.target.saturating_sub(packet.start),
                    0,
                );
            }
            if self.last {
                return Ok(Vec::new());
            }
            if let Some(end) = self.duration {
                if self.target >= end {
                    return Ok(Vec::new());
                }
            }
            self.advance()?;
        }
    }
}

#[cfg(test)]
#[path = "ogg_flac_tests.rs"]
mod tests;
