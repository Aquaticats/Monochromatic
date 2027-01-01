//! Compare compressed and PCM QuickTime and MP4 with the pinned player.
//! First sound,
//! whole playback,
//! seek and streaming peak use separate gates.

#[path = "../../core-rust/src/mp4_audio_fixture_tests.rs"]
mod fixture;

use crate::{
    alac_speed_tests::{
        measure,
        peak,
    },
    previous_player,
};
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
};
use std::{
    io::Cursor,
    sync::OnceLock,
};
use truepeak_core::TruePeakMeter;

fn samples(bytes: &[u8]) -> (Vec<f32>, usize) {
    let Opened::Ready(mut reader) =
        Opened::open(Cursor::new(bytes), Access::Complete).expect("probe")
    else {
        panic!("unsupported audio");
    };
    let channels = usize::from(reader.channels());
    let mut result = Vec::new();
    loop {
        let block = reader.next_chunk().expect("music player");
        if block.is_empty() {
            return (result, channels);
        }
        result.extend(block);
    }
}

/// Validate the whole waveform and the true peak before speed is measured.
/// The historical reader ignored fl32's big-endian declaration.
/// Keep that control and check the actual PCM using the source WAVE samples.
#[test]
fn quicktime_and_mp4_audio_match_the_source() {
    static INPUTS: OnceLock<Vec<fixture::Case>> = OnceLock::new();
    let cases = INPUTS.get_or_init(fixture::cases);
    for case in cases {
        let (reference, channels) = samples(case.source);
        let (decoded, layout) = samples(&case.bytes);
        assert_eq!(layout, channels);
        assert!(
            decoded == reference,
            "{} changed the source recording",
            case.name
        );
        let prior = previous_player::decode(&case.bytes, false);
        assert_eq!(prior.len(), decoded.len(), "{} playback length", case.name);
        let mut meter = TruePeakMeter::new(channels);
        meter.feed(&reference);
        let measured = peak(&case.bytes, Access::Complete, channels, true);
        assert_eq!(measured, meter.peak(), "{} true peak", case.name);
        let difference = prior
            .iter()
            .zip(&decoded)
            .map(|(a, b)| return (a - b).abs())
            .fold(0.0_f32, f32::max);
        match case.name {
            "MOV fl32" => assert!(difference > 0.0 && measured > 0.0, "big-endian PCM control"),
            "MOV AAC" | "MOV MP3" | "MP4 MP3" => {
                // One 16-bit sample unit, the same bound used by the other
                // lossy packet decoders against independent implementations.
                assert!(
                    difference <= 1.0 / 32_768.0,
                    "{} changed by {difference}",
                    case.name
                );
            }
            _ => assert_eq!(difference, 0.0, "{} control", case.name),
        }
        eprintln!(
            "{}: {} samples identical to source, previous player error {difference}, true peak {measured}",
            case.name,
            decoded.len()
        );
    }
}

/// Measure each ISO audio description against the previous player.
#[test]
fn quicktime_and_mp4_audio_meet_player_speed() {
    static INPUTS: OnceLock<Vec<fixture::Case>> = OnceLock::new();
    let cases = INPUTS.get_or_init(fixture::cases);
    let mut failures = Vec::new();
    for case in cases {
        let sample_count = samples(&case.bytes).0.len();
        measure(
            case.name,
            &case.bytes,
            Access::Complete,
            sample_count,
            &mut failures,
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
