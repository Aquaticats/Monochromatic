//! Read the player's own Ogg Opus fixtures and independently decode every packet.
//! The counts and final positions come from ffprobe n9.1 with
//! `-count_packets -select_streams a:0 -show_entries stream=duration_ts,nb_read_packets`.
//! The PCM timeline follows RFC 7845 section 4.5,
//! including a positive starting position.

use super::OpusReader;
use crate::opus::RATE;
use ::opus as reference;
use std::io::Cursor;
use std::io::ErrorKind;
use std::time::Instant;

/// What:
/// Embed repository fixtures in the test binary only.
/// Why:
/// Tests run independently of the working directory and installed media tools.
/// In TypeScript,
/// `readFileSync(new URL(name, import.meta.url))`.
const TONE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.opus");
const SHORT: &[u8] =
    include_bytes!("../../../music-player/desktop-app/fixture/tone-short-2.5.opus");
const SEEK: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek.opus");
const OFFSET: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/offset.opus");
const NO_SOUND: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/nosound.opus");

/// Compare output lengths against the dev-only C decoder.
/// A full packet can represent at most 120 milliseconds per channel (RFC 6716 section 3.2.5).
fn check(
    source: &[u8],
    packets: usize,
    first_frame: u64,
    final_granule: u64,
) {
    let mut reader = OpusReader::open(source).expect("player fixture headers");
    let channels = match reader.header().channels {
        1 => reference::Channels::Mono,
        2 => reference::Channels::Stereo,
        _ => panic!("unexpected player fixture layout"),
    };
    let mut decoder = reference::Decoder::new(RATE, channels).expect("reference decoder");
    let max_frames = RATE as usize * 120 / 1000;
    let mut audio = vec![0.0; max_frames * usize::from(reader.header().channels)];
    let mut pos = first_frame;
    let mut skipped = 0;
    for _ in 0..packets {
        let packet = reader.next_packet().expect("intact page").expect("packet");
        let frames = decoder
            .decode_float(&packet.data, &mut audio, false)
            .expect("reference accepts packet");
        assert_eq!(packet.decoded_frames as usize, frames);
        assert_eq!(packet.start_frame, pos);
        skipped += packet.trim_start;
        pos += u64::from(packet.decoded_frames - packet.trim_start - packet.trim_end);
    }
    assert_eq!(skipped, u32::from(reader.header().pre_skip));
    assert_eq!(pos, final_granule - u64::from(skipped));
    assert_eq!(reader.bytes_read(), source.len() as u64);
    assert!(reader.next_packet().expect("clean EOS").is_none());
}

#[test]
fn packet_counts_and_audible_ranges_match_the_player_fixtures() {
    check(TONE, 16, 0, 14_712);
    check(SHORT, 121, 0, 14_520);
    check(SEEK, 61, 0, 57_912);
    // A single final page carrying an initial offset must be timed backwards.
    // Each 20 ms packet accounts for 960 frames, including the pre-skip.
    let packet_count = 16;
    let final_position = 38_712;
    let first = final_position - packet_count as u64 * u64::from(RATE / 50);
    check(OFFSET, packet_count, first, final_position);
}

/// The linear packet lengths are checked against the reference C decoder in
/// packet_counts_and_audible_ranges_match_the_player_fixtures.
/// Seeking must retain every encoded byte and both trims to the end of the track.
#[test]
fn seeking_returns_the_reference_packet_suffix_for_each_player_fixture() {
    for source in [TONE, SHORT, SEEK, OFFSET] {
        let mut linear = OpusReader::open(source).expect("linear headers");
        let mut packets = Vec::new();
        while let Some(next) = linear.next_packet().expect("linear read") {
            packets.push(next);
        }
        let duration = linear.known_duration_frames().expect("saw EOS");
        let mut reader = OpusReader::open(Cursor::new(source)).expect("seekable headers");
        assert_eq!(reader.known_duration_frames(), None);
        assert_eq!(reader.duration_frames().expect("metadata"), Some(duration));
        assert_eq!(
            reader.next_packet().expect("first").as_ref(),
            packets.first()
        );
        for target in [duration / 2, duration - 1, 0, 1] {
            reader.seek_to_frame(target).expect("accurate packet");
            let goal = packets[0].start_frame + target;
            let index = if target == 0 {
                0
            } else {
                packets.partition_point(|packet| return packet.start_frame <= goal) - 1
            };
            for expected in &packets[index..] {
                assert_eq!(
                    reader.next_packet().expect("seek read").as_ref(),
                    Some(expected)
                );
            }
            assert!(reader.next_packet().expect("end").is_none());
        }
    }
}

#[test]
fn a_final_page_shorter_than_pre_skip_is_invalid_under_rfc_7845() {
    let mut reader = OpusReader::open(NO_SOUND).expect("complete headers");
    // The player fixture contains a valid header with more delay than decoded audio.
    assert!(u64::from(reader.header().pre_skip) > 5_112);
    let error = reader.next_packet().expect_err("pre-skip past the end");
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn measure_page_verification_and_packet_framing_on_the_seek_fixture() {
    let start = Instant::now();
    let mut reader = OpusReader::open(SEEK).expect("seek fixture");
    let mut frames = 0u64;
    while let Some(packet) = reader.next_packet().expect("valid packet") {
        frames += u64::from(packet.decoded_frames - packet.trim_start - packet.trim_end);
    }
    let elapsed = start.elapsed();
    assert_eq!(frames, 57_912 - u64::from(reader.header().pre_skip));
    eprintln!("Ogg Opus framing: {frames} audible frames in {elapsed:?}");
}

/// The original granule timeline drives the duration and bit rate in File details.
/// A missing audible packet is still useful metadata.
#[test]
fn file_details_preserves_the_container_clock_even_on_cropped_and_silent_files() {
    for (data, channel_count, frames) in [
        (TONE, 2, 14712),
        (SHORT, 2, 14520),
        (SEEK, 1, 57912),
        (OFFSET, 2, 38712),
        (NO_SOUND, 1, 5112),
    ] {
        let description = super::Description::read(&mut Cursor::new(data)).expect("Opus metadata");
        assert_eq!(description.codec, "Opus");
        assert_eq!(description.channels, channel_count);
        assert_eq!(description.rate, RATE);
        // FFmpeg n9.1 duration_ts includes the initial position and pre-skip.
        assert_eq!(description.frames, Some(frames));
        let comments = description.comments();
        assert!(!comments.starts_with(b"OpusTags"));
        assert!(
            comments
                .windows(b"libopus".len())
                .any(|text| return text == b"libopus")
        );
    }
}
