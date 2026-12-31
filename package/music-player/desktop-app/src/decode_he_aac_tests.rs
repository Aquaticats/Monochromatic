//! HE-AAC opens through the same source as a user's Play,
//! Seek and peak analysis.

use std::path::Path;

use super::open;

/// Both fixtures use 1024 AAC core samples with twofold high-frequency reconstruction.
const OUTPUT_FRAMES_PER_PACKET: usize = 2048;

/// The tone becomes louder after 0.75 s.
/// The stereo ticks are quiet until the first second.
/// Packet counts and sample rates are measured with FFprobe on the two MP4 tracks.
#[test]
fn he_aac_plays_seeks_and_measures_through_the_desktop_source() {
    check_playback(Path::new("fixture/tone.he-aac.m4a"), 44_100, 43, false);
    check_playback(Path::new("fixture/ticks.he-aac-v2.m4a"), 48_000, 52, true);
}

/// Exercise both profiles through the same playback entry point used for local files.
/// The second profile reconstructs stereo from a mono core.
fn check_playback(
    path: &Path,
    rate_hz: u32,
    packets: usize,
    parametric_stereo: bool,
) {
    // No external decoder is required to open either track.
    let mut source = open(path).expect("shared HE-AAC decoder");
    assert!(!source.prefers_sequential_analysis());
    let spec = source.spec();
    assert_eq!((spec.rate, spec.channels), (rate_hz, 2));
    let frames = packets * OUTPUT_FRAMES_PER_PACKET;
    let channels = usize::from(spec.channels);
    let rate = f64::from(spec.rate);
    assert!((spec.duration_secs * rate - frames as f64).abs() < 1.0);
    let mut samples = Vec::new();
    loop {
        let chunk = source.next_chunk().expect("read the HE-AAC stream");
        if chunk.is_empty() {
            break;
        }
        assert_eq!(chunk.len() % channels, 0);
        assert!(chunk.iter().all(|sample| return sample.is_finite()));
        samples.extend(chunk);
    }
    assert_eq!(samples.len(), frames * channels);
    if parametric_stereo {
        // A duplicated mono channel would have the correct length but no stereo separation.
        assert!(
            samples
                .as_chunks::<2>()
                .0
                .iter()
                .any(|pair| return pair[0] != pair[1])
        );
    }
    assert!(source.next_chunk().expect("second EOF").is_empty());
    let first_second = usize::try_from(spec.rate).expect("rate") * channels;
    let peak = |values: &[f32]| {
        return values
            .iter()
            .map(|sample| return sample.abs())
            .fold(0.0_f32, f32::max);
    };
    let loud = peak(&samples[first_second..]);
    let quiet = peak(&samples[..first_second / 2]);
    assert!(loud > quiet);
    if !parametric_stereo {
        // The quiet part of the tone still contains sound.
        assert!(quiet > 0.0);
    }
    source.seek(1.0).expect("seek to the louder section");
    let mut remaining = Vec::new();
    loop {
        let chunk = source.next_chunk().expect("read the seeked stream");
        if chunk.is_empty() {
            break;
        }
        remaining.extend(chunk);
    }
    assert_eq!(remaining.len(), samples.len() - first_second);
    // Use the same maximum sample error as AAC-LC in decode_seek_tests.rs.
    // The stereo tick differed by 0.0125171 under the old 80 ms seek pre-roll.
    let worst = remaining
        .iter()
        .zip(&samples[first_second..])
        .map(|(actual, expected)| return (actual - expected).abs())
        .fold(0.0_f32, f32::max);
    assert!(worst <= 0.001, "HE-AAC seek changed a sample by {worst}");
    assert!(peak(&remaining) > quiet);
    source.seek(0.0).expect("seek back after EOF");
    let replay = source.next_chunk().expect("read the beginning");
    assert!(!replay.is_empty());
    // Resetting the filter history must reconstruct the same initial samples.
    assert_eq!(replay, samples[..replay.len()]);
    assert!(
        source.seek(f64::NAN).is_err(),
        "a bad seek cannot start a decoder"
    );
    source.seek(spec.duration_secs).expect("seek to the end");
    assert!(source.next_chunk().expect("end of track").is_empty());
    source
        .seek(-1.0)
        .expect("a negative position seeks to the start");
    assert!(!source.next_chunk().expect("reopened").is_empty());
    drop(source);
    let decision = crate::truepeak::resolve_full(path).expect("background peak measurement");
    assert!(decision.measured_peak.is_finite() && decision.measured_peak >= loud);
    let current = crate::truepeak::resolve_current(path).expect("now-playing peak measurement");
    assert!(current.measured_peak.is_finite() && current.measured_peak > 0.0);
}

/// Benchmark the previous process-based source in the same player as its replacement.
#[path = "decode_he_aac_speed_tests.rs"]
mod speed;
