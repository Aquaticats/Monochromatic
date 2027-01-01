//! Compare all CAF coding paths,
//! including variable-size Apple Lossless packets.
//! The test feeds the real previous player and shared probe identical bytes.

/// Generate linear PCM without duplicating the existing source tone on disk.
fn pcm() -> Vec<u8> {
    let original = include_bytes!("../../../music-player/desktop-app/fixture/tone.wav");
    let start = original
        .windows(4)
        .position(|id| return id == b"data")
        .expect("PCM data")
        + 8;
    let samples = &original[start..];
    let mut file = b"caff\0\x01\0\0desc".to_vec();
    file.extend_from_slice(&32_u64.to_be_bytes());
    file.extend_from_slice(&48000_f64.to_be_bytes());
    file.extend_from_slice(b"lpcm");
    // Little-endian LPCM, four bytes per stereo frame, one frame per packet.
    for field in [2_u32, 4, 1, 2, 16] {
        file.extend_from_slice(&field.to_be_bytes());
    }
    file.extend_from_slice(b"data");
    file.extend_from_slice(&(samples.len() as u64 + 4).to_be_bytes());
    file.extend_from_slice(&0_u32.to_be_bytes());
    file.extend_from_slice(samples);
    return file;
}

/// Check each CAF path against the previous player's samples.
#[test]
fn caf_matches_the_previous_samples() {
    let linear = pcm();
    for (name, bytes) in [
        ("tone-pcm.caf", linear.as_slice()),
        (
            "tone-ima.caf",
            include_bytes!("../../../music-player/desktop-app/fixture/tone-ima.caf"),
        ),
        (
            "tone-alac.caf",
            include_bytes!("../../../music-player/desktop-app/fixture/tone-alac.caf"),
        ),
        (
            "tone-aac.caf",
            include_bytes!("../../../music-player/desktop-app/fixture/tone-aac.caf"),
        ),
    ] {
        crate::mp3_speed_tests::verify(name, bytes);
    }
}

/// Measure each complete probe,
/// first block through end,
/// and primed midpoint seek.
#[test]
fn caf_start_playback_and_seek_meet_the_previous_cost() {
    let mut failures = Vec::new();
    let linear = pcm();
    for (name, bytes) in [
        ("tone-pcm.caf", linear.as_slice()),
        (
            "tone-ima.caf",
            include_bytes!("../../../music-player/desktop-app/fixture/tone-ima.caf"),
        ),
        (
            "tone-alac.caf",
            include_bytes!("../../../music-player/desktop-app/fixture/tone-alac.caf"),
        ),
        (
            "tone-aac.caf",
            include_bytes!("../../../music-player/desktop-app/fixture/tone-aac.caf"),
        ),
    ] {
        crate::mp3_speed_tests::time(name, bytes, &mut failures);
    }
    assert!(failures.is_empty(), "CAF speed checks failed {failures:?}");
}
