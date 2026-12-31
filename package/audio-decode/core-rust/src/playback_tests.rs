//! Exercise the public probe at the point where the player hands over a byte source.

use super::{
    Access,
    Opened,
    Track,
};
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};
use std::path::Path;

/// A held read can be interrupted by a new song.
/// Even a seek is an error on a pipe.
struct Cancelled {
    seekable: bool,
}

impl Read for Cancelled {
    fn read(
        &mut self,
        _: &mut [u8],
    ) -> io::Result<usize> {
        assert!(self.seekable, "read from a forward-only stream");
        return Err(ErrorKind::WouldBlock.into());
    }
}

impl Seek for Cancelled {
    fn seek(
        &mut self,
        requested: SeekFrom,
    ) -> io::Result<u64> {
        assert!(self.seekable, "seek on a forward-only stream");
        assert!(matches!(
            requested,
            SeekFrom::Current(0) | SeekFrom::Start(0)
        ));
        return Ok(0);
    }
}

#[test]
fn pipes_are_untouched_and_cancelled_reads_do_not_trigger_another_decoder() {
    let pipe = Cancelled {
        seekable: false,
    };
    assert!(matches!(
        Opened::open(pipe, Access::ForwardOnly),
        Ok(Opened::Other(_))
    ));
    let interrupted = Cancelled {
        seekable: true,
    };
    let Err(error) = Opened::open(interrupted, Access::Held) else {
        panic!("expected a cancellation");
    };
    assert_eq!(error.kind(), ErrorKind::WouldBlock);
}

#[test]
fn unrecognized_empty_and_truncated_headers_restore_the_original_offset() {
    let prefix = b"outside the stream";
    for signature in [
        b"".as_slice(),
        b"Og",
        b"ID3 ",
        b"RIFF",
        b"fLaC",
        b"OggS",
        b"\x1a\x45\xdf\xa3",
    ] {
        let bytes = [prefix.as_slice(), signature].concat();
        let mut source = Cursor::new(&bytes);
        source.set_position(prefix.len() as u64);
        let Opened::Other(returned) = Opened::open(source, Access::Complete).expect("probe") else {
            panic!("claimed truncated header {signature:?}");
        };
        assert_eq!(returned.position(), prefix.len() as u64);
        assert_eq!(returned.into_inner(), &bytes);
    }
}

#[test]
fn original_rate_layout_video_and_first_chunk_survive_the_shared_route() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../music-player/desktop-app/fixture");
    for name in [
        "tone.wav",
        "tone.flac",
        "tone.opus",
        "tone.mka",
        "stretch.webm",
    ] {
        let bytes = std::fs::read(base.join(name)).expect("fixture");
        for access in [Access::Held, Access::Complete] {
            let Opened::Ready(mut track) =
                Opened::open(Cursor::new(&bytes), access).expect("probe")
            else {
                panic!("unexpected fallback for {name}");
            };
            let claimed = match track.as_ref() {
                Track::Wave(_) => name.ends_with(".wav"),
                Track::Flac(_) => name.ends_with(".flac"),
                Track::Opus(_) => {
                    name.ends_with(".opus") || name.ends_with(".mka") || name.ends_with(".webm")
                }
            };
            assert!(claimed, "{name}");
            let video = name == "stretch.webm";
            assert_eq!(track.has_video(), video, "{name}");
            assert_eq!(track.channels(), if video { 1 } else { 2 }, "{name}");
            assert_eq!(track.rate(), crate::opus::RATE, "{name}");
            assert!(track.largest_packet_bytes() > 0, "{name}");
            if access == Access::Complete {
                assert!(track.duration_secs() > 0.0, "{name}");
            }
            let first = track.next_chunk().expect("first");
            assert!(!first.is_empty());
            track.seek_seconds(0.0).expect("rewind");
            assert_eq!(track.next_chunk().expect("first again"), first, "{name}");
        }
    }
}
