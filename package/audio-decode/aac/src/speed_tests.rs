//! Automatic speed comparison of this adapted decoder against the upstream `rusty_aac` decoder.
//!
//! `D203` requires the player's decoder to match or beat the previous decoder's speed.
//! This test encodes one invented tone into ADTS frames,
//! then decodes those frames in turns with this package as the subject and the
//! unmodified upstream crate as the control.

use crate::AacDecoder;
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};
use rusty_aac::{
    AacDecoder as ReferenceAacDecoder,
    AacEncoder,
    AacEncoderConfig,
};
use std::f64::consts::TAU;
use std::hint::black_box;
use std::time::Duration;
use std::time::Instant;

/// Sample rate of the generated tone and ADTS frames.
const SAMPLE_RATE: u32 = 44_100;
/// Number of channels in the generated tone.
const CHANNELS: u16 = 1;
/// Frequency of the generated sine tone in hertz.
const TONE_HZ: f64 = 440.0;
/// Number of PCM samples in the generated tone.
const SAMPLES: usize = 44_100;
/// Warm-up rounds thrown away before counted turns.
const WARM_UP_ROUNDS: usize = 1;
/// Least counted rounds.
const ROUNDS_AT_LEAST: usize = 3;
/// Most counted rounds.
const ROUNDS_AT_MOST: usize = 6;
/// D203's parity bound:
/// this decoder may take at most the upstream decoder's time.
const MOST_TIMES_OF_UPSTREAM: f64 = 1.0;
/// How far the control's two arms may differ before the run says nothing.
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// Build an invented mono tone and encode it into ADTS frames with the upstream encoder.
fn encoded_adts_frames() -> Vec<Vec<u8>> {
    let mut pcm: Vec<f32> = Vec::with_capacity(SAMPLES);
    for index in 0..SAMPLES {
        let phase = TAU * TONE_HZ * index as f64 / f64::from(SAMPLE_RATE);
        pcm.push((phase.sin() * 0.5) as f32);
    }
    let mut encoder = AacEncoder::new(AacEncoderConfig::default());
    encoder
        .push_pcm(&pcm, CHANNELS, SAMPLE_RATE)
        .expect("encode tone");
    encoder.finish();
    let mut frames: Vec<Vec<u8>> = Vec::new();
    while let Ok(packet) = encoder.next_packet() {
        let header = rusty_aac::AdtsHeader {
            object_type: 2,
            sample_rate: SAMPLE_RATE,
            channels: CHANNELS,
            frame_length: 7 + packet.data.len(),
            header_len: 7,
        };
        let mut frame = rusty_aac::write_adts_header(&header);
        frame.extend_from_slice(&packet.data);
        frames.push(frame);
    }
    return frames;
}

/// Decode every ADTS frame with this adapted decoder and return the decoded frame count.
fn decode_subject(frames: &[Vec<u8>]) -> usize {
    let mut decoder = AacDecoder::new();
    let mut frames_decoded: usize = 0;
    for frame in frames {
        let decoded = decoder
            .decode(frame, None)
            .expect("subject decodes the generated tone");
        frames_decoded += decoded.frames();
    }
    return frames_decoded;
}

/// Decode every ADTS frame with the upstream crate and return the decoded frame count.
fn decode_control(frames: &[Vec<u8>]) -> usize {
    let mut decoder = ReferenceAacDecoder::new();
    let mut frames_decoded: usize = 0;
    for frame in frames {
        let decoded = decoder
            .decode(frame, None)
            .expect("upstream decodes the generated tone");
        frames_decoded += decoded.frames();
    }
    return frames_decoded;
}

/// The two decoder arms timed in turns.
struct DecoderArms {
    /// The ADTS frames both decoders read.
    frames: Vec<Vec<u8>>,
    /// How many PCM frames the subject must decode per turn.
    expected_frames: usize,
}

impl TimeASide for DecoderArms {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let started = Instant::now();
        let decoded = match side {
            Side::Subject => decode_subject(&self.frames),
            Side::Control => decode_control(&self.frames),
        };
        assert_eq!(
            decoded, self.expected_frames,
            "both decoders decode the generated tone"
        );
        black_box(decoded);
        return started.elapsed();
    }
}

/// Decoding the generated tone takes no more time than the unmodified upstream decoder.
#[test]
fn decoding_stays_within_the_upstream_decoders_time() {
    let frames = encoded_adts_frames();
    assert!(!frames.is_empty(), "encoder produced ADTS frames");
    let expected_frames = decode_subject(&frames);
    assert!(expected_frames > 0, "subject decoded PCM");
    assert_eq!(
        decode_control(&frames),
        expected_frames,
        "controls decode the same sample count"
    );
    let mut arms = DecoderArms {
        frames,
        expected_frames,
    };
    compare_two_programs(
        &mut arms,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: ROUNDS_AT_LEAST,
            at_most: ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_OF_UPSTREAM,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within("speed: AAC decode against upstream rusty_aac");
}
