//! HE-AAC access units from the synthetic player fixtures.
//! Positions,
//! lengths and configuration bytes come from FFprobe packet and stream reports.
//! App tests also run the complete files through each real container reader.

use super::Decoder;
use std::io::ErrorKind;
use std::time::Instant;

// The fixtures both double the 1024-sample AAC core block and emit stereo.
const FRAMES: usize = 2 * super::CORE_FRAMES;
const CHANNELS: usize = 2;
const TONE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.he-aac.m4a");
const TICKS: &[u8] =
    include_bytes!("../../../music-player/desktop-app/fixture/ticks.he-aac-v2.m4a");
pub(super) const HE: &[u8] = &[0x2b, 0x92, 0x08, 0x00];
const HE_V2: &[u8] = &[0xeb, 0x09, 0x88, 0x00];

/// What:
/// Decode adjacent packets,
/// trim in frames and rewind to the same samples.
/// Why:
/// A fully trimmed packet still seeds the next packet's overlap history.
/// In TypeScript,
/// `compare(afterTrim, secondPacket.slice(front, end))`.
fn check_packets(
    config: &[u8],
    rate: u32,
    first: &[u8],
    second: &[u8],
) {
    let mut decoder = Decoder::open(config).expect("HE-AAC header");
    assert_eq!(decoder.rate(), rate);
    assert_eq!(decoder.packet_frames() as usize, FRAMES);
    assert_eq!(usize::from(decoder.channels()), CHANNELS);
    assert!(decoder.high_efficiency());
    let start = Instant::now();
    let beginning = decoder.decode(first, 0, 0).expect("beginning");
    let following = decoder.decode(second, 0, 0).expect("next block");
    let elapsed = start.elapsed();
    assert_eq!(beginning.len(), FRAMES * CHANNELS);
    assert_eq!(following.len(), beginning.len());
    assert!(following.iter().any(|sample| return *sample != 0.0));
    decoder.reset();
    assert!(
        decoder
            .decode(first, u64::MAX, 0)
            .expect("priming")
            .is_empty()
    );
    let front = FRAMES / 4;
    let end = FRAMES / 2;
    let trimmed = decoder
        .decode(second, front as u64, (FRAMES - end) as u64)
        .expect("trim");
    assert_eq!(trimmed, following[front * CHANNELS..end * CHANNELS]);
    decoder.reset();
    assert_eq!(decoder.decode(first, 0, 0).expect("restart"), beginning);
    assert!(
        decoder
            .decode(second, 1, u64::MAX)
            .expect("end trim")
            .is_empty()
    );
    eprintln!("HE-AAC at {rate} Hz, {} frames in {elapsed:?}", FRAMES * 2);
}

/// Reuse this packet when testing reconstruction after a seek.
pub(super) fn header_packet() -> &'static [u8] {
    return &TONE[44..322];
}

#[test]
fn high_frequency_reconstruction_and_parametric_stereo_preserve_the_output_clock() {
    check_packets(HE, 44_100, header_packet(), &TONE[322..627]);
    check_packets(HE_V2, 48_000, &TICKS[48..218], &TICKS[218..389]);
}

#[test]
fn low_complexity_blocks_trim_and_reset_the_entire_history() {
    // FFprobe packet offsets for the 48 kHz stereo fixture.
    let data = include_bytes!("../../../music-player/desktop-app/fixture/tone.aac.m4a");
    let mut decoder = Decoder::open(&[0x11, 0x90, 0x56, 0xe5, 0]).expect("AAC-LC");
    assert_eq!(decoder.rate(), 48_000);
    assert_eq!(usize::from(decoder.channels()), CHANNELS);
    assert!(!decoder.high_efficiency());
    assert_eq!(decoder.packet_frames() as usize, super::CORE_FRAMES);
    let first = &data[44..347];
    let second = &data[347..743];
    let start = Instant::now();
    let opening = decoder.decode(first, 0, 0).expect("priming");
    let following = decoder.decode(second, 0, 0).expect("sound");
    assert_eq!(opening.len(), super::CORE_FRAMES * CHANNELS);
    assert_eq!(following.len(), opening.len());
    assert!(following.iter().any(|sample| return *sample != 0.0));
    decoder.reset();
    assert!(
        decoder
            .decode(first, u64::MAX, 0)
            .expect("trim priming")
            .is_empty()
    );
    assert_eq!(
        decoder.decode_borrowed(second, 1, 1).expect("trim"),
        &following[CHANNELS..following.len() - CHANNELS]
    );
    decoder.reset();
    assert_eq!(
        decoder.decode_borrowed(first, 0, 0).expect("rewind"),
        opening
    );
    eprintln!("AAC-LC, reset and trim in {:?}", start.elapsed());
}

#[test]
fn missing_configuration_truncated_packets_and_unsupported_profiles_are_rejected() {
    assert!(Decoder::open(&[]).is_err());
    // Audio object type 1 is AAC Main.
    assert!(
        matches!(Decoder::open(&[0x0a, 0x10]), Err(error) if error.kind() == ErrorKind::Unsupported)
    );
    let mut decoder = Decoder::open(HE).expect("HE-AAC configuration");
    assert_eq!(
        decoder
            .decode(&[], 0, 0)
            .expect_err("missing packet")
            .kind(),
        ErrorKind::InvalidData
    );
}
