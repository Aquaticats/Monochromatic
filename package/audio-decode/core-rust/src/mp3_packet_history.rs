//! Refill a demultiplexed Layer III bit reservoir without synthesizing earlier sound.
//! Preserve two complete transform frames for warm-up after collecting the main data.

use super::super::seek::Reservoir;
use super::{
    Coding,
    Frame,
    Layer,
    PacketDecoder,
    frames,
    invalid,
};
use std::io;

/// A seek stores only the established packet geometry and one reservoir of raw main data.
#[derive(Default)]
pub(super) struct Restart {
    pub(super) reservoir: Reservoir,
    pub(super) synthesis: u64,
    frame_samples: u64,
    capacity: usize,
    overhead: usize,
    lookback: u64,
}

impl Restart {
    /// Use the same version-specific bitrate bounds as elementary MPEG playback.
    pub(super) fn from_frame(frame: &Frame<'_>) -> Self {
        let mut result = Self {
            frame_samples: frame.samples,
            ..Self::default()
        };
        match &frame.coding {
            Coding::Layer3(header) => {
                let layout = frames::Layout::new(header);
                // Account for an optional CRC even if the observed frame lacks one.
                result.overhead = frames::main_start(header)
                    + if header.crc_protected {
                        0
                    } else {
                        size_of::<u16>()
                    };
                result.capacity = layout.reservoir;
                result.lookback = layout.lookback;
                result.synthesis = 2 * layout.samples;
            }
            // Layer I outputs 384 samples at a time, shorter than the synthesis filter.
            Coding::Subband(header) => {
                result.synthesis = match header.layer {
                    Layer::I => 2 * frame.samples,
                    Layer::II => frame.samples,
                }
            }
        }
        return result;
    }
}

impl PacketDecoder {
    /// Number of preceding sample frames to synthesize after collecting reservoir bytes.
    /// Zero until the first packet identifies the MPEG layer.
    pub fn synthesis_history_frames(&self) -> u64 {
        return self.restart.synthesis;
    }

    /// What:
    ///     Complete seek history including packets read only to restore the bit reservoir.
    /// Why:
    ///     A fixed time interval is insufficient for low-bitrate Layer III frames.
    ///     Pass the smallest stored byte length only if each packet holds one frame.
    ///     Otherwise use None for the minimum bitrate allowed by this MPEG version.
    ///     Returns zero until the first packet identifies the layer.
    ///
    /// In TS you would write:
    /// `return synthesis + frameSamples * Math.ceil(reservoir / smallestMain);`
    pub fn seek_history_frames(
        &self,
        minimum_packet_bytes: Option<usize>,
    ) -> u64 {
        let state = &self.restart;
        let packets = if let Some(bytes) = minimum_packet_bytes {
            let available = bytes.saturating_sub(state.overhead).max(1);
            (state.capacity.div_ceil(available) as u64).min(state.lookback)
        } else {
            state.lookback
        };
        return state.synthesis + state.frame_samples * packets;
    }

    /// Collect preceding compressed bytes after reset and before the first synthesis frame.
    /// Subband packets need no bit reservoir.
    /// Each frame still has its layout checked.
    pub fn prime(
        &mut self,
        mut packet: &[u8],
    ) -> io::Result<()> {
        if self.history.is_some() {
            return Err(invalid("MPEG reservoir priming requires a reset decoder"));
        }
        loop {
            let frame = Frame::take(&mut packet)?;
            self.check(&frame, self.kind)?;
            self.kind = Some(frame.kind());
            if self.restart.synthesis == 0 {
                self.restart = Restart::from_frame(&frame);
            }
            if let Coding::Layer3(header) = &frame.coding {
                let body = frame
                    .data
                    .get(frames::main_start(header)..)
                    .ok_or_else(|| return invalid("MPEG frame has no main data"))?;
                self.restart.reservoir.retain(body, self.restart.capacity);
            }
            if packet.is_empty() {
                return Ok(());
            }
        }
    }

    /// A container can omit reading the payload only when one complete frame exactly
    /// fits the packet.
    /// Multi-frame payloads must use the full packet parser.
    pub(crate) fn single_packet_frames(
        &self,
        prefix: &[u8],
        length: usize,
    ) -> io::Result<Option<u32>> {
        if prefix.len() < size_of::<u32>() {
            return Ok(None);
        }
        let (frame, size) = Frame::header(prefix)?;
        self.check(&frame, self.kind)?;
        return Ok((size == length).then_some(frame.samples as u32));
    }
}

#[test]
fn packet_seeks_prime_the_bit_reservoir_before_synthesis() {
    // FFmpeg n9.1 packet positions and sizes from seek-8khz.mp3.
    const FIRST: usize = 261;
    const SIZE: usize = 72;
    let file = include_bytes!("../../../music-player/desktop-app/fixture/seek-8khz.mp3");
    let (packets, _) = file[FIRST..].as_chunks::<SIZE>();
    let mut decoder = PacketDecoder::from_packet(&packets[0]).expect("packet decoder");
    let frames = decoder.frames(&packets[0]).expect("frames");
    assert_eq!(
        decoder
            .single_packet_frames(&packets[0][..4], SIZE)
            .expect("header"),
        Some(frames as u32)
    );
    assert_eq!(
        decoder
            .single_packet_frames(&packets[0][..4], SIZE * 2)
            .expect("multiple"),
        None
    );
    let target = packets.len() / 2;
    let mut expected = Vec::new();
    for packet in &packets[..=target] {
        expected = decoder.decode(packet, 0, 0).expect("sequential decode");
    }
    assert!(decoder.prime(&packets[0]).is_err());
    for bound in [None, Some(SIZE)] {
        decoder.reset();
        let lookback = (decoder.seek_history_frames(bound) / frames) as usize;
        let synthesis = (decoder.synthesis_history_frames() / frames) as usize;
        assert!(lookback > synthesis);
        for packet in &packets[target - lookback..target - synthesis] {
            decoder.prime(packet).expect("preceding main data");
        }
        for packet in &packets[target - synthesis..target] {
            assert!(
                decoder
                    .decode(packet, u64::MAX, 0)
                    .expect("warm-up")
                    .is_empty()
            );
        }
        let actual = decoder.decode(&packets[target], 0, 0).expect("target");
        assert_eq!(actual, expected);
    }
}
