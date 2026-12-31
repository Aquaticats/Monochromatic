//! Audio content must remain addressable relative to a nonzero origin,
//! even after one or more ID3 tags and unrelated zero padding.

/// Exercise the shared factory and the standalone prefix reader on identical bytes.
use super::locate;
use crate::playback::{
    Access,
    Opened,
    Track,
};
use std::io::{
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// A complete ID3v2.4 metadata block from the generated MP3 control.
const TAGGED: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.mp3");

/// The leading lengths in ordinary MP4 files contain zeros.
/// They are part of the signature.
#[test]
fn file_type_box_and_nonprefixed_streams_preserve_their_position() {
    for magic in [b"\x00\x00\x00\x20ftyp", b"fLaCdata", b"OggS\0\x02\0\0"] {
        let before = b"outer";
        let mut input = Cursor::new([before.as_slice(), magic.as_slice()].concat());
        input.set_position(before.len() as u64);
        let at = input.position();
        assert_eq!(locate(&mut input).expect("prefix"), Some((at, *magic)));
        assert_eq!(input.position(), at);
    }
}

#[test]
fn repeated_tags_and_padding_allow_all_original_content_routes() {
    // The MP3 control begins with a ten-byte metadata header and 35 payload bytes.
    let id3 = &TAGGED[..45];
    for bytes in [
        include_bytes!("../../../music-player/desktop-app/fixture/tone.flac").as_slice(),
        include_bytes!("../../../music-player/desktop-app/fixture/tone.wav"),
        include_bytes!("../../../music-player/desktop-app/fixture/tone.ogg"),
        include_bytes!("../../../music-player/desktop-app/fixture/tone.opus"),
        include_bytes!("../../../music-player/desktop-app/fixture/tone-flac.oga"),
        include_bytes!("../../../music-player/desktop-app/fixture/tone.webm"),
        include_bytes!("../../../music-player/desktop-app/fixture/tone.aac"),
        TAGGED,
    ] {
        let payload = [id3, &[0; 16], id3, &[0; 3], bytes].concat();
        for mode in [Access::Held, Access::Complete] {
            let Opened::Ready(mut direct) = Opened::open(Cursor::new(bytes), mode).expect("plain")
            else {
                panic!("unprefixed reference");
            };
            let Opened::Ready(mut prefixed) =
                Opened::open(Cursor::new(payload.as_slice()), mode).expect("prefixed")
            else {
                panic!("signature hidden behind ID3 {:?}", &bytes[..4]);
            };
            assert_eq!(
                std::mem::discriminant::<Track<Cursor<&[u8]>>>(&direct),
                std::mem::discriminant(&*prefixed)
            );
            let first = direct.next_chunk().expect("reference");
            assert!(!first.is_empty());
            assert!(prefixed.next_chunk().expect("first") == first);
            prefixed.seek_seconds(0.0).expect("rewind after metadata");
            assert!(prefixed.next_chunk().expect("replay") == first);
        }
    }
}

#[test]
fn unsupported_after_a_valid_tag_and_malformed_tags_restore_the_initial_cursor() {
    let before = b"embedded";
    for suffix in [
        [&TAGGED[..45], b"unrelated payload"].concat(),
        b"ID3\xff\x00\x00\x00\x00\x00\x00fLaCdata".to_vec(),
        b"ID3\x04\x00\x00\x80\x00\x00\x00fLaCdata".to_vec(),
        b"ID3".to_vec(),
        vec![0; super::PADDING_LIMIT as usize + 1],
    ] {
        let mut input = Cursor::new([before.as_slice(), &suffix].concat());
        input.set_position(before.len() as u64);
        let Opened::Other(mut returned) = Opened::open(input, Access::Complete).expect("probe")
        else {
            panic!("invalid prefix or unknown format was accepted");
        };
        assert_eq!(
            returned.stream_position().expect("tell"),
            before.len() as u64
        );
        let mut recovered = Vec::new();
        returned
            .read_to_end(&mut recovered)
            .expect("source returned");
        assert!(recovered == suffix);
    }
}

/// Preserve a drive error even when the first eight bytes look like zero padding.
#[test]
fn failed_padding_scan_propagates_the_underlying_error() {
    struct Interrupted(Cursor<Vec<u8>>);
    impl Seek for Interrupted {
        fn seek(
            &mut self,
            pos: SeekFrom,
        ) -> std::io::Result<u64> {
            return self.0.seek(pos);
        }
    }
    impl Read for Interrupted {
        fn read(
            &mut self,
            out: &mut [u8],
        ) -> std::io::Result<usize> {
            if self.0.position() != 0 {
                return Err(ErrorKind::WouldBlock.into());
            }
            return self.0.read(out);
        }
    }
    let mut input = Interrupted(Cursor::new(vec![0; super::SIGNATURE]));
    assert_eq!(
        locate(&mut input).expect_err("source paused").kind(),
        ErrorKind::WouldBlock
    );
    assert_eq!(input.0.position(), 0);
}
