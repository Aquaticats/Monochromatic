//! Decode the player's mono and stereo Opus packets to interleaved,
//! full precision samples.
//!
//! RFC 7845 section 4 counts time in 48 kHz frames even for narrowband packets.
//! The container owns pre-skip and end trimming.
//! The decoder must see those samples
//! to build its prediction history before the first audible frame.
//! The underlying Rust implementation is credited in NOTICE.md.

// What: Import the standard's channel choices and error type through our packet API.
// Why: The app reports the original decoder error without depending on its implementation.
// In TypeScript, `export { Error, ChannelMapping as Channels } from "oxideav-opus"`.
pub use oxideav_opus::Error;
use oxideav_opus::decoder::{
    FrameDecodeStatus,
    OpusDecoder,
};
pub use oxideav_opus::toc::ChannelMapping as Channels;

/// Output frames per second,
/// also the clock used to express the stream's initial delay.
pub const RATE: u32 = 48_000;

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
        let mut parsed =
            oxideav_opus::OpusHead::parse(bytes).map_err(|_| return Error::MalformedPacket)?;
        if let Self::PrefixedDOps(_) = self {
            parsed.output_gain_q7_8 = parsed.output_gain_q7_8.swap_bytes();
        }
        return Ok(parsed.output_gain_linear() as f32);
    }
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
    multiplier: f32,
}

impl Decoder {
    /// What:
    /// Fix the output layout when the track opens.
    /// Why:
    /// A channel count in a later packet describes coding,
    /// independent of the output device.
    ///
    /// In TypeScript,
    /// `this.stream = OpusDecoder.withChannels(channels)`.
    pub fn new(channels: Channels) -> Self {
        return Self {
            stream: OpusDecoder::with_channels(channels),
            multiplier: 1.0,
        };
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
        let mut decoder = Self::new(channels);
        if let Some(settings) = header {
            decoder.multiplier = settings.multiplier()?;
        }
        return Ok(decoder);
    }

    /// What:
    /// Decode one complete packet and transfer ownership of its interleaved samples.
    /// Why:
    /// Decoding directly to floats preserves peaks above full scale.
    /// A damaged frame
    /// replaced with silence would understate the peak,
    /// so report its failure to the caller.
    /// A valid silence frame or discontinuous transmission still contributes its duration.
    ///
    /// In TypeScript,
    /// `const { pcm, frameOutcomes } = this.stream.decodePacketF32(packet)`.
    pub fn decode(
        &mut self,
        packet: &[u8],
    ) -> Result<Vec<f32>, Error> {
        let mut audio = self.stream.decode_packet_f32(packet)?;
        for frame in audio.frame_outcomes {
            match frame.status {
                FrameDecodeStatus::LayerNotWired(_) => return Err(Error::NotImplemented),
                FrameDecodeStatus::SilkDecodeError | FrameDecodeStatus::CeltDecodeError => {
                    return Err(Error::MalformedPacket);
                }
                _ => {}
            }
        }
        if self.multiplier != 1.0 {
            for sample in &mut audio.pcm {
                *sample *= self.multiplier;
            }
        }
        return Ok(audio.pcm);
    }

    /// What:
    /// Discard predictions from the old position after a seek.
    /// Why:
    /// The reader will supply the packets leading into the requested position.
    ///
    /// In TypeScript,
    /// `this.stream.reset()`.
    pub fn reset(&mut self) {
        self.stream.reset();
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
/// `return samples.length === stereoFrames * 2 && samples.every(x => x === 0)`.
pub fn decodes_silence() -> bool {
    const CELT_SILENCE: &[u8] = &[0xf8, 0xff, 0xfe];
    const CHANNELS: usize = 2;
    const FRAME_MILLIS: usize = 20;
    let expected = RATE as usize * FRAME_MILLIS * CHANNELS / 1_000;
    let mut decoder = Decoder::new(Channels::Stereo);
    return decoder.decode(CELT_SILENCE).is_ok_and(|samples| {
        return samples.len() == expected && samples.iter().all(|&value| return value == 0.0);
    });
}

#[cfg(test)]
#[path = "opus_tests.rs"]
mod tests;
