//! Only top-level metadata can follow the final complete movie box.
//! The AAC samples must be identical with and without valid trailers.

use crate::playback::{
    Access,
    Opened,
    Track,
};
use std::io::Cursor;

const AAC: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.aac.m4a");
const ALAC: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.alac.m4a");

/// A paired APEv2 tag with no fields and an ordinary ID3v1 record.
fn trailers() -> (Vec<u8>, [u8; 128]) {
    let mut ape = Vec::new();
    // Header present in both records, header marker in the first.
    for flags in [0xa000_0000_u32, 0x8000_0000] {
        ape.extend_from_slice(b"APETAGEX");
        for value in [2000_u32, 32, 0, flags, 0, 0] {
            ape.extend_from_slice(&value.to_le_bytes());
        }
    }
    let mut id3 = [0; 128];
    id3[..3].copy_from_slice(b"TAG");
    return (ape, id3);
}

fn play(
    bytes: &[u8],
    access: Access,
) -> Vec<f32> {
    let Opened::Ready(mut source) = Opened::open(Cursor::new(bytes), access).expect("MP4") else {
        panic!("tagged movie declined");
    };
    assert!(matches!(*source, Track::Mp4(_)));
    let mut samples = Vec::new();
    loop {
        let block = source.next_chunk().expect("decoded MP4");
        if block.is_empty() {
            return samples;
        }
        samples.extend(block);
    }
}

#[test]
fn trailers_after_the_last_box_do_not_change_samples() {
    let (ape, id3) = trailers();
    for movie in [AAC, ALAC] {
        let expected = play(movie, Access::Complete);
        assert!(!expected.is_empty());
        for trailer in [
            ape.as_slice(),
            id3.as_slice(),
            &[ape.as_slice(), &id3].concat(),
        ] {
            let bytes = [movie, trailer].concat();
            assert!(play(&bytes, Access::Complete) == expected);
            assert!(play(&bytes, Access::Held) == expected);
        }
    }
}

#[test]
fn unrelated_bytes_before_metadata_still_fail_the_box_check() {
    let (mut ape, id3) = trailers();
    ape[16] = 1;
    for tail in [ape.as_slice(), &[b"unrecognized".as_slice(), &id3].concat()] {
        let bytes = [AAC, tail].concat();
        let Opened::Other(input) =
            Opened::open(Cursor::new(bytes), Access::Complete).expect("unrecognized trailer")
        else {
            panic!("invalid trailing data claimed");
        };
        assert_eq!(input.position(), 0);
    }
}
