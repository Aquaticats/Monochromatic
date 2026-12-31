//! A Vorbis muxer can timestamp the silent first window without declaring CodecDelay.
//! A repeated timestamp near the end must not discard either packet or prevent startup.

/// Use the real parser and both access modes on one synthetic recording.
use super::{
    Access,
    Cursor,
    ErrorKind,
    Opened,
    rest,
};
/// The input provides both complete packet headers and the original PCM reference.
use crate::matroska::Reader;
/// CodecPrivate has an EBML variable-length size.
use crate::matroska_block::read_vint;

/// Embed the synthetic track so an Android test runner needs no access to the build machine's paths.
const SOURCE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/first-sound.mkv");

/// One segment tick at the default Matroska scale.
const TICKS_PER_SECOND: u64 = 1_000;

/// What:
/// Write a two-byte EBML size for the small rewrapped elements.
/// Why:
/// The Vorbis setup packet exceeds the one-byte limit.
/// RFC 8794 section 6.2 reserves the all-ones size for unknown length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const element = (id, data) => [...id, ...uint16BE(0x4000 | data.length), ...data];
/// ```
fn element(
    id: &[u8],
    body: &[u8],
) -> Vec<u8> {
    const MARKER: u16 = 1 << 14;
    let size = u16::try_from(body.len()).expect("small fixture element");
    assert!(size < MARKER - 1);
    return [id, &(MARKER | size).to_be_bytes(), body].concat();
}

/// Reuse the first Vorbis track's header and discard video and alternate sound.
fn header(source: &[u8]) -> Vec<u8> {
    let mut file = element(
        &[0x1a, 0x45, 0xdf, 0xa3],
        &element(&[0x42, 0x82], b"matroska"),
    );
    file.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, u8::MAX]);
    let name = b"A_VORBIS";
    let mut track = element(&[0xd7], &[1]);
    track.extend(element(&[0x83], &[2]));
    track.extend(element(&[0x86], name));
    let id = [0x63, 0xa2];
    let selected = source
        .windows(name.len())
        .position(|s| return s == name)
        .expect("Vorbis");
    let setup = &source[selected + name.len()..];
    let offset = setup
        .windows(id.len())
        .position(|s| return s == id)
        .expect("CodecPrivate");
    let mut tail = &setup[offset + id.len()..];
    let (length, _) = read_vint(&mut tail).expect("CodecPrivate size");
    track.extend(element(&id, &tail[..length as usize]));
    file.extend(element(
        &[0x16, 0x54, 0xae, 0x6b],
        &element(&[0xae], &track),
    ));
    return file;
}

/// Adjust the last timestamp while keeping its packet intact.
#[derive(Clone, Copy)]
enum Tail {
    Regular,
    Repeated,
    Backward,
    Gap,
}

/// Split the recording into clusters so that a cold jump has to recover the sample grid.
/// A muxer rounded the primer to ticks before adding each rounded presentation time.
fn rewrap(tail: Tail) -> (Vec<u8>, Vec<f32>, u32) {
    let mut file = header(SOURCE);
    let mut reader = Reader::try_open(Cursor::new(SOURCE)).expect("source packets");
    let rate = reader.track.codec.rate();
    let ticks =
        |frames: u64| return (frames * TICKS_PER_SECOND + u64::from(rate) / 2) / u64::from(rate);
    let lead = ticks(u64::from(reader.track.delay));
    let mut packets = Vec::new();
    let mut frames = 0;
    while let Some(packet) = reader.next_packet().expect("source block") {
        // Leave out the last padded packet so no trim fields are needed in the SimpleBlocks.
        if packet.trim_end == 0 {
            let time = if packets.is_empty() {
                0
            } else {
                lead + ticks(frames)
            };
            frames += u64::from(packet.decoded_frames - packet.trim_start);
            packets.push((time, packet.data));
        }
    }
    let last = packets.len() - 1;
    let previous = packets[last - 1].0;
    match tail {
        Tail::Regular => {}
        Tail::Repeated => packets[last].0 = previous,
        Tail::Backward => packets[last].0 = previous - 1,
        Tail::Gap => packets[last].0 += TICKS_PER_SECOND,
    }
    for group in packets.chunks(packets.len().div_ceil(2)) {
        let base = group[0].0;
        let mut body = element(&[0xe7], &base.to_be_bytes());
        for (time, data) in group {
            let relative = i16::try_from(time - base).expect("cluster duration");
            // Track one, signed relative timestamp, keyframe, no lacing.
            let block = [&[0x81][..], &relative.to_be_bytes(), &[0x80], data].concat();
            body.extend(element(&[0xa3], &block));
        }
        file.extend(element(&[0x1f, 0x43, 0xb6, 0x75], &body));
    }
    let Opened::Ready(mut original) =
        Opened::open(Cursor::new(SOURCE), Access::Complete).expect("source")
    else {
        panic!("source has Vorbis audio");
    };
    let mut output = rest(&mut original);
    output.truncate(frames as usize * usize::from(original.channels()));
    return (file, output, rate);
}

/// Compare each requested suffix with sequential playback of the original packets.
fn check(tail: Tail) {
    let (file, expected, rate) = rewrap(tail);
    for mode in [Access::Complete, Access::Held] {
        let Opened::Ready(mut player) =
            Opened::open(Cursor::new(&file), mode).expect("valid Matroska")
        else {
            panic!("Vorbis with a complete header and packets must play");
        };
        let channels = usize::from(player.channels());
        let frames = expected.len() / channels;
        let seconds = |frame: usize| return frame as f64 / f64::from(rate);
        if mode == Access::Complete {
            assert_eq!(player.duration_secs(), seconds(frames));
        }
        for frame in [frames * 3 / 4, 1, frames - 1, 0] {
            player.seek_seconds(seconds(frame)).expect("Vorbis seek");
            let actual = rest(&mut player);
            let suffix = &expected[frame * channels..];
            assert_eq!(actual.len(), suffix.len(), "frame {frame}");
            assert!(actual == suffix, "sample mismatch at frame {frame}");
        }
    }
}

#[test]
fn an_implicit_primer_does_not_add_silence_or_shift_cluster_seeks() {
    check(Tail::Regular);
}

#[test]
fn a_repeated_vorbis_time_keeps_both_windows_and_their_samples() {
    check(Tail::Repeated);
}

/// The final two timestamps must remain in decoding order even if they can be equal.
#[test]
fn the_same_windows_in_reverse_timestamp_order_are_still_rejected() {
    let (file, _, _) = rewrap(Tail::Backward);
    let mut reader = Reader::try_open(Cursor::new(file)).expect("header");
    loop {
        match reader.next_packet() {
            Ok(Some(_)) => continue,
            Ok(None) => panic!("backward timestamp accepted"),
            Err(error) => {
                assert_eq!(error.kind(), ErrorKind::InvalidData);
                assert!(error.to_string().contains("timestamps overlap"));
                return;
            }
        }
    }
}

#[test]
fn an_actual_forward_gap_remains_in_the_packet_clock() {
    let (file, expected, rate) = rewrap(Tail::Gap);
    let mut reader = Reader::try_open(Cursor::new(file)).expect("header");
    let channels = usize::from(reader.track.codec.channels());
    let frames = (expected.len() / channels) as u64;
    while reader
        .next_packet()
        .expect("increasing timestamps")
        .is_some()
    {}
    let end = reader.known_duration_frames().expect("complete stream");
    let second = u64::from(rate);
    let tick = second.div_ceil(TICKS_PER_SECOND);
    assert!(end.abs_diff(frames + second) <= tick);
}
