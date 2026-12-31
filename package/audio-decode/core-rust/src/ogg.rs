// SPDX-License-Identifier: LGPL-3.0-or-later
//! Ogg Opus packet reader for one mono or stereo logical stream.
//! It stops at the first end-of-stream page and requires an intact sequence.
//! Seeking is available on seekable inputs.
//! The caller handles decoder pre-roll.
//!
//! Adapted 2026-12-31 from FFmpeg n9.1 libavformat/oggdec.c ogg_packet
//! and libavformat/oggparseopus.c opus_packet.
//! Copyright (C) 2005 Michael Ahlberg and Måns Rullgård (MIT).
//! Copyright (c) 2012 Nicolas George (LGPL-2.1-or-later).
//! See NOTICE.md for the terms.
//! Use RFC 7845 section 4 for one-page offsets and whole-packet trimming.

/// Validate a joined file separately from the usual one-window tail probe.
#[path = "ogg_chain.rs"]
mod chain;
#[path = "ogg_header.rs"]
mod header;
/// Original container duration and comments for File details.
#[path = "ogg_metadata.rs"]
mod metadata;
pub use metadata::Description;
#[path = "ogg_page.rs"]
pub(crate) mod page;
#[path = "ogg_page_seek.rs"]
pub(crate) mod page_seek;
#[path = "ogg_seek.rs"]
mod seek;

use crate::opus::RATE;
pub use header::OpusHeader;
use oxideav_opus::{
    MAX_AUDIO_PACKET_BYTES_PER_STREAM,
    MAX_FRAME_BYTES,
    OpusPacket,
    OpusTocByte,
};
use page::{
    Page,
    Pages,
    invalid,
};
use std::collections::VecDeque;
use std::io::{
    self,
    Read,
};

/// What:
/// A compressed packet and the exact frame range to keep after decoding.
/// Why:
/// Even a packet with no audible frames affects the decoder's prediction history.
/// All counts are per channel at 48 kHz,
/// independent of the output layout.
/// In TypeScript,
/// `type Packet = { data: Uint8Array, startFrame: bigint, decodedFrames: number, trimStart: number, trimEnd: number }`.
#[derive(Debug, PartialEq, Eq)]
pub struct Packet {
    /// Complete Opus packet,
    /// with the Ogg page framing removed.
    pub data: Vec<u8>,
    /// Absolute PCM position immediately before the first kept frame.
    /// A cropped stream can start above zero.
    /// Fully discarded packets
    /// leave the position unchanged.
    /// Subtract the initial value for elapsed time.
    pub start_frame: u64,
    /// Full decoder output frame count before either trim.
    pub decoded_frames: u32,
    /// Frames to discard at the beginning,
    /// already including this packet's pre-skip.
    pub trim_start: u32,
    /// Frames to discard at the end.
    /// The two discard ranges never overlap.
    pub trim_end: u32,
}

impl Packet {
    /// What:
    /// Verify Opus frame packing before trusting the packet duration.
    /// Why:
    /// A broken time field in one packet would shift the entire page.
    /// In TypeScript,
    /// `duration = frameCount * frameTenthsMs * rate / 10000`.
    pub(crate) fn frames(data: &[u8]) -> io::Result<u32> {
        // RFC 6716 section 3.2.5 caps the packet at 120 ms, or 1,200 tenths.
        const TENTHS_PER_SECOND: u32 = 10_000;
        // Code zero packs exactly one frame. Check its byte limit here to avoid a
        // short-lived vector of frame references in the common one-frame case.
        let tenths = match data.split_first() {
            Some((&toc, body)) if toc & 3 == 0 && body.len() <= MAX_FRAME_BYTES => {
                u32::from(OpusTocByte::from_byte(toc).frame_size_tenths_ms)
            }
            _ => {
                let parsed =
                    OpusPacket::parse(data).map_err(|_| return invalid("Invalid Opus packet"))?;
                u32::from(parsed.toc.frame_size_tenths_ms) * parsed.frame_count() as u32
            }
        };
        return Ok(tenths * RATE / TENTHS_PER_SECOND);
    }

    /// Keep the compressed data only when the caller will decode it.
    pub(crate) fn parse(data: Vec<u8>) -> io::Result<Self> {
        let decoded_frames = Self::frames(&data)?;
        // The page timestamp applies to its last finished packet. Time them together.
        return Ok(Self {
            data,
            start_frame: 0,
            decoded_frames,
            trim_start: 0,
            trim_end: 0,
        });
    }
}

/// What:
/// Own the input,
/// one page of finished packets and an unfinished tail.
/// Why:
/// The packet that began on a previous page belongs to the page that ends it.
/// In TypeScript,
/// `class OpusReader { pages; header; partial; ready; clock; ended }`.
pub struct OpusReader<R> {
    pages: Pages<R>,
    header: OpusHeader,
    partial: Vec<u8>,
    ready: VecDeque<Packet>,
    clock: Clock,
    ended: bool,
    /// Header bytes consumed before audio,
    /// independent of the input's initial cursor.
    header_bytes: u64,
    /// Serial and next sequence replace the saved page state on rewind.
    first_expected: (u32, u32),
    /// Seekable readers learn the absolute address on the first reposition.
    audio_start: Option<u64>,
    /// Initial PCM position computed from the first complete packet page.
    first_frame: Option<u64>,
    /// Measured byte length and decoded duration of the first audio page with a packet.
    /// These guide the initial seek probe on files with a regular page cadence.
    first_page_bytes: u64,
    first_page_frames: u64,
    /// Audible frame count,
    /// learned from either linear playback or the tail probe.
    duration: Option<u64>,
    /// Physical end of a complete stream,
    /// only set after checking the tail.
    verified_end: Option<u64>,
}

/// Decoded positions include pre-skip.
/// The audible clock counts kept frames only.
struct Clock {
    previous_granule: Option<u64>,
    audible: u64,
    skip: u32,
}

impl Clock {
    /// What:
    /// Assign all timestamps on one page,
    /// including any final discard.
    /// Why:
    /// RFC 7845 sections 4.4 and 4.5 distinguish cropping from end padding.
    /// On a one-page stream,
    /// a large timestamp means cropping.
    /// A small one
    /// means padding and still must include all of pre-skip.
    /// In TypeScript,
    /// `base = previous ?? max(0n, granule - duration)`.
    fn stamp(
        &mut self,
        page: &Page,
        packets: &mut VecDeque<Packet>,
    ) -> io::Result<()> {
        if packets.is_empty() {
            if page.granule != -1 || page.last {
                return Err(invalid("Ogg page has a position or end without a packet"));
            }
            return Ok(());
        }
        let granule = u64::try_from(page.granule)
            .map_err(|_| return invalid("Ogg audio page has no valid sample position"))?;
        // At most 255 completions of 5,760 frames each fit on one page.
        let duration: u64 = packets
            .iter()
            .map(|packet| return u64::from(packet.decoded_frames))
            .sum();
        let base = match self.previous_granule {
            Some(previous) => previous,
            None => {
                // Work backwards even on the last page when an initial offset exists.
                self.audible = granule.saturating_sub(duration);
                self.audible
            }
        };
        let Some(available) = granule.checked_sub(base) else {
            return Err(invalid("Ogg sample position moved backwards"));
        };
        if available > duration || (!page.last && available != duration) {
            return Err(invalid(
                "Ogg sample position disagrees with packet durations",
            ));
        }
        if page.last && available < u64::from(self.skip) {
            return Err(invalid("Ogg stream ends before Opus pre-skip is complete"));
        }
        // The page's duration bounds available, which therefore fits in a u32.
        let mut keep_through = available as u32;
        for packet in packets {
            let decoded = packet.decoded_frames;
            let usable = keep_through.min(decoded);
            keep_through -= usable;
            packet.start_frame = self.audible;
            packet.trim_start = self.skip.min(usable);
            self.skip -= packet.trim_start;
            packet.trim_end = decoded - usable;
            // The clock cannot exceed the verified signed 64-bit granule.
            self.audible += u64::from(usable - packet.trim_start);
        }
        self.previous_granule = Some(granule);
        return Ok(());
    }
}

impl<R: Read> OpusReader<R> {
    /// What:
    /// Read through the mandatory headers and stop before audio.
    /// Why:
    /// A caller can check the output layout before opening the decoder.
    ///
    /// # Errors
    /// Returns I/O errors,
    /// InvalidData for broken framing and Unsupported
    /// for interleaved streams or channel mappings outside family zero.
    ///
    /// In TypeScript,
    /// `const reader = OpusReader.open(input)`.
    pub fn open(input: R) -> io::Result<Self> {
        return Self::try_open(input).map_err(|(_, error)| return error);
    }

    /// What:
    /// Read only the mandatory headers and return ownership on failure.
    /// Why:
    /// A caller can rewind the same source for another reader.
    /// No seek or file size query is required.
    ///
    /// # Errors
    /// Returns the input at its current position together with the header error.
    ///
    /// In TypeScript,
    /// `const result = tryOpen(input)`.
    pub fn try_open(input: R) -> Result<Self, (R, io::Error)> {
        let mut pages = Pages::new(input);
        let id = match pages.next() {
            Ok(first) => first,
            Err(error) => return Err((pages.input, error)),
        };
        return Self::from_identification(pages, id);
    }

    /// Reuse the complete ID page when choosing between Ogg audio codecs.
    pub(crate) fn from_identification(
        mut pages: Pages<R>,
        id: Page,
    ) -> Result<Self, (R, io::Error)> {
        let header = match header::read(&mut pages, id) {
            Ok(parsed) => parsed,
            Err(error) => return Err((pages.input, error)),
        };
        let clock = Clock {
            previous_granule: None,
            audible: 0,
            skip: u32::from(header.pre_skip),
        };
        return Ok(Self {
            header_bytes: pages.bytes_read,
            first_expected: pages.expected.expect("headers ended on a verified page"),
            audio_start: None,
            first_frame: None,
            first_page_bytes: 0,
            first_page_frames: 0,
            duration: None,
            verified_end: None,
            pages,
            header,
            partial: Vec::new(),
            ready: VecDeque::new(),
            clock,
            ended: false,
        });
    }

    /// Fixed output layout,
    /// input rate,
    /// pre-skip and gain from OpusHead.
    pub fn header(&self) -> &OpusHeader {
        return &self.header;
    }

    /// Borrow the input for cancellation or read-ahead state without moving its cursor.
    pub fn get_ref(&self) -> &R {
        return &self.pages.input;
    }

    /// Recover the source at its current cursor,
    /// which may be beyond buffered packets.
    pub fn into_inner(self) -> R {
        return self.pages.input;
    }

    /// Audible duration learned so far,
    /// without reading from or seeking the source.
    pub fn known_duration_frames(&self) -> Option<u64> {
        return self.duration;
    }

    /// Bytes consumed since opening,
    /// including headers,
    /// buffered packets and partial reads.
    pub fn bytes_read(&self) -> u64 {
        return self.pages.bytes_read;
    }

    /// What:
    /// Assemble through each terminating lace,
    /// including an explicit zero.
    /// Why:
    /// The remainder may span many pages but cannot exceed the single-stream
    /// packet size recommended by RFC 7845 section 6.
    /// In TypeScript,
    /// `if (lace < 255) queue.push(finishPacket())`.
    fn read_page(&mut self) -> io::Result<()> {
        let page = self.pages.next()?;
        if !page.laces.is_empty() && page.continued == self.partial.is_empty() {
            return Err(invalid(
                "Ogg Opus packet continuation does not match its prefix",
            ));
        }
        let mut body = page.body.as_slice();
        let mut packets = VecDeque::with_capacity(page.laces.len());
        for &lace in &page.laces {
            let size = usize::from(lace);
            if self.partial.len() + size > MAX_AUDIO_PACKET_BYTES_PER_STREAM {
                return Err(invalid(
                    "Ogg Opus packet exceeds the single-stream size limit",
                ));
            }
            // The page reader obtained exactly the sum of the segment lengths.
            let (segment, rest) = body.split_at(size);
            body = rest;
            self.partial.extend_from_slice(segment);
            if lace != u8::MAX {
                // Transfer the completed bytes to their packet without a second copy.
                let data = std::mem::take(&mut self.partial);
                packets.push_back(Packet::parse(data)?);
            }
        }
        if page.last && !self.partial.is_empty() {
            return Err(invalid("Final Ogg page ends inside an Opus packet"));
        }
        // Do not expose earlier packets from a page with a broken final timestamp.
        self.clock.stamp(&page, &mut packets)?;
        if let Some(first) = packets.front() {
            if self.first_frame.is_none() {
                let size = page::HEADER_BYTES + page.laces.len() + page.body.len();
                self.first_page_bytes = size as u64;
                self.first_page_frames = (page.granule as u64) - first.start_frame;
            }
            let start = *self.first_frame.get_or_insert(first.start_frame);
            if page.last {
                self.duration = Some(self.clock.audible - start);
            }
        }
        self.ready = packets;
        self.ended = page.last;
        return Ok(());
    }

    /// What:
    /// Return one packet,
    /// including packets consumed entirely by pre-skip.
    /// Why:
    /// The decoder needs the full history to start the first audible frame.
    /// Once drained,
    /// a complete stream returns None without reading beyond its final page.
    ///
    /// # Errors
    /// A read error,
    /// truncated page,
    /// broken packet or inconsistent timestamp ends this reader.
    /// The failing call returns the error and later calls return None.
    ///
    /// In TypeScript,
    /// `const packet = reader.nextPacket()`.
    pub fn next_packet(&mut self) -> io::Result<Option<Packet>> {
        while self.ready.is_empty() && !self.ended {
            // A successful read_page sets the actual end flag. Errors stay terminal.
            self.ended = true;
            self.read_page()?;
        }
        return Ok(self.ready.pop_front());
    }
}

#[cfg(test)]
#[path = "ogg_fixture_tests.rs"]
mod fixture_tests;
#[cfg(test)]
#[path = "ogg_tests.rs"]
mod tests;
