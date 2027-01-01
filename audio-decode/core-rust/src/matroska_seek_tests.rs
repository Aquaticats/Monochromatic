// SPDX-License-Identifier: LGPL-3.0-or-later
//! Compare random-access packets with the complete sequential Opus timeline.
//! Use real audio and video interleaving,
//! and short controlled EBML documents.

/// Reuse the test-only EBML writer to construct exact byte and timestamp boundaries.
use super::{
    Cursor,
    ErrorKind,
    OpusReader,
    Packet,
    RATE,
    SAMPLES,
    cluster,
    element,
    group,
    packet,
    recording,
};
/// Control how much data is returned by one underlying read and when a seek fails.
use std::cell::Cell;
/// Exercise the same input abstraction as a held file.
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
/// Resolve files installed with the application tests.
use std::path::Path;

/// A whole fixture is loaded only in the test process.
/// The reader sees a seekable cursor.
fn fixture(name: &str) -> Vec<u8> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../music-player/desktop-app/fixture");
    return std::fs::read(base.join(name)).expect("player fixture");
}

/// Fully trimmed packets belong to decoder history even though the audible span is empty.
fn heard(packet: &Packet) -> u64 {
    return u64::from(packet.decoded_frames - packet.trim_start - packet.trim_end);
}

/// What:
///     Compute an independent oracle by decoding block boundaries in order without seeking.
/// Why:
///     A correct seek must reproduce both the compressed bytes and their sample positions,
///     including across a cluster with only video cues.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const all = Array.from(readSequentially(bytes));
/// assert.deepEqual(seek(target).next(), all.find(packet => contains(packet, target)));
/// ```
#[test]
fn cue_and_cluster_seeks_match_the_sequential_timeline_even_after_eof() {
    for name in [
        "tone-short-2.5.mka",
        "tone.mka",
        "seek.webm",
        "test-pattern-with-sound.webm",
    ] {
        let bytes = fixture(name);
        let mut reference = OpusReader::open(Cursor::new(&bytes)).expect("header");
        let mut all = Vec::new();
        while let Some(item) = reference.next_packet().expect("sequential audio") {
            all.push(item);
        }
        let total = all.iter().map(heard).sum::<u64>();
        let mut reader = OpusReader::open(Cursor::new(&bytes)).expect("header");
        assert_eq!(reader.has_video(), name == "test-pattern-with-sound.webm");
        assert!(reader.known_duration_frames().is_some());
        assert_eq!(
            reader.duration_frames().expect("duration"),
            Some(total),
            "{name}"
        );
        assert_eq!(reader.known_duration_frames(), Some(total));
        assert_eq!(
            reader.next_packet().expect("first packet").as_ref(),
            all.first()
        );
        for target in [total - 1, total / 3, total / 2, total / 7, 1, 0] {
            reader.seek_to_frame(target).expect("seek");
            let actual = reader
                .next_packet()
                .expect("read after seek")
                .expect("packet");
            let expected = if target == 0 {
                &all[0]
            } else {
                all.iter()
                    .find(|item| return item.start_frame + heard(item) > target)
                    .expect("target")
            };
            assert_eq!(actual, *expected, "{name} at frame {target}");
            if target == total - 1 {
                assert!(reader.next_packet().expect("clean EOF").is_none());
            }
        }
    }
}

#[test]
fn uncued_offset_laces_keep_pending_packets_across_duration_queries() {
    let mut blocks = cluster(50);
    blocks.extend(group(0));
    blocks.extend(cluster(90));
    blocks.extend(group(0));
    let file = recording(None, &blocks);
    let mut stream = OpusReader::open(Cursor::new(file)).expect("uncued stream");
    assert_eq!(stream.known_duration_frames(), None);
    let first = packet(&mut stream);
    let origin = u64::from(RATE) / 20;
    assert_eq!(first.start_frame, origin);
    assert_eq!(
        stream.duration_frames().expect("measured duration"),
        Some(4 * u64::from(SAMPLES))
    );
    assert_eq!(packet(&mut stream).start_frame, origin + u64::from(SAMPLES));
    stream
        .seek_to_frame(3 * u64::from(SAMPLES))
        .expect("last lace");
    assert_eq!(
        packet(&mut stream).start_frame,
        origin + 3 * u64::from(SAMPLES)
    );
    stream.seek_to_frame(0).expect("rewind");
    assert_eq!(packet(&mut stream), first);
    assert!(!stream.into_inner().into_inner().is_empty());
}

/// A provider reporting partial reads and a single transient seek failure.
struct Source {
    /// File contents with a controllable cursor.
    bytes: Cursor<Vec<u8>>,
    /// The player can interrupt work while waiting for a drive.
    fail: Cell<bool>,
    /// Count actual read calls independently of the parser's byte counter.
    reads: Cell<usize>,
}

impl Read for Source {
    /// Split fields at arbitrary byte boundaries.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        self.reads.set(self.reads.get() + 1);
        let size = buffer.len().min(29);
        return self.bytes.read(&mut buffer[..size]);
    }
}

impl Seek for Source {
    /// A failed seek can move the underlying cursor.
    /// Recovery must reposition it explicitly.
    fn seek(
        &mut self,
        target: SeekFrom,
    ) -> io::Result<u64> {
        if self.fail.replace(false) {
            self.bytes.set_position(0);
            return Err(ErrorKind::WouldBlock.into());
        }
        return self.bytes.seek(target);
    }
}

#[test]
fn partial_reads_and_interrupted_seek_preserve_the_next_packet() {
    let bytes = fixture("test-pattern-with-sound.webm");
    let mut reference = OpusReader::open(Cursor::new(&bytes)).expect("header");
    let mut reader = OpusReader::open(Source {
        bytes: Cursor::new(bytes.clone()),
        fail: Cell::new(false),
        reads: Cell::new(0),
    })
    .expect("fragmented source");
    assert_eq!(
        reader.next_packet().expect("first"),
        reference.next_packet().expect("first")
    );
    assert!(reader.get_ref().reads.get() < reader.bytes_read() as usize);
    reader.get_ref().fail.set(true);
    let error = reader
        .seek_to_frame(u64::from(RATE) * 10)
        .expect_err("interrupted");
    assert_eq!(error.kind(), ErrorKind::WouldBlock);
    assert_eq!(
        reader.next_packet().expect("second"),
        reference.next_packet().expect("second")
    );
}

#[test]
fn unsupported_first_track_returns_the_original_source() {
    // The unfinished Matroska recording has FLAC audio. The general reader owns this case.
    for name in [
        "unfinished-matroska.mka",
        "first-sound.mkv",
        "picture-only.webm",
    ] {
        let bytes = fixture(name);
        let Err((source, error)) = OpusReader::try_open(Cursor::new(&bytes)) else {
            panic!("unexpected Opus input {name}");
        };
        assert_eq!(error.kind(), ErrorKind::Unsupported);
        assert_eq!(source.into_inner(), &bytes);
    }
}

#[test]
fn later_moving_pictures_affect_the_room_but_still_codecs_do_not() {
    for (codec, video) in [
        (b"V_VP9".as_slice(), true),
        (b"V_MJPEG", false),
        (b"V_PNG", false),
        (b"V_GIF", false),
        (b"V_WEBP", false),
    ] {
        let mut encoded = recording(None, &[]);
        let mut description = element(&[0xd7], &[2]);
        description.extend(element(&[0x83], &[1]));
        description.extend(element(&[0x86], codec));
        let entry = element(&[0xae], &description);
        let tracks = encoded
            .windows(4)
            .position(|id| return id == [0x16, 0x54, 0xae, 0x6b])
            .expect("Tracks");
        encoded[tracks + 4] += entry.len() as u8;
        encoded.extend(entry);
        let duration = element(&[0x44, 0x89], &20_000_f64.to_be_bytes());
        encoded.extend(element(&[0x15, 0x49, 0xa9, 0x66], &duration));
        let seconds = crate::matroska::moving_picture_duration(&mut Cursor::new(&encoded))
            .expect("header only");
        assert_eq!(seconds, video.then_some(20.0));
        encoded.extend(cluster(0));
        encoded.extend(group(0));
        let reader = OpusReader::open(Cursor::new(encoded)).expect("tracks");
        assert_eq!(reader.has_video(), video);
    }
}
