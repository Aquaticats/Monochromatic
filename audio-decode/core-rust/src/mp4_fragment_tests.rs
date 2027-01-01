//! Compare fragmented and progressive versions of the same ALAC and AAC packets.

#[path = "mp4_fragment_fixture_tests.rs"]
mod fixture;

use super::{
    Reader,
    tests::{
        Held,
        Partial,
    },
};
use crate::playback::{
    Access,
    Opened,
    Track,
};
use std::{
    cell::Cell,
    io::{
        Cursor,
        ErrorKind,
    },
};

const SOURCE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek.alac.m4a");

fn open(
    bytes: &[u8],
    access: Access,
) -> Box<Track<Cursor<&[u8]>>> {
    let Opened::Ready(track) = Opened::open(Cursor::new(bytes), access).expect("MP4 source") else {
        panic!("expected native MP4 playback");
    };
    assert!(matches!(*track, Track::Mp4(_)));
    return track;
}

fn drain(player: &mut Track<Cursor<&[u8]>>) -> Vec<f32> {
    let mut pcm = Vec::new();
    loop {
        let samples = player.next_chunk().expect("audio");
        if samples.is_empty() {
            return pcm;
        }
        pcm.extend(samples);
    }
}

fn offset(
    file: &[u8],
    name: &[u8; 4],
    index: usize,
) -> usize {
    return file
        .windows(name.len())
        .enumerate()
        .filter_map(|(position, bytes)| return (bytes == name).then_some(position))
        .nth(index)
        .expect("fixture field")
        + name.len();
}

#[test]
fn fragmented_mp4_matches_every_sample_across_forward_backward_and_end_seeks() {
    let file = fixture::fragmented(SOURCE);
    let mut source = open(SOURCE, Access::Complete);
    let original = drain(&mut source);
    let width = source.channels() as usize;
    let frames = original.len() / width;
    let second = offset(&file, b"tfdt", 1);
    let boundary = super::boxes::word(&file, second + size_of::<u64>())
        .expect("second fragment start") as usize;
    for access in [Access::Held, Access::Complete] {
        let mut stream = open(&file, access);
        assert_eq!(stream.duration_secs(), source.duration_secs());
        // Seek ahead before streaming through any of the intervening fragments.
        for target in [
            frames - 1,
            boundary - 1,
            boundary,
            boundary + 1,
            frames,
            frames + 1,
            0,
        ] {
            stream
                .seek_seconds(target as f64 / f64::from(stream.rate()))
                .expect("jump");
            assert_eq!(drain(&mut stream), original[target.min(frames) * width..]);
        }
        assert_eq!(stream.largest_packet_bytes(), source.largest_packet_bytes());
        assert_eq!(stream.duration_secs(), source.duration_secs());
    }
}

#[test]
fn fragmented_aac_keeps_unedited_priming_and_honors_a_short_final_run() {
    // The original edit starts at tick 1024 and presents 14,400 stereo
    // frames. In the fragment, tfdt starts at zero and there is no edit.
    // The last trun duration still limits the last transform to 64 frames.
    const TONE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.aac.m4a");
    let file = fixture::fragmented(TONE);
    let mut source = open(TONE, Access::Complete);
    let edited = drain(&mut source);
    let width = usize::from(source.channels());
    let priming = crate::aac::CORE_FRAMES;
    let expected = priming + edited.len() / width;
    assert_ne!(expected % priming, 0);
    for access in [Access::Held, Access::Complete] {
        let mut stream = open(&file, access);
        let unedited = drain(&mut stream);
        assert_eq!(unedited.len(), expected * width);
        assert!(unedited[priming * width..] == edited);
        assert_eq!(
            stream.duration_secs(),
            expected as f64 / f64::from(source.rate())
        );
        let last = expected - expected % priming;
        stream
            .seek_seconds(last as f64 / f64::from(source.rate()))
            .expect("last transform");
        let tail = drain(&mut stream);
        assert_eq!(tail.len(), (expected - last) * width);
        // Match the AAC-LC seek budget of one signed 16-bit step.
        assert!(
            tail.iter()
                .zip(&unedited[last * width..])
                .all(|(a, b)| return (a - b).abs() <= 1.0 / 32_768.0)
        );
    }
}

#[test]
fn held_fragment_opens_with_only_one_packet_and_updates_unknown_duration_at_eof() {
    let mut file = fixture::fragmented(SOURCE);
    let duration = offset(&file, b"mdhd", 0) + size_of::<[u32; 4]>();
    file[duration..duration + size_of::<u32>()].fill(0);
    let mut original = open(SOURCE, Access::Complete);
    let first = original.next_chunk().expect("sound");
    let start = offset(&file, b"mdat", 0);
    let size =
        super::boxes::word(&file, offset(&file, b"trun", 0) + size_of::<[u32; 3]>()).expect("size");
    let complete = Held(Cursor::new(&file[..start + size as usize]));
    let Opened::Ready(mut held) = Opened::open(complete, Access::Held).expect("probe") else {
        panic!("unexpected reader fallback");
    };
    assert_eq!(held.duration_secs(), 0.0);
    assert_eq!(held.next_chunk().expect("first"), first);
    assert!(matches!(held.next_chunk(), Err(error) if error.kind()==ErrorKind::WouldBlock));
    let mut available = open(&file, Access::Held);
    assert_eq!(available.duration_secs(), 0.0);
    assert_eq!(available.next_chunk().expect("first"), first);
    assert_eq!(drain(&mut available), drain(&mut original));
    assert_eq!(available.duration_secs(), original.duration_secs());
}

#[test]
fn interrupted_forward_seek_retries_the_fragment_header_and_the_requested_packet() {
    let file = fixture::fragmented(SOURCE);
    let interrupt_after = Cell::new(None);
    let bytes = Cell::new(0);
    let partial = Partial {
        file: Cursor::new(&file),
        interrupt_after: &interrupt_after,
        bytes: &bytes,
    };
    let mut reader =
        Reader::try_open_held(partial, file.len()).unwrap_or_else(|(_, error)| panic!("{error}"));
    let mut original = Reader::try_open(Cursor::new(SOURCE), SOURCE.len())
        .unwrap_or_else(|(_, error)| panic!("{error}"));
    assert_eq!(
        reader.next_packet().expect("read").expect("first").number,
        0
    );
    let indexed = reader.clock().packet_count();
    let target = original.clock().frames() - 1;
    reader.seek_to_frame(target);
    interrupt_after.set(Some(1));
    assert!(matches!(reader.next_packet(), Err(error) if error.kind()==ErrorKind::WouldBlock));
    assert_eq!(reader.clock().packet_count(), indexed);
    original.seek_to_frame(target);
    let expected = original.next_packet().expect("reference").expect("last");
    let actual = reader.next_packet().expect("retry").expect("last");
    assert_eq!(actual.number, expected.number);
    assert_eq!(actual.bytes, expected.bytes);
    assert!(reader.next_packet().expect("end").is_none());
}

#[test]
fn malformed_fragment_counts_offsets_defaults_and_discontinuities_are_rejected() {
    let file = fixture::fragmented(SOURCE);
    for (name, occurrence, field, value) in [
        (b"trex", 0, 1, 0),
        (b"trex", 0, 2, 2),
        (b"trex", 0, 3, 0),
        (b"tfhd", 0, 1, u32::MAX),
        (b"tfdt", 1, 2, 1),
        (b"trun", 0, 1, u32::MAX),
        (b"trun", 0, 2, 0),
        (b"trun", 0, 2, u32::MAX),
        (b"trun", 0, 3, 0),
        (b"trun", 0, 3, u32::MAX),
    ] {
        let mut bad = file.clone();
        let at = offset(&file, name, occurrence) + field * size_of::<u32>();
        bad[at..at + size_of::<u32>()].copy_from_slice(&value.to_be_bytes());
        let Ok(mut candidate) = Reader::try_open(Cursor::new(&bad), bad.len()) else {
            assert_eq!(name, b"trex");
            continue;
        };
        loop {
            match candidate.next_packet() {
                Ok(Some(_)) => continue,
                Ok(None) => panic!("claimed malformed {name:?} field {field}"),
                Err(error) => {
                    assert!(matches!(
                        error.kind(),
                        ErrorKind::InvalidData | ErrorKind::Unsupported
                    ));
                    break;
                }
            }
        }
    }
}
