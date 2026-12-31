//! Decode MPEG-4 AAC raw access units from the selected track.
//! The enclosing reader owns transport headers and packet boundaries.
//! See the Mata Network notices in NOTICE.md.

use rusty_aac_decoder::{
    config::{
        self,
        StreamConfig,
        aot,
    },
    decode::Decoder as Raw,
};
use std::io::{
    self,
    ErrorKind,
};

#[path = "aac_sbr_history.rs"]
mod sbr_history;

/// Frames per channel in the standard full-length AAC core transform.
pub const CORE_FRAMES: usize = 1024;

/// Both player HE-AAC fixtures repeat their in-band SBR header every ten packets.
/// Other encoders may use different intervals.
/// In 1,148 seeks around packet boundaries and midpoints,
/// nine preceding packets left a maximum sample error of 0.005956.
/// Ten met the 0.001 cold seek tolerance.
/// One extra packet reduced the replay error at the last HE-AAC v2 transient
/// from 0.000469 to less than one signed 16-bit quantization step.
const HE_HISTORY_PACKETS: u64 = 10 + 1;

/// Map an unsupported profile separately from damage to the selected track.
fn packet_error(error: rusty_aac_decoder::Error) -> io::Error {
    let kind = match error {
        rusty_aac_decoder::Error::Unsupported(_) => ErrorKind::Unsupported,
        _ => ErrorKind::InvalidData,
    };
    return io::Error::new(kind, error);
}

/// What:
/// The presentation clock derived from MPEG-4 AudioSpecificConfig.
/// Why:
/// A container can declare the core rate before spectral band replication (SBR)
/// and the input width before parametric stereo (PS).
/// In TypeScript,
/// `type Layout = { rate: number, channels: number, sbr: boolean }`.
pub(crate) struct Layout {
    pub(crate) rate: u32,
    pub(crate) channels: u16,
    pub(crate) sbr: bool,
    config: StreamConfig,
}

impl Layout {
    pub(crate) fn parse(extra_data: &[u8]) -> io::Result<Self> {
        let config = config::parse(extra_data).map_err(packet_error)?;
        if config.object_type != aot::AAC_LC {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "AAC requires a low-complexity core",
            ));
        }
        let rate = if config.sbr {
            config.ext_sample_rate
        } else {
            config.sample_rate
        };
        if config.sbr
            && config.sample_rate != rate
            && config.sample_rate.checked_mul(2) != Some(rate)
        {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "unsupported AAC extension rate",
            ));
        }
        let count = config.channels();
        if count == 0 || config.sample_rate == 0 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "missing AAC output layout",
            ));
        }
        // A mono SBR stream can signal PS in the first packet. As in the
        // decoder's configure_initial, reserve both presentation channels.
        let width = if config.sbr && count == 1 { 2 } else { count };
        let channels = u16::try_from(width).map_err(|_| {
            return io::Error::new(ErrorKind::InvalidData, "AAC channel count is out of range");
        })?;
        return Ok(Self {
            rate,
            channels,
            sbr: config.sbr,
            config,
        });
    }
}

/// What:
/// Overlap history for one AAC stream and its immutable restart description.
/// Why:
/// Resetting a stream must also reset noise synthesis and parametric stereo.
/// In TypeScript,
/// `type Decoder = { layout: Layout, raw?: Raw, output: Float32Array }`.
pub struct Decoder {
    layout: Layout,
    raw: Option<Raw>,
    output: Vec<f32>,
    history: Option<Box<sbr_history::History>>,
}

impl Decoder {
    /// Use the raw decoder because a container already passed a single access unit.
    /// Sniffing ADTS headers here could consume valid payload bytes.
    pub fn open(extra_data: &[u8]) -> io::Result<Self> {
        let layout = Layout::parse(extra_data)?;
        let raw = Raw::with_stream_config(layout.config.clone()).map_err(packet_error)?;
        if raw.output_sample_rate() != layout.rate || raw.channels() != usize::from(layout.channels)
        {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "inconsistent AAC output layout",
            ));
        }
        return Ok(Self {
            layout,
            raw: Some(raw),
            output: Vec::new(),
            history: None,
        });
    }

    /// Sample frames per second,
    /// including any spectral band replication.
    pub fn rate(&self) -> u32 {
        return self.layout.rate;
    }

    /// Interleaved output channels,
    /// including any parametric stereo expansion.
    pub fn channels(&self) -> u16 {
        return self.layout.channels;
    }

    /// What:
    /// Frames per channel in one decoded access unit.
    /// Why:
    /// SBR can double either the standard transform or its 960-sample variant.
    /// In TypeScript,
    /// `return coreFrames * (outputRate === coreRate ? 1 : 2)`.
    pub fn packet_frames(&self) -> u32 {
        let factor = if self.rate() == self.layout.config.sample_rate {
            1
        } else {
            2
        };
        return self.layout.config.frame_length as u32 * factor;
    }

    /// SBR and parametric stereo need a longer history after a discontinuity.
    pub fn high_efficiency(&self) -> bool {
        return self.layout.sbr;
    }

    /// AAC-LC requires one preceding overlap transform.
    /// SBR and parametric stereo also require an in-band header and synthesis filter history.
    /// Count output frames so both 960 and 1024 frame cores retain whole packets.
    pub fn seek_history_frames(&self) -> u64 {
        let blocks = if self.high_efficiency() {
            HE_HISTORY_PACKETS
        } else {
            1
        };
        return blocks * u64::from(self.packet_frames());
    }

    fn raw(&mut self) -> io::Result<&mut Raw> {
        return Ok(match &mut self.raw {
            Some(decoder) => decoder,
            slot @ None => {
                let fresh =
                    Raw::with_stream_config(self.layout.config.clone()).map_err(packet_error)?;
                slot.insert(fresh)
            }
        });
    }

    /// What:
    /// Advance all synthesis state before applying packet trims in frames per channel.
    /// Why:
    /// A packet discarded as encoder delay still contributes to the first audible frame.
    /// In TypeScript,
    /// `return decoded.slice(front * channels, (frames - back) * channels)`.
    pub fn decode(
        &mut self,
        packet: &[u8],
        trim_start: u64,
        trim_end: u64,
    ) -> io::Result<Vec<f32>> {
        // Raw::advance runs full SBR/PS synthesis too. Only collect_output,
        // the allocation of a discarded interleaved block, is omitted.
        let history_only = trim_start >= u64::from(self.packet_frames());
        let rate = self.rate();
        let width = usize::from(self.channels());
        let raw = self.raw()?;
        if history_only {
            raw.advance(packet).map_err(packet_error)?;
            if raw.output_sample_rate() != rate || raw.channels() != width {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "AAC packet changed the output layout",
                ));
            }
            return Ok(Vec::new());
        }
        let decoded = raw.decode(packet, None).map_err(packet_error)?;
        let frames = self.packet_frames() as usize;
        if decoded.sample_rate != self.rate()
            || decoded.channels != self.channels()
            || decoded.samples.len() != frames * width
        {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "AAC packet changed the output layout",
            ));
        }
        let front = frames.min(usize::try_from(trim_start).unwrap_or(usize::MAX));
        let back = (frames - front).min(usize::try_from(trim_end).unwrap_or(usize::MAX));
        let mut data = decoded.samples;
        if front != 0 {
            data.copy_within(front * width..(frames - back) * width, 0);
        }
        data.truncate((frames - front - back) * width);
        return Ok(data);
    }

    /// Lend the decoded samples until the next packet or discontinuity.
    pub fn decode_borrowed(
        &mut self,
        packet: &[u8],
        trim_start: u64,
        trim_end: u64,
    ) -> io::Result<&[f32]> {
        self.output = self.decode(packet, trim_start, trim_end)?;
        return Ok(&self.output);
    }

    /// What:
    /// Restart fixed-layout AAC-LC in place.
    /// Other layouts restart on the first new packet.
    /// Why:
    /// A seek past the end should not allocate state or affect a later seek.
    /// In TypeScript,
    /// `if (!this.raw?.rewindLc()) this.raw = undefined`.
    pub fn reset(&mut self) {
        if let Some(history) = &mut self.history {
            history.reset();
        }
        if !self
            .raw
            .as_mut()
            .is_some_and(|decoder| return decoder.rewind_lc())
        {
            self.raw = None;
        }
        self.output.clear();
    }
}

#[cfg(test)]
#[path = "aac_tests.rs"]
mod tests;
