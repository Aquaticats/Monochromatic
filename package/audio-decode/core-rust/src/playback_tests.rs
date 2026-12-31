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
        "tone.mp3",
        "tone.ogg",
        "tone.flac",
        "tone.opus",
        "tone.mka",
        "test-pattern-with-sound.webm",
    ] {
        let bytes = std::fs::read(base.join(name)).expect("fixture");
        for access in [Access::Held, Access::Complete] {
            let Opened::Ready(mut track) =
                Opened::open(Cursor::new(&bytes), access).expect("probe")
            else {
                panic!("unexpected fallback for {name}");
            };
            let claimed = match track.as_ref() {
                Track::OggFlac(_) => name.ends_with(".oga"),
                Track::OggVorbis(_) => name.ends_with(".ogg"),
                Track::Elementary(_) => [".aac", ".mp1", ".mp2"]
                    .iter()
                    .any(|suffix| return name.ends_with(suffix)),
                Track::Mp3(_) => name.ends_with(".mp3"),
                Track::Matroska(_) => matches!(name, "first-sound.mkv" | "seek.mka"),
                Track::Mp4(_) => name.ends_with(".mp4"),
                Track::Caf(_) => name.ends_with(".caf"),
                Track::Aiff(_) => name.ends_with(".aiff"),
                Track::Wave(_) => name.ends_with(".wav"),
                Track::Flac(_) => name.ends_with(".flac"),
                Track::Opus(_) => {
                    name.ends_with(".opus") || name.ends_with(".mka") || name.ends_with(".webm")
                }
            };
            assert!(claimed, "{name}");
            let video = name == "test-pattern-with-sound.webm";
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

/// The native MP4 decoders must be usable without any external codec adapter.
/// Held tracks and complete files must deliver the same sound after a reset.
#[test]
fn mp4_preserves_codec_history_on_held_and_complete_input() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../music-player/desktop-app/fixture");
    for name in [
        "tone-opus.mp4",
        "tone-short-2.5.mp4",
        "tone.aac.m4a",
        "tone.alac.m4a",
        "tone.he-aac.m4a",
        "ticks.he-aac-v2.m4a",
    ] {
        let bytes = std::fs::read(base.join(name)).expect("MP4");
        let Opened::Ready(mut held) =
            Opened::open(Cursor::new(&bytes), Access::Held).expect("held")
        else {
            panic!("held MP4 was not claimed: {name}");
        };
        let Opened::Ready(mut track) =
            Opened::open(Cursor::new(&bytes), Access::Complete).expect("complete")
        else {
            panic!("unclaimed MP4 {name}");
        };
        assert!(matches!(*track, Track::Mp4(_)));
        assert!(track.largest_packet_bytes() > 0);
        assert!(track.duration_secs() > 0.0);
        assert!(!track.has_video());
        assert_eq!(track.channels(), 2);
        let initial = track.next_chunk().expect("first sound");
        assert!(!initial.is_empty());
        assert_eq!(held.next_chunk().expect("held sound"), initial);
        assert_eq!(held.duration_secs(), track.duration_secs());
        held.seek_seconds(0.0).expect("held rewind");
        assert_eq!(held.next_chunk().expect("held replay"), initial);
        assert!(track.seek_seconds(f64::NAN).is_err());
        track
            .seek_seconds(track.duration_secs())
            .expect("seek to end");
        assert!(track.next_chunk().expect("end").is_empty());
        track.seek_seconds(-1.0).expect("rewind");
        assert_eq!(track.next_chunk().expect("again"), initial);
    }
}

/// A valid MP4 with an unknown sample description must be returned intact.
/// Changing the sample entry should not cause the reader to claim it by extension.
#[test]
fn unknown_mp4_codec_preserves_the_input_for_other_readers() {
    let original = include_bytes!("../../../music-player/desktop-app/fixture/tone.alac.m4a");
    let mut bytes = original.to_vec();
    let codec = b"alac";
    let offset = bytes
        .windows(codec.len())
        .position(|part| return part == codec)
        .expect("ALAC sample description");
    bytes[offset..offset + codec.len()].copy_from_slice(b"none");
    let Opened::Other(source) = Opened::open(Cursor::new(&bytes), Access::Complete).expect("probe")
    else {
        panic!("claimed an unknown audio codec");
    };
    assert_eq!(source.position(), 0);
    assert_eq!(source.into_inner(), &bytes);
}

/// A prefix can belong to a different format.
/// A rejected candidate must not
/// consume that prefix or the bytes preceding an embedded stream.
#[test]
fn tagged_and_padded_unknown_files_return_to_the_original_position() {
    let outside = b"outer";
    let tag = b"ID3\x04\x00\x00\x00\x00\x00\x00";
    let data = [outside.as_slice(), tag, &[0; 16], b"other bytes"].concat();
    let mut input = Cursor::new(&data);
    input.set_position(outside.len() as u64);
    let Opened::Other(returned) = Opened::open(input, Access::Complete).expect("read candidate")
    else {
        panic!("unrelated media")
    };
    assert_eq!(returned.position(), outside.len() as u64);
    assert_eq!(*returned.into_inner(), data);
}
