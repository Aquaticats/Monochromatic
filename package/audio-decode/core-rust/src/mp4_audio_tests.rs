//! Match every sample before and after the ISO container adds its headers.
//! This includes the actual sign and amplitude of QuickTime big-endian fl32.

#[path = "mp4_audio_fixture_tests.rs"]
mod fixture;

use crate::playback::{
    Access,
    Opened,
    Track,
};
use std::io::Cursor;

fn open(
    bytes: &[u8],
    access: Access,
) -> Box<Track<Cursor<&[u8]>>> {
    let Opened::Ready(track) = Opened::open(Cursor::new(bytes), access).expect("read") else {
        panic!("unsupported fixture");
    };
    return track;
}

fn drain(track: &mut Track<Cursor<&[u8]>>) -> Vec<f32> {
    let mut output = Vec::new();
    loop {
        let block = track.next_chunk().expect("decoded audio");
        if block.is_empty() {
            return output;
        }
        output.extend(block);
    }
}

#[test]
fn quicktime_and_mp4_preserve_pcm_and_seek_exactly_like_their_inputs() {
    for case in fixture::cases() {
        let mut reference = open(case.source, Access::Complete);
        let expected = drain(&mut reference);
        assert!(expected.iter().any(|&value| return value > 0.0));
        assert!(expected.iter().any(|&value| return value < 0.0));
        let width = usize::from(reference.channels());
        let frames = expected.len() / width;
        for access in [Access::Held, Access::Complete] {
            let mut stream = open(&case.bytes, access);
            assert!(matches!(*stream, Track::Mp4(_)), "{}", case.name);
            assert_eq!(stream.channels(), reference.channels(), "{}", case.name);
            assert_eq!(stream.rate(), reference.rate(), "{}", case.name);
            assert_eq!(
                stream.duration_secs(),
                frames as f64 / f64::from(stream.rate()),
                "{}",
                case.name
            );
            assert!(drain(&mut stream) == expected, "{} sequential", case.name);
            for at in [frames / 4, frames * 3 / 4, frames - 1, frames, 0] {
                let seconds = at as f64 / f64::from(stream.rate());
                stream.seek_seconds(seconds).expect("seek");
                let heard = drain(&mut stream);
                let suffix = &expected[at * width..];
                assert_eq!(heard.len(), suffix.len(), "{} length at {at}", case.name);
                // AAC perceptual noise has a history. Compare against the exact
                // same reset and seek in the original M4A as well as the player's
                // existing 0.001 maximum error from uninterrupted playback.
                if case.name == "MOV AAC" {
                    reference.seek_seconds(seconds).expect("seek original");
                    assert!(heard == drain(&mut reference), "{} seek to {at}", case.name);
                    let worst = heard
                        .iter()
                        .zip(suffix)
                        .map(|(a, b)| return (a - b).abs())
                        .fold(0.0_f32, f32::max);
                    assert!(
                        worst <= 0.001,
                        "{} at {at} changed a sample by {worst}",
                        case.name
                    );
                } else {
                    assert!(heard == suffix, "{} seek to {at}", case.name);
                }
            }
        }
    }
}

#[test]
fn inconsistent_pcm_depth_flac_configuration_and_nonfinite_samples_are_rejected() {
    let cases = fixture::cases();
    for (name, marker, offset, change) in [
        ("MOV sowt", b"sowt", 22, 0xff),
        ("MOV in24", b"enda", 5, 2),
        ("MOV in24", b"in24", 43, 1),
        ("MP4 FLAC", b"dfLa", 11, 1),
        ("MOV fl32", b"mdat", 4, 0x7f),
    ] {
        let mut bytes = cases
            .iter()
            .find(|case| return case.name == name)
            .expect("case")
            .bytes
            .clone();
        let at = bytes
            .windows(marker.len())
            .position(|part| return part == marker)
            .expect("marker")
            + offset;
        bytes[at] = change;
        if marker == b"mdat" {
            bytes[at..at + 4].copy_from_slice(&f32::NAN.to_be_bytes());
        }
        let Opened::Other(original) =
            Opened::open(Cursor::new(&bytes), Access::Complete).expect("reject")
        else {
            panic!("claimed malformed {name}");
        };
        assert_eq!(original.position(), 0);
    }
}
