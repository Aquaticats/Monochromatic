//! Decode the player's mono and stereo Opus packets to interleaved,
//! full precision samples.
//!
//! RFC 7845 section 4 counts time in 48 kHz frames even for narrowband packets.
//! The container owns pre-skip and end trimming.
//! The decoder must see those samples
//! to build its prediction history before the first audible frame.
//! The underlying Rust implementation is credited in NOTICE.md.

// What: Use the same two output layouts as the player, at the Opus clock.
// Why: The safe Rust interface dispatches to the decoder's vector kernels.
// In TypeScript, `import { Channels, OpusDecoder, SampleRate } from "opus1"`.
pub use opus1::Channels;
use opus1::{
    OpusDecoder,
    SampleRate,
};

/// Packet and decoder errors are distinct from failure to read the container.
#[derive(Debug)]
pub enum Error {
    /// The file contained a zero-byte packet.
    /// It has no table of contents.
    EmptyPacket,
    /// The identification header or the frame packing is invalid.
    MalformedPacket,
    /// Failure returned by the Rust synthesis engine.
    Codec(opus1::Error),
}

impl std::fmt::Display for Error {
    fn fmt(
        &self,
        output: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            Self::EmptyPacket => output.write_str("empty Opus packet"),
            Self::MalformedPacket => output.write_str("invalid Opus header or packet"),
            Self::Codec(error) => std::fmt::Display::fmt(error, output),
        };
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        return match self {
            Self::Codec(error) => Some(error),
            Self::EmptyPacket | Self::MalformedPacket => None,
        };
    }
}

/// Output frames per second,
/// also the clock used to express the stream's initial delay.
pub const RATE: u32 = SampleRate::Hz48000.hz();

// The duration of an Opus packet cannot exceed 120 ms (RFC 6716 section 3.2.5).
const MAX_FRAMES: usize = RATE as usize * 120 / 1_000;

/// What:
/// The two identification records currently supplied by the players' readers.
/// Why:
/// MP4 stores multi-byte fields in network order.
/// The MP4 reader adds the
/// OpusHead signature to the dOps payload and preserves the original byte order.
/// In TypeScript,
/// `type Header = { opusHead: Uint8Array } | { prefixedDOps: Uint8Array }`.
#[derive(Clone, Copy)]
pub enum Header<'a> {
    /// Ogg or Matroska,
    /// little-endian fields.
    OpusHead(&'a [u8]),
    /// MP4 dOps with its version zero and big-endian fields,
    /// prefixed with OpusHead.
    PrefixedDOps(&'a [u8]),
}

impl Header<'_> {
    /// What:
    /// Read the required stream volume before playback or peak measurement.
    /// Why:
    /// The output gain in RFC 7845 section 5.1 is signed,
    /// with eight fractional bits.
    /// In TypeScript,
    /// `linear = 10 ** (gain / (20 * 256))`.
    fn multiplier(self) -> Result<f32, Error> {
        let bytes = match self {
            Self::OpusHead(data) | Self::PrefixedDOps(data) => data,
        };
        let Ok(mut parsed) = oxideav_opus::OpusHead::parse(bytes) else {
            return Err(Error::MalformedPacket);
        };
        if let Self::PrefixedDOps(_) = self {
            parsed.output_gain_q7_8 = parsed.output_gain_q7_8.swap_bytes();
        }
        return Ok(output_gain_multiplier(parsed.output_gain_q7_8));
    }
}

/// Turn the signed Q7.8 output gain into the linear sample multiplier.
/// Why:
/// The stream header path and the already-parsed container path must apply
/// the same RFC 7845 section 5.1 power of ten to every sample.
/// In TypeScript,
/// `const scale = 10 ** (gain / (20 * 256));`.
fn output_gain_multiplier(gain: i16) -> f32 {
    return 10.0_f64.powf(f64::from(gain) / (20.0 * 256.0)) as f32;
}

/// Map a codec failure to the public error type.
/// Why:
/// Callers distinguish a malformed packet from a failure inside the synthesis engine.
/// In TypeScript,
/// `function packetError(error: OpusError): Error { ... }`.
fn packet_error(error: opus1::Error) -> Error {
    if error.kind() == opus1::ErrorKind::InvalidPacket {
        return Error::MalformedPacket;
    }
    return Error::Codec(error);
}

/// What:
/// One decoder per stream,
/// with a fixed output channel layout.
/// Why:
/// An encoder can send a mono packet inside a stereo stream.
/// Changing the number of output channels would shift the player's trim and seek positions.
///
/// In TypeScript,
/// `class Decoder { #stream: OpusDecoder }`.
pub struct Decoder {
    stream: OpusDecoder,
    channels: usize,
    pub(crate) samples: Box<[f32]>,
    multiplier: f32,
}

impl Decoder {
    /// What:
    /// Reuse a header the Ogg or Matroska reader already parsed.
    /// Why:
    /// Gain is part of the file and must survive a seek.
    /// In TypeScript,
    /// `const scale = 10 ** (gain / (20 * 256))`.
    pub(crate) fn from_stream(
        width: u8,
        gain: i16,
    ) -> Result<Self, Error> {
        let channels = match width {
            1 => Channels::Mono,
            2 => Channels::Stereo,
            _ => return Err(Error::MalformedPacket),
        };
        let mut decoder = Self::new(channels)?;
        if gain != 0 {
            decoder.multiplier = output_gain_multiplier(gain);
        }
        return Ok(decoder);
    }

    /// What:
    /// Fix the output layout when the track opens.
    /// Why:
    /// A channel count in a later packet describes coding,
    /// independent of the output device.
    ///
    /// In TypeScript,
    /// `this.stream = new OpusDecoder(48000, channels)`.
    pub fn new(channels: Channels) -> Result<Self, Error> {
        let stream = OpusDecoder::new(SampleRate::Hz48000, channels).map_err(Error::Codec)?;
        let width = channels.count();
        return Ok(Self {
            stream,
            channels: width,
            samples: vec![0.0; MAX_FRAMES * width].into_boxed_slice(),
            multiplier: 1.0,
        });
    }

    /// What:
    /// Use the file's output gain if the container carries a decoder header.
    /// Why:
    /// Normalization must measure the same signal the listener will hear.
    /// In TypeScript,
    /// `decoder.multiplier = header?.multiplier() ?? 1`.
    pub fn for_track(
        channels: Channels,
        header: Option<Header<'_>>,
    ) -> Result<Self, Error> {
        let mut decoder = Self::new(channels)?;
        if let Some(settings) = header {
            decoder.multiplier = settings.multiplier()?;
        }
        return Ok(decoder);
    }

    /// What:
    /// Decode into reusable storage,
    /// lending the valid prefix until the next call.
    /// Why:
    /// Both players trim by borrowing this slice and copy only the audible frames.
    /// An empty packet in a file is a framing error,
    /// not a request for loss concealment.
    /// In TypeScript,
    /// `return this.samples.subarray(0, frames * channels)`.
    pub fn decode_borrowed(
        &mut self,
        packet: &[u8],
    ) -> Result<&[f32], Error> {
        if packet.is_empty() {
            return Err(Error::EmptyPacket);
        }
        let frames = self
            .stream
            .decode(packet, MAX_FRAMES, &mut self.samples)
            .map_err(packet_error)?;
        let audio = &mut self.samples[..frames * self.channels];
        if self.multiplier != 1.0 {
            for sample in audio.iter_mut() {
                *sample *= self.multiplier;
            }
        }
        return Ok(audio);
    }

    /// What:
    /// Return samples independent of this decoder's next packet.
    /// Why:
    /// Consumers that keep complete packets need an owned buffer.
    /// In TypeScript,
    /// `return this.decodeBorrowed(packet).slice()`.
    pub fn decode(
        &mut self,
        packet: &[u8],
    ) -> Result<Vec<f32>, Error> {
        return Ok(self.decode_borrowed(packet)?.to_vec());
    }

    /// What:
    /// Discard predictions from the old position after a seek.
    /// Why:
    /// The reader will supply the packets leading into the requested position.
    ///
    /// In TypeScript,
    /// `this.stream.reset()`.
    pub fn reset(&mut self) {
        self.stream.reset_state();
    }
}

/// What:
/// Check a complete stereo output buffer with a known silent packet.
/// Why:
/// The Android bridge can exercise the same code as playback on the device.
/// The table-of-contents byte selects RFC 6716 table 2 configuration 31,
/// mono and one frame.
/// The CELT payload signals silence (section 4.3.1).
///
/// In TypeScript,
/// `return samples.length === stereoFrames * 2 && samples.every(x => Math.abs(x) <= filterFloor)`.
pub fn decodes_silence() -> bool {
    const CELT_SILENCE: &[u8] = &[0xf8, 0xff, 0xfe];
    const CHANNELS: usize = 2;
    const FRAME_MILLIS: usize = 20;
    // Opus1 and floating-point libopus add 1e-30 in the CELT de-emphasis
    // filter to avoid subnormal values. Its 48 kHz coefficient from modes.rs and 16-bit scale give
    // this upper bound on the output of a silent packet from a fresh decoder.
    const FILTER_FLOOR: f32 = 1e-30 / ((1.0 - 0.850_006_1) * 32_768.0);
    let expected = RATE as usize * FRAME_MILLIS * CHANNELS / 1_000;
    let Ok(mut decoder) = Decoder::new(Channels::Stereo) else {
        return false;
    };
    let Ok(samples) = decoder.decode_borrowed(CELT_SILENCE) else {
        return false;
    };
    if samples.len() != expected {
        return false;
    }
    for &value in samples {
        if value.abs() > FILTER_FLOOR {
            return false;
        }
    }
    return true;
}

#[cfg(test)]
#[path = "opus_tests.rs"]
mod tests;
