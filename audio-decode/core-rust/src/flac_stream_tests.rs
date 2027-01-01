//! FLAC packet layout and trim controls for both players.

/// What:
/// parse STREAMINFO separately from the demuxed packet.
/// Why:
/// channel count,
/// block bounds,
/// gapless delay and padding all affect output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StreamInfo, decodeFrame } from "./flac";
/// ```
use super::{
    StreamInfo,
    decode_frame,
    joined::PacketReader,
};

/// What:
/// the FLAC signature and metadata block header precede the 34-byte STREAMINFO payload.
/// Why:
/// use the same bytes as the demuxer without relying on it to choose packet boundaries.
const STREAMINFO: std::ops::Range<usize> = 8..42;

/// First packet boundaries from `ffprobe -show_entries packet=pos,size` on the player's tone.
const FIRST: std::ops::Range<usize> = 8288..9570;

/// Physical frame starts measured with FFprobe on the same recording.
const TONE_STARTS: [usize; 4] = [FIRST.start, FIRST.end, 10852, 12126];

/// Reproduce a single native packet containing every frame after a rewind.
/// The original sequential decode supplies the independent packet boundary controls.
#[test]
fn measure_joined_flac_replay_against_separate_frames() {
    // The previous demuxer can send exactly this suffix as one packet.
    let file = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
    let layout = StreamInfo::read(&file[STREAMINFO]).expect("tone layout");
    let mut packet = Box::from(&file[FIRST.start..]);
    let mut reader = PacketReader::default();
    // A normal single-frame consumer must still reject a joined packet.
    assert!(layout.decode_packet(&packet, 0, 0).is_err());
    assert!(!reader.verified_end());
    // Record elapsed time without imposing a machine-specific pass threshold.
    let start = std::time::Instant::now();
    let first = reader
        .decode(layout, &mut packet, 0, 0, Some(0))
        .expect("first block");
    let mut replay = vec![(0, first)];
    while let Some(frame) = reader.next_frame().expect("following block") {
        replay.push(frame);
    }
    let elapsed = start.elapsed();
    assert!(reader.verified_end());
    assert_eq!(replay.len(), TONE_STARTS.len());
    // Compare each returned block with an independently delineated frame.
    let mut position = 0;
    for (index, (actual, samples)) in replay.iter().enumerate() {
        let end = TONE_STARTS.get(index + 1).copied().unwrap_or(file.len());
        let expected = layout
            .decode_packet(&file[TONE_STARTS[index]..end], 0, 0)
            .expect("single packet");
        assert_eq!(*actual, position);
        assert_eq!(*samples, expected);
        position += (expected.len() / usize::from(layout.channels)) as i64;
    }
    eprintln!("FLAC replay decoded {position} stereo frames in {elapsed:?}");
}

/// A checksum must be checked at every physical boundary and sample counts must agree.
#[test]
fn joined_packets_do_not_hide_truncation_or_damage() {
    let file = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
    let layout = StreamInfo::read(&file[STREAMINFO]).expect("tone layout");
    let mut reader = PacketReader::default();
    // Missing an entire final frame still gives valid CRCs, but an incomplete recording.
    let mut short = Box::from(&file[FIRST.start..TONE_STARTS[3]]);
    reader
        .decode(layout, &mut short, 0, 0, Some(0))
        .expect("short stream start");
    while reader
        .next_frame()
        .expect("complete physical frame")
        .is_some()
    {
        assert!(!reader.verified_end());
    }
    assert!(!reader.verified_end());
    // Remove just one checksum byte from a joined pair.
    let mut truncated = Box::from(&file[FIRST.start..TONE_STARTS[2] - 1]);
    reader
        .decode(layout, &mut truncated, 0, 0, Some(0))
        .expect("intact prefix");
    assert!(reader.next_frame().is_err());
    assert!(!reader.verified_end());
    // Alter the first CRC. A fallback must receive the original bytes when decoding fails.
    let mut damaged: Box<[u8]> = Box::from(&file[FIRST.start..]);
    damaged[FIRST.len() - 1] ^= 1;
    let original = damaged.clone();
    assert!(reader.decode(layout, &mut damaged, 0, 0, Some(0)).is_err());
    assert_eq!(damaged, original);
    assert!(!reader.verified_end());
}

/// Reject gaps and distinguish a native rewind from ordinary container delay or padding.
#[test]
fn native_replay_needs_contiguous_frames_and_an_exact_timestamp() {
    let file = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
    let layout = StreamInfo::read(&file[STREAMINFO]).expect("tone layout");
    let mut reader = PacketReader::default();
    let mut packet = Box::from(&file[FIRST.start..]);
    // The joined path is limited to untrimmed, correctly timestamped native packets.
    assert!(reader.decode(layout, &mut packet, 0, 0, None).is_err());
    assert!(reader.decode(layout, &mut packet, 1, 0, Some(0)).is_err());
    assert!(reader.decode(layout, &mut packet, 0, 0, Some(1)).is_err());
    // Retain the first two blocks, omit the third, then add the final valid block.
    let mut gap = [&file[FIRST.start..TONE_STARTS[2]], &file[TONE_STARTS[3]..]]
        .concat()
        .into_boxed_slice();
    reader
        .decode(layout, &mut gap, 0, 0, Some(0))
        .expect("first block");
    assert!(reader.next_frame().expect("second block").is_some());
    assert!(reader.next_frame().is_err());
    assert!(!reader.verified_end());
    // Seeking to a later position cannot vouch for the missing start of the recording.
    let mut tail = Box::from(&file[FIRST.end..]);
    let start = i64::from(layout.max_block);
    reader
        .decode(layout, &mut tail, 0, 0, Some(start))
        .expect("tail start");
    while reader.next_frame().expect("tail packet").is_some() {
        assert!(!reader.verified_end());
    }
    assert!(!reader.verified_end());
}

/// Check actual interleaved samples,
/// including when either trim removes the entire block.
#[test]
fn stream_trims_preserve_whole_stereo_samples_and_saturate() {
    // Embed the same audio on the two player platforms.
    let file = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
    // Parse the stream's layout directly from the first metadata block.
    let stream = StreamInfo::read(&file[STREAMINFO]).expect("tone layout");
    assert_eq!(stream.sample_rate, 48_000);
    assert_eq!(stream.channels, 2);
    assert_eq!(stream.bits_per_sample, 16);
    // The independent frame API preserves both ends of this sound.
    let packet = &file[FIRST];
    let whole = decode_frame(packet, 16).expect("full first frame");
    // Each trim is in frames. A stereo frame contains two samples.
    let kept = stream.decode_packet(packet, 1, 2).expect("trimmed packet");
    assert_eq!(kept, whole[2..whole.len() - 4]);
    // A container can trim a packet away, including the final few frames.
    for (start, end) in [(u64::MAX, 0), (0, u64::MAX), (u64::MAX, u64::MAX)] {
        assert!(
            stream
                .decode_packet(packet, start, end)
                .expect("all trimmed")
                .is_empty()
        );
    }
}

/// Reject a corrupt stream layout before any block sizes affect channel allocation.
#[test]
fn invalid_stream_bounds_and_conflicting_frames_are_rejected() {
    // Use real frame bytes and modify just the declared stream parameters.
    let file = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
    let metadata = &file[STREAMINFO];
    assert!(StreamInfo::read(&metadata[1..]).is_err());
    // The first four bytes store the minimum and maximum block sizes.
    for (min, max) in [(15_u16, 16_u16), (32, 31)] {
        let mut invalid = metadata.to_vec();
        invalid[..2].copy_from_slice(&min.to_be_bytes());
        invalid[2..4].copy_from_slice(&max.to_be_bytes());
        assert!(StreamInfo::read(&invalid).is_err());
    }
    // A zero rate is reserved for non-audio data. Depth one is outside the FLAC format.
    let mut invalid = metadata.to_vec();
    invalid[10..12].fill(0);
    invalid[12] &= 0x0f;
    assert!(StreamInfo::read(&invalid).is_err());
    let mut too_shallow = metadata.to_vec();
    too_shallow[12] &= 0xfe;
    too_shallow[13] &= 0x0f;
    assert!(StreamInfo::read(&too_shallow).is_err());
    // The unmodified packet must play with its real layout.
    let stream = StreamInfo::read(metadata).expect("valid tone layout");
    let packet = &file[FIRST];
    assert!(stream.decode_packet(packet, 0, 0).is_ok());
    // Change one property at a time, retaining all other valid fields.
    for conflict in [
        StreamInfo {
            sample_rate: 44_100,
            ..stream
        },
        StreamInfo {
            channels: 1,
            ..stream
        },
        StreamInfo {
            max_block: 16,
            ..stream
        },
        StreamInfo {
            bits_per_sample: 8,
            ..stream
        },
    ] {
        assert!(conflict.decode_packet(packet, 0, 0).is_err());
    }
}

/// The frame rate code zero requires STREAMINFO for frequencies beyond header encodings.
#[test]
fn high_rate_stream_uses_its_full_twenty_bit_frequency() {
    // FFprobe locates the first audio packet after 8288 bytes of metadata.
    let file =
        include_bytes!("../../../music-player/desktop-app/fixture/invented-flac-768khz.flac");
    let stream = StreamInfo::read(&file[STREAMINFO]).expect("high-rate layout");
    assert_eq!(stream.sample_rate, 768_000);
    let samples = stream
        .decode_packet(&file[8288..8288 + 368], 0, 0)
        .expect("first high-rate packet");
    // The signed 16-bit reference starts with a zero pair followed by a pair at 10.
    let next = 10.0 / 32768.0;
    assert_eq!(samples[..4], [0.0, 0.0, next, next]);
}
