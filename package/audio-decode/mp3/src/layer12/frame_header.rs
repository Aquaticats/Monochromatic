use crate::frame::SUBBANDS;
use crate::header::MpegVersion;
use crate::tables::SAMPLE_RATE;
use crate::{
    Error,
    Result,
};

/// Which of the two subband layers a frame uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// Layer I:
    /// 384 samples per channel per frame.
    I,
    /// Layer II:
    /// 1152 samples per channel per frame (MPEG-1 and MPEG-2 alike).
    II,
}

/// The header `mode` field as Layers I and II read it.
/// In joint stereo the
/// `mode_extension` is the intensity-stereo bound,
/// not Layer III's MS/IS flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer12Mode {
    Stereo,
    /// Intensity stereo:
    /// subbands from [`Layer12Header::bound`] up share one
    /// set of samples,
    /// scaled by each channel's own scalefactors.
    JointStereo,
    /// Two independent mono programmes.
    DualChannel,
    Mono,
}

/// A parsed Layer I / Layer II frame header.
#[allow(clippy::struct_excessive_bools)] // mirrors the bitstream's one-bit flags
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer12Header {
    pub version: MpegVersion,
    pub layer: Layer,
    pub crc_protected: bool,
    /// The raw 4-bit index;
    /// 0 is free format.
    pub bitrate_index: u8,
    /// Bitrate in kbps;
    /// 0 for a free-format frame (its size sets the rate).
    pub bitrate_kbps: u32,
    pub sample_rate: u32,
    /// The raw 2-bit index (0 = 44.1,
    /// 1 = 48,
    /// 2 = 32 kHz family).
    pub sample_rate_index: u8,
    pub padding: bool,
    pub mode: Layer12Mode,
    pub mode_extension: u8,
    pub copyright: bool,
    pub original: bool,
    pub emphasis: u8,
}

/// Bitrates (kbps) by index:
/// MPEG-1 Layer I,
/// MPEG-1 Layer II,
/// MPEG-2/2.5
/// Layer I,
/// MPEG-2/2.5 Layer II (ISO/IEC 11172-3 2.4.2.3,
/// 13818-3 2.4.2.3).
const BITRATE_V1_L1: [u32; 16] = [
    0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 0,
];
const BITRATE_V1_L2: [u32; 16] = [
    0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 0,
];
const BITRATE_V2_L1: [u32; 16] = [
    0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256, 0,
];
const BITRATE_V2_L2: [u32; 16] = [
    0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
];

/// The largest free-format frame the stream syncer will search for,
/// in bytes.
/// (Layer I at 448 kbps and 32 kHz is 672 bytes;
/// Layer II at 384 kbps and
/// 16 kHz is 3456.)
pub const MAX_FREE_FORMAT_FRAME: usize = 4096;

impl Layer12Header {
    /// Parse a 4-byte header.
    ///
    /// # Errors
    /// [`Error::InvalidData`] on a bad sync word or a reserved version,
    /// bitrate
    /// or sample-rate index;
    /// [`Error::Unsupported`] for a Layer III (or
    /// reserved-layer) header,
    /// which [`crate::header::FrameHeader`] handles.
    pub fn parse(bytes: [u8; 4]) -> Result<Self> {
        let h = u32::from_be_bytes(bytes);
        if (h >> 21) & 0x7FF != 0x7FF {
            return Err(Error::invalid("mpa header: bad frame sync"));
        }
        let version = match (h >> 19) & 0x3 {
            0b00 => MpegVersion::V2_5,
            0b10 => MpegVersion::V2,
            0b11 => MpegVersion::V1,
            _ => return Err(Error::invalid("mpa header: reserved MPEG version")),
        };
        let layer = match (h >> 17) & 0x3 {
            0b11 => Layer::I,
            0b10 => Layer::II,
            _ => return Err(Error::unsupported("mpa header: not Layer I or II")),
        };
        let bitrate_index = ((h >> 12) & 0xF) as u8; // 4-bit field
        if bitrate_index == 15 {
            return Err(Error::invalid("mpa header: reserved bitrate index"));
        }
        let sample_rate_index = ((h >> 10) & 0x3) as u8; // 2-bit field
        if sample_rate_index == 3 {
            return Err(Error::invalid("mpa header: reserved sample-rate index"));
        }
        let table = match (version, layer) {
            (MpegVersion::V1, Layer::I) => &BITRATE_V1_L1,
            (MpegVersion::V1, Layer::II) => &BITRATE_V1_L2,
            (_, Layer::I) => &BITRATE_V2_L1,
            (_, Layer::II) => &BITRATE_V2_L2,
        };
        let base = SAMPLE_RATE[usize::from(sample_rate_index)];
        let sample_rate = match version {
            MpegVersion::V1 => base,
            MpegVersion::V2 => base / 2,
            MpegVersion::V2_5 => base / 4,
        };
        let mode = match (h >> 6) & 0x3 {
            0b00 => Layer12Mode::Stereo,
            0b01 => Layer12Mode::JointStereo,
            0b10 => Layer12Mode::DualChannel,
            _ => Layer12Mode::Mono,
        };
        return Ok(Self {
            version,
            layer,
            crc_protected: (h >> 16) & 1 == 0,
            bitrate_index,
            bitrate_kbps: table[usize::from(bitrate_index)],
            sample_rate,
            sample_rate_index,
            padding: (h >> 9) & 1 == 1,
            mode,
            mode_extension: ((h >> 4) & 0x3) as u8, // 2-bit field
            copyright: (h >> 3) & 1 == 1,
            original: (h >> 2) & 1 == 1,
            emphasis: (h & 0x3) as u8, // 2-bit field
        });
    }

    /// Coded channels:
    /// 1 for mono,
    /// 2 otherwise.
    #[must_use]
    pub fn channels(&self) -> usize {
        match self.mode {
            Layer12Mode::Mono => return 1,
            _ => return 2,
        }
    }

    /// Decoded PCM samples per channel per frame:
    /// 384 (Layer I) or 1152.
    #[must_use]
    pub fn samples_per_frame(&self) -> usize {
        match self.layer {
            Layer::I => return 384,
            Layer::II => return 1152,
        }
    }

    /// Bytes per slot -- the padding unit:
    /// 4 for Layer I,
    /// 1 for Layer II.
    #[must_use]
    pub fn slot_bytes(&self) -> usize {
        match self.layer {
            Layer::I => return 4,
            Layer::II => return 1,
        }
    }

    /// Bytes the padding bit adds.
    #[must_use]
    pub fn padding_bytes(&self) -> usize {
        if self.padding {
            return self.slot_bytes();
        } else {
            return 0;
        }
    }

    /// Whether this is a free-format frame (bitrate index 0).
    #[must_use]
    pub fn is_free_format(&self) -> bool {
        return self.bitrate_index == 0;
    }

    /// Frame size in bytes for a bitrate `kbps` (header and CRC included):
    /// Layer I `(12 * bitrate / rate + padding) * 4`,
    /// Layer II
    /// `144 * bitrate / rate + padding`.
    fn size_at(
        &self,
        kbps: u32,
    ) -> usize {
        let rate = (self.sample_rate as usize).max(1);
        let bps = kbps as usize * 1000;
        match self.layer {
            Layer::I => return (12 * bps / rate + usize::from(self.padding)) * 4,
            Layer::II => return 144 * bps / rate + usize::from(self.padding),
        }
    }

    /// Total frame size in bytes,
    /// or `None` for a free-format frame (whose size
    /// is the distance to the next header).
    #[must_use]
    pub fn frame_size(&self) -> Option<usize> {
        if self.is_free_format() {
            return None;
        }
        return Some(self.size_at(self.bitrate_kbps));
    }

    /// The smallest distance the free-format search accepts to the next header:
    /// half the frame at the lowest table bitrate,
    /// so a sync pattern early in
    /// the payload is not taken for the next frame.
    #[must_use]
    pub fn min_free_format_size(&self) -> usize {
        let table_min = match (self.version, self.layer) {
            (MpegVersion::V1, _) | (_, Layer::I) => 32,
            _ => 8,
        };
        return (self.size_at(table_min) / 2).max(8);
    }

    /// The largest free-format frame of this stream,
    /// in bytes,
    /// padding
    /// included:
    /// the frame at the layer's highest table bitrate (Layer I 448,
    /// Layer II 384 kbps;
    /// 256 and 160 at the MPEG-2 rates).
    /// ISO/IEC 11172-3
    /// does not require a decoder to support free-format bitrates above those,
    /// and FFmpeg supports no free format at all.
    /// The rows of an uncompressed
    /// picture confirmed themselves as 706 kbps free-format Layer II (2,307
    /// bytes at 44.1 kHz) and decoded to noise peaking at 7.45.
    #[must_use]
    pub fn max_free_format_size(&self) -> usize {
        let top = match (self.version, self.layer) {
            (MpegVersion::V1, Layer::I) => 448,
            (MpegVersion::V1, Layer::II) => 384,
            (_, Layer::I) => 256,
            (_, Layer::II) => 160,
        };
        return self.size_at(top);
    }

    /// The bitrate (kbps) of a frame `frame_len` bytes long:
    /// the header's for a
    /// table bitrate,
    /// derived from the size for free format.
    ///
    /// The derivation rounds to the nearest kbps:
    /// a frame size is the floor of
    /// `144 * bitrate / rate`,
    /// so truncating back would read a 192 kbps stream
    /// at 44.1 kHz (626-byte frames) as 191 kbps and pick the wrong Layer II
    /// allocation table.
    #[must_use]
    pub fn effective_bitrate_kbps(
        &self,
        frame_len: usize,
    ) -> u32 {
        if !self.is_free_format() {
            return self.bitrate_kbps;
        }
        let unpadded = frame_len.saturating_sub(self.padding_bytes());
        let rate = self.sample_rate as usize;
        // bits per frame * rate / samples per frame, in kbps, rounded.
        let (bytes_per_slot_unit, spf) = match self.layer {
            Layer::I => (unpadded / 4 * 4, 384),
            Layer::II => (unpadded, 1152),
        };
        let num = bytes_per_slot_unit * 8 * rate;
        let den = spf * 1000;
        return u32::try_from((num + den / 2) / den).unwrap_or(u32::MAX);
    }

    /// First subband of the joint-stereo (intensity) region:
    /// `4 * (ext + 1)` in
    /// joint stereo,
    /// 32 (no shared subbands) otherwise.
    #[must_use]
    pub fn bound(&self) -> usize {
        match self.mode {
            Layer12Mode::JointStereo => return 4 * (usize::from(self.mode_extension) + 1),
            _ => return SUBBANDS,
        }
    }

    /// Whether `other` can be the next frame of the same stream:
    /// same version,
    /// layer and sample rate,
    /// and both free-format or neither.
    #[must_use]
    pub fn same_stream(
        &self,
        other: &Self,
    ) -> bool {
        return self.version == other.version
            && self.layer == other.layer
            && self.sample_rate_index == other.sample_rate_index
            && self.is_free_format() == other.is_free_format();
    }
}

#[cfg(test)]
#[path = "frame_header_tests.rs"]
mod tests;
