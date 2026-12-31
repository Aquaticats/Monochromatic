// SPDX-License-Identifier: LGPL-3.0-or-later
//! Find MPEG Layer III packet boundaries without an external decoder.
//! Adapted on 2026-12-31 from FFmpeg n9.1 `libavformat/mp3dec.c`,
//! copyright (c) 2003 Fabrice Bellard.
//! Supported MPEG version,
//! rate and frame
//! size come directly from the same Rust header parser used by the decoder.

/// What:
/// distinguish MPEG audio frames from metadata frames.
/// Why:
/// a later Xing frame never contributes a packet of silence to the playback timeline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firstHeader, metadata, HEADER } from "./mp3_timing";
/// ```
use super::timing::{
    self,
    HEADER,
};
/// What:
/// the Rust decoder exposes Layer III header parsing independently of synthesis.
/// Why:
/// a seek can inspect a frame's timing and size without decoding the samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FrameHeader, MpegVersion } from "rusty_mp3/header";
/// ```
use rusty_mp3::header::{
    FrameHeader,
    MpegVersion,
};
/// What:
/// read from the caller's existing buffered source.
/// Why:
/// sequential playback,
/// local files and partial storage share one framing routine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::io::{
    self,
    BufRead,
    BufReader,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// ISO MPEG-1 Layer III uses 144 bytes per bit-rate unit divided by sample rate,
/// at up to 320 kbit/s and down to 32 kHz,
/// plus one possible padding byte.
/// MPEG-2.5 allows 160 kbit/s at 8 kHz with half the multiplier,
/// giving the same maximum.
const MAX_FRAME: usize = 144 * 320_000 / 32_000 + 1;

/// What:
/// stream properties that must remain stable for the life of the output device.
/// Why:
/// packet bitrate and padding may vary even in a single track,
/// so they stay per packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Layout = { rate: number, channels: number, samples: bigint, maxPacket: bigint, reservoir: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub(super) struct Layout {
    /// Output frames per second.
    pub rate: u32,
    /// One sample for mono,
    /// two samples for stereo.
    pub channels: u16,
    /// Samples per channel in a single MPEG packet.
    pub samples: u64,
    /// Largest possible packet at this clock,
    /// including the optional padding byte.
    pub max_packet: u64,
    /// MPEG-1 uses a nine-bit reservoir pointer.
    /// Lower rates use eight bits.
    pub reservoir: usize,
    /// Number of even the smallest packets sufficient to refill the reservoir after a seek.
    pub lookback: u64,
}

/// Use the validated version and sample rate to bound compressed packets.
impl Layout {
    /// Compute the maximum wire size for this version and clock even when bitrate varies.
    pub(super) fn new(header: &FrameHeader) -> Self {
        let samples = header.version.samples_per_frame() as u64;
        let original_version = header.version == MpegVersion::V1;
        // The decoder tables exclude free-format streams and reserved bitrates.
        let rates = if original_version {
            rusty_mp3::tables::BITRATE_V1_L3
        } else {
            rusty_mp3::tables::BITRATE_V2_L3
        };
        // Header indices 1 through 14 cover the standard bitrates in kbit/s.
        let size = |index: usize| {
            return samples * u64::from(rates[index]) * 1000 / (8 * u64::from(header.sample_rate));
        };
        let max_packet = size(14) + 1;
        let reservoir = if original_version { 511 } else { 255 };
        // Allow for the 16-bit CRC even when the first observed packet has none.
        let overhead = HEADER + 2 + header.side_info_len();
        let minimum = (size(1) as usize).saturating_sub(overhead).max(1);
        return Self {
            rate: header.sample_rate,
            channels: header.channel_mode.channels() as u16,
            samples,
            max_packet,
            reservoir,
            lookback: reservoir.div_ceil(minimum) as u64,
        };
    }

    /// MPEG versions have disjoint sample rates,
    /// so the rate also checks granule count.
    fn accepts(
        self,
        header: &FrameHeader,
    ) -> bool {
        return header.sample_rate == self.rate
            && header.channel_mode.channels() == usize::from(self.channels);
    }
}

/// The protected bit reserves a 16-bit CRC following the MPEG header.
pub(super) fn side_start(header: &FrameHeader) -> usize {
    return HEADER + if header.crc_protected { 2 } else { 0 };
}

/// The reservoir carries only main data,
/// excluding headers,
/// checksums and side information.
pub(super) fn main_start(header: &FrameHeader) -> usize {
    return side_start(header) + header.side_info_len();
}

/// What:
/// one bounded frame plus the number of its bytes that have arrived.
/// Why:
/// if a request for a removable drive is interrupted,
/// retry exactly the missing suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Frames = { data: Uint8Array, filled: number, offset: bigint, layout: Layout };
/// ```
pub(super) struct Frames {
    /// Scratch storage is reused for every frame.
    data: [u8; MAX_FRAME],
    /// Length of the known prefix of the current frame.
    filled: usize,
    /// Absolute byte address of the first byte in the buffer.
    pub offset: u64,
    /// Output format and packet bounds.
    pub layout: Layout,
    /// Repeated frame headers have identical wire lengths and side information sizes.
    cached: ([u8; HEADER], FrameHeader, usize),
}

/// Return a parsed frame only when its side information fits the encoded packet.
pub(super) fn parse(prefix: [u8; HEADER]) -> Option<FrameHeader> {
    // Precheck the sync and layer bits before asking the decoder to describe the packet.
    if prefix[0] != 0xff || prefix[1] & 0xe6 != 0xe2 {
        return None;
    }
    let header = FrameHeader::parse(prefix).ok()?;
    // One or more bytes contribute to the reservoir, bounding seek history storage.
    if !(main_start(&header) + 1..=MAX_FRAME).contains(&header.frame_size()) {
        return None;
    }
    return Some(header);
}

/// A source is borrowed only during a read or seek.
/// The frame buffer owns no second handle.
impl Frames {
    /// A format must start right after its ID3 tags.
    /// A sync inside another format cannot claim it.
    pub fn open<R: Read + Seek>(
        input: &mut R,
        origin: u64,
    ) -> io::Result<Option<(Self, FrameHeader)>> {
        let (offset, prefix) = super::first_after_id3(input, origin)?;
        let Some(header) = parse(prefix) else {
            return Ok(None);
        };
        let mut frames = Self {
            data: [0; MAX_FRAME],
            filled: HEADER,
            offset,
            layout: Layout::new(&header),
            cached: (prefix, header.clone(), header.frame_size()),
        };
        frames.data[..HEADER].copy_from_slice(&prefix);
        if !frames.fill(input, header.frame_size())? {
            return Ok(None);
        }
        return Ok(Some((frames, header)));
    }

    /// Bytes of the current frame.
    /// Only a fully read packet reaches the decoder.
    pub fn packet(&self) -> &[u8] {
        return &self.data[..self.filled];
    }

    /// What:
    /// recognize a complete frame in the caller's current read-ahead window.
    /// Why:
    /// decode directly from that slice when available.
    /// Split packets and interruptions
    /// still use the resumable buffer.
    /// All four header bytes must match to reuse a parse.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const header = prefix === cached.prefix ? cached.header : parse(prefix);
    /// if (buffer.length >= header.size) decode(buffer.subarray(0, header.size));
    /// ```
    pub fn buffered(
        &mut self,
        bytes: &[u8],
    ) -> Option<(FrameHeader, usize)> {
        if self.filled != 0 {
            return None;
        }
        let &prefix = bytes.first_chunk::<HEADER>()?;
        if prefix != self.cached.0 {
            let header = parse(prefix).filter(|h| return self.layout.accepts(h))?;
            let length = header.frame_size();
            self.cached = (prefix, header, length);
        }
        let (_, header, length) = &self.cached;
        let packet = bytes.get(..*length)?;
        if packet[side_start(header)] == 0 && timing::metadata(packet, header).is_some() {
            // The ordinary reader skips any unexpected metadata packets.
            return None;
        }
        return Some((header.clone(), *length));
    }

    /// Return the handle to a previously observed frame offset.
    pub fn seek<R: Seek>(
        &mut self,
        input: &mut R,
        offset: u64,
    ) -> io::Result<()> {
        input.seek(SeekFrom::Start(offset))?;
        self.offset = offset;
        self.filled = 0;
        return Ok(());
    }

    /// What:
    /// walk a run of equal-sized packets already present in the caller's buffer.
    /// Why:
    /// before the reservoir window,
    /// seeking only needs the number of audio packets
    /// and their lengths.
    /// Copying every payload and reparsing an identical header
    /// was slower than the previous player on a Tensor G1 efficiency core.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// while (count < limit && sameHeader(next) && !metadata(next)) advance(packetBytes);
    /// ```
    pub fn skip_buffered<R: Read>(
        &mut self,
        input: &mut BufReader<R>,
        limit: u64,
    ) -> io::Result<u64> {
        // Held readers have no lookahead and short reads can leave a partial packet.
        // Both must use the ordinary incremental packet path.
        if self.filled != 0 || input.capacity() == 0 {
            return Ok(0);
        }
        let bytes = input.fill_buf()?;
        let Some(&prefix) = bytes.first_chunk::<HEADER>() else {
            return Ok(0);
        };
        let Some(header) = parse(prefix).filter(|h| return self.layout.accepts(h)) else {
            return Ok(0);
        };
        let size = header.frame_size();
        let side = side_start(&header);
        let mut count = 0;
        for packet in bytes.chunks_exact(size) {
            // A bitrate change or padding change ends the run at the exact next header.
            if count == limit
                || !packet.starts_with(&prefix)
                || (packet[side] == 0 && timing::metadata(packet, &header).is_some())
            {
                break;
            }
            count += 1;
        }
        // Every counted packet fits fully inside the current buffer.
        let skip = count as usize * size;
        self.offset = self.offset.checked_add(skip as u64).ok_or_else(|| {
            return io::Error::new(ErrorKind::InvalidData, "MP3 packet offset overflow");
        })?;
        input.consume(skip);
        return Ok(count);
    }

    /// Fill only a known frame prefix.
    /// Preserve successful short reads across errors.
    fn fill<R: Read>(
        &mut self,
        input: &mut R,
        size: usize,
    ) -> io::Result<bool> {
        while self.filled < size {
            match input.read(&mut self.data[self.filled..size]) {
                Ok(0) => return Ok(false),
                Ok(count) => self.filled += count,
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        return Ok(true);
    }

    /// Move by bytes that have already been read and checked.
    pub fn consume(&mut self) -> io::Result<()> {
        return self.advance(self.filled);
    }

    /// Advance the common byte address after decoding from either source.
    pub fn advance(
        &mut self,
        count: usize,
    ) -> io::Result<()> {
        self.offset = self.offset.checked_add(count as u64).ok_or_else(|| {
            return io::Error::new(ErrorKind::InvalidData, "MP3 packet offset overflow");
        })?;
        self.filled = 0;
        return Ok(());
    }

    /// Keep a possible sync prefix when the preceding packet was damaged.
    fn resync(&mut self) -> io::Result<()> {
        // A sync needs an all-ones first byte. Consume at least one byte on every retry.
        let skip = self.data[1..HEADER]
            .iter()
            .position(|&b| return b == 0xff)
            .map_or(HEADER, |index| return index + 1);
        self.data.copy_within(skip..HEADER, 0);
        self.filled = HEADER - skip;
        self.offset = self.offset.checked_add(skip as u64).ok_or_else(|| {
            return io::Error::new(ErrorKind::InvalidData, "MP3 sync position overflow");
        })?;
        return Ok(());
    }

    /// Read an audio packet while ignoring an embedded metadata frame or a trailing tag.
    pub fn next<R: Read>(
        &mut self,
        input: &mut R,
    ) -> io::Result<Option<FrameHeader>> {
        while self.fill(input, HEADER)? {
            let prefix = [self.data[0], self.data[1], self.data[2], self.data[3]];
            if prefix.starts_with(b"TAG") || prefix == *b"APET" || prefix.starts_with(b"ID3") {
                return Ok(None);
            }
            let Some(header) =
                parse(prefix).filter(|candidate| return self.layout.accepts(candidate))
            else {
                // Drop only the damaged prefix, allowing later independent frames to play.
                self.resync()?;
                continue;
            };
            if !self.fill(input, header.frame_size())? {
                // As in the previous player, an incomplete final packet is never synthesized.
                return Ok(None);
            }
            if self.data[side_start(&header)] == 0
                && timing::metadata(self.packet(), &header).is_some()
            {
                self.consume()?;
                continue;
            }
            return Ok(Some(header));
        }
        return Ok(None);
    }
}
