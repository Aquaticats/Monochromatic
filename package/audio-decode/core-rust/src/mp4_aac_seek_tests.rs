//! Seek either in a freshly opened MP4 or after one uninterrupted pass.
//! A cold SBR start can miss the noise sequence position of an earlier
//! header.
//! Replay of an observed header should match within one 16-bit step.

use super::{
    drain,
    open,
};
use crate::{
    aac::CORE_FRAMES,
    playback::Access,
};

/// One signed 16-bit quantization step on the full-scale PCM clock.
const STEP: f32 = 1.0 / 32_768.0;

/// What:
/// Compare the whole remaining waveform and its exact length after each jump.
/// Why:
/// Reopening for every cold seek prevents an observation in an earlier
/// seek from hiding a missing header or filter reset.
/// In TypeScript,
/// `compare(decodeFrom(frame), uninterrupted.slice(frame * channels))`.
fn compare(
    bytes: &[u8],
    positions: &[usize],
    cold_limit: f32,
) {
    let mut original = open(bytes, Access::Complete);
    let width = usize::from(original.channels());
    let rate = f64::from(original.rate());
    let pcm = drain(&mut original);
    let frames = pcm.len() / width;
    assert!(positions.iter().all(|&at| return at < frames));
    for access in [Access::Held, Access::Complete] {
        let mut replay = open(bytes, access);
        assert!(drain(&mut replay) == pcm);
        for at in positions.iter().copied().chain([frames - 1, frames, 0]) {
            let mut fresh = open(bytes, access);
            let suffix = &pcm[at * width..];
            for (reader, limit) in [(&mut fresh, cold_limit), (&mut replay, STEP)] {
                reader.seek_seconds(at as f64 / rate).expect("seek");
                let heard = drain(reader);
                assert_eq!(heard.len(), suffix.len(), "seek to frame {at}");
                for (index, (sample, expected)) in heard.iter().zip(suffix).enumerate() {
                    let error = (sample - expected).abs();
                    assert!(
                        error <= limit,
                        "frame {at}, sample {index}: error {error} exceeds {limit}"
                    );
                }
            }
        }
    }
}

#[test]
fn lc_overlap_recovers_the_next_transform_after_the_priming_edit() {
    const TONE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.aac.m4a");
    const COVER: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone-cover.m4a");
    const SEEK: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek.aac.m4a");
    let around = [CORE_FRAMES - 1, CORE_FRAMES, CORE_FRAMES + 1];
    for recording in [TONE, COVER, SEEK] {
        compare(recording, &around, STEP);
    }
}

#[test]
fn he_replays_noise_at_repeated_headers_and_primes_the_stereo_filters() {
    const TONE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.he-aac.m4a");
    const TICKS: &[u8] =
        include_bytes!("../../../music-player/desktop-app/fixture/ticks.he-aac-v2.m4a");
    // The 250 ms history sweep found its largest errors one sample before
    // frames 33,792 and 96,256. Headers repeat every ten double-rate packets.
    // Starting just after a missed header tests the newly cold sequence.
    let packet = 2 * CORE_FRAMES;
    let interval = 10 * packet;
    let after_header = interval + 2 * packet;
    // The original HE-AAC integration tests allow at most 0.001 on cold seeks.
    const COLD: f32 = 0.001;
    compare(
        TONE,
        &[33_792 - 1, after_header, 2 * interval + 2 * packet],
        COLD,
    );
    compare(
        TICKS,
        &[96_256 - 1, after_header, 5 * interval + packet],
        COLD,
    );
}
