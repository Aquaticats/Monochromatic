//! High-efficiency AAC in MP4,
//! with explicit spectral band replication (SBR)
//! and optional parametric stereo (PS).
//! See the StayBlue notice in NOTICE.md.
//! The container contributes AudioSpecificConfig and whole raw access units.
//! SBR can double the frame rate and PS can turn a single coded channel into two.

// What: Import the byte-level decoder without its Symphonia adapter.
// Why: The same decoder accepts packets from a future MP4 reader.
// In TypeScript, `import { AudioSpecificConfig, Decoder as Raw, Ps, Sbr } from "aac-decoder"`.
use aac_decoder::{
    AudioSpecificConfig,
    Decoder as Raw,
    Ps,
    Sbr,
};
use std::io::{
    self,
    ErrorKind,
};

/// Frames per channel in the standard full-length AAC core transform.
pub const CORE_FRAMES: usize = aac_decoder::BLOCK_SAMPLES;

/// Additional history before a seek,
/// in milliseconds,
/// beyond the player's 80 ms.
/// At 0.75,
/// 1,
/// 1.25 and 1.5 seconds in tone.he-aac.m4a and ticks.he-aac-v2.m4a,
/// 250 ms total reduced the largest sample difference from sequential playback
/// from 0.0125171 to 0.0005337.
/// Increasing the history to 500 ms gave no further
/// improvement in the largest difference.
/// Keep the requested output point unchanged.
pub const EXTRA_SEEK_HISTORY_MS: u32 = 250 - 80;

/// What:
/// One stream and its restart configuration.
/// Why:
/// A seek must discard overlap,
/// replicated frequencies and stereo history.
/// In TypeScript,
/// `type Decoder = { config: Config, raw: Raw, rate: number, channels: number }`.
pub struct Decoder {
    config: AudioSpecificConfig,
    raw: Raw,
    rate: u32,
    channels: u16,
}

/// Translate the packet parser's typed failures into the reader's error channel.
/// In TypeScript,
/// `throw new Error(message, { cause: error })`.
fn packet_error(error: aac_decoder::Error) -> io::Error {
    let kind = match error {
        aac_decoder::Error::Unsupported(_) => ErrorKind::Unsupported,
        _ => ErrorKind::InvalidData,
    };
    return io::Error::new(kind, error);
}

impl Decoder {
    /// What:
    /// Read the configured output clock and layout before the first packet.
    /// Why:
    /// Core AAC channels and rate alone describe only the input to SBR and PS.
    /// In TypeScript,
    /// `const config = AudioSpecificConfig.parse(extraData)`.
    pub fn open(extra_data: &[u8]) -> io::Result<Self> {
        let config = AudioSpecificConfig::parse(extra_data).map_err(packet_error)?;
        let Sbr::Present {
            sample_rate: rate,
        } = config.sbr()
        else {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "HE-AAC needs a signalled output rate",
            ));
        };
        let width = if config.ps() == Ps::Present {
            2
        } else {
            config.channels()
        };
        let channels = u16::try_from(width).map_err(|_| {
            return io::Error::new(
                ErrorKind::InvalidData,
                "HE-AAC channel count is out of range",
            );
        })?;
        if channels == 0 || rate == 0 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "Missing HE-AAC output layout",
            ));
        }
        return Ok(Self {
            raw: Raw::new(&config),
            config,
            rate,
            channels,
        });
    }

    /// Sample frames per second,
    /// including the SBR extension.
    pub fn rate(&self) -> u32 {
        return self.rate;
    }

    /// What:
    /// Number of frames per channel in one decoded access unit.
    /// Why:
    /// A container computing packet timestamps must count the SBR output,
    /// including the possibility of SBR at the original sample rate.
    /// In TypeScript,
    /// `return coreFrames * (outputRate === coreRate ? 1 : 2)`.
    pub fn packet_frames(&self) -> u32 {
        let factor = if self.rate == self.config.sample_rate() {
            1
        } else {
            2
        };
        return CORE_FRAMES as u32 * factor;
    }

    /// Interleaved output channels,
    /// including any parametric stereo expansion.
    pub fn channels(&self) -> u16 {
        return self.channels;
    }

    /// What:
    /// Decode all samples,
    /// then trim in output frames per channel.
    /// Why:
    /// The next packet needs the history of inaudible samples too.
    /// In TypeScript,
    /// `return decoded.slice(front * channels, (frames - back) * channels)`.
    pub fn decode(
        &mut self,
        packet: &[u8],
        trim_start: u64,
        trim_end: u64,
    ) -> io::Result<Vec<f32>> {
        return Ok(self.decode_borrowed(packet, trim_start, trim_end)?.to_vec());
    }

    /// What:
    /// Lend the valid part of the interleaved buffer until the next packet.
    /// Why:
    /// A consumer applying MP4 edits can copy just the requested frames.
    /// In TypeScript,
    /// `return decoded.subarray(start, end)`.
    pub fn decode_borrowed(
        &mut self,
        packet: &[u8],
        trim_start: u64,
        trim_end: u64,
    ) -> io::Result<&[f32]> {
        let samples = self.raw.decode(packet).map_err(packet_error)?;
        let width = samples.channels();
        if samples.sample_rate() != self.rate || width != usize::from(self.channels) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "HE-AAC packet changed the output layout",
            ));
        }
        let data = samples.interleaved();
        let frames = data.len() / width;
        let front = frames.min(usize::try_from(trim_start).unwrap_or(usize::MAX));
        let back = (frames - front).min(usize::try_from(trim_end).unwrap_or(usize::MAX));
        return Ok(&data[front * width..(frames - back) * width]);
    }

    /// What:
    /// Construct fresh synthesis state from the track configuration.
    /// Why:
    /// No prediction or overlap from before a seek may enter the new position.
    /// In TypeScript,
    /// `this.raw = new Raw(this.config)`.
    pub fn reset(&mut self) {
        self.raw = Raw::new(&self.config);
    }
}

#[cfg(test)]
#[path = "aac_tests.rs"]
mod tests;
