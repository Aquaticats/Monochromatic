// SPDX-License-Identifier: LGPL-3.0-or-later
//! Test the boundary between the WAVE decoder and the player that owns the file.

/// Exercise the same playback probe the apps call.
use super::super::WaveProbe;
/// Use the player's existing tracks and miniature WAVE header builder.
use super::{
    Cursor,
    ErrorKind,
    PCM,
    TONE,
    WaveReader,
    prefix,
    unsupported_wave,
    wave,
};

/// What:
///     The test source implements the standard read and seek traits.
/// Why:
///     A timed-out read or a failed rewind must survive decoder selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Read, Seek } from "io";
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// A source returning one byte at a time,
/// optionally failing during a read or a seek.
struct Fragments {
    /// Remaining bytes and current byte position.
    input: Cursor<Vec<u8>>,
    /// Fail at this byte to model cancellation while reading a header.
    stop: Option<u64>,
    /// Refuse a particular seek to ensure failed restoration cannot hand off a partial stream.
    denied: Option<SeekFrom>,
}

/// Split even sample and chunk fields across separate reads.
impl Read for Fragments {
    /// A held read interrupted by the player returns WouldBlock.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        if self.stop == Some(self.input.position()) {
            return Err(ErrorKind::WouldBlock.into());
        }
        let count = buffer.len().min(1);
        return self.input.read(&mut buffer[..count]);
    }
}

/// Make each attempted seek independently observable.
impl Seek for Fragments {
    /// A broken source must be returned as an error instead of a successful fallback.
    fn seek(
        &mut self,
        target: SeekFrom,
    ) -> io::Result<u64> {
        if self.denied == Some(target) {
            return Err(ErrorKind::PermissionDenied.into());
        }
        return self.input.seek(target);
    }
}

#[test]
fn partial_reads_keep_first_block_once_and_seek_to_nearest_frame() {
    let file = wave(&[(b"fmt ", &prefix(PCM, 8, 1)), (b"data", &[128, 192, 64])]);
    let source = Fragments {
        input: Cursor::new(file),
        stop: None,
        denied: None,
    };
    let WaveProbe::Ready(mut audio) = WaveProbe::open(source, true).expect("probe") else {
        panic!("PCM requires no fallback");
    };
    let rate = f64::from(audio.reader().rate());
    assert_eq!(audio.duration_secs(), 3.0 / rate);
    assert_eq!(audio.next_chunk().expect("first block"), [0.0, 0.5, -0.5]);
    assert!(audio.next_chunk().expect("end").is_empty());
    audio.seek_seconds(1.75 / rate).expect("nearest frame");
    assert_eq!(audio.next_chunk().expect("last frame"), [-0.5]);
    audio.seek_seconds(-1.0).expect("clamp at start");
    assert_eq!(audio.next_chunk().expect("rewind"), [0.0, 0.5, -0.5]);
}

#[test]
fn seek_before_first_delivery_discards_the_prefetched_block() {
    let WaveProbe::Ready(mut audio) = WaveProbe::open(Cursor::new(TONE), true).expect("probe")
    else {
        panic!("expected the shared WAVE route");
    };
    let mut reference = WaveReader::open(Cursor::new(TONE)).expect("fixture");
    let target = reference.frames() / 2;
    reference.seek_to_frame(target).expect("reference seek");
    audio
        .seek_seconds(audio.duration_secs() / 2.0)
        .expect("player seek");
    let samples = audio.next_chunk().expect("packet");
    assert_eq!(
        audio.largest_packet_bytes(),
        (samples.len() * size_of::<i16>()) as u64
    );
    let frames = samples.len() / usize::from(reference.channels());
    assert_eq!(samples, reference.read_frames(frames).expect("reference"));
}

#[test]
fn unrecognized_incomplete_empty_and_unsupported_inputs_rewind() {
    let empty = wave(&[(b"fmt ", &prefix(PCM, 16, 1)), (b"data", &[])]);
    let unsupported = unsupported_wave();
    for file in [unsupported.as_slice(), b"other format", b"RIF", &empty] {
        let WaveProbe::Other(input) = WaveProbe::open(Cursor::new(file), true).expect("probe")
        else {
            panic!("fixture should go to the fallback");
        };
        assert_eq!(input.position(), 0);
        assert_eq!(input.into_inner(), file);
    }
}

#[test]
fn pipes_are_never_touched_and_real_read_or_seek_errors_propagate() {
    let pipe = Fragments {
        input: Cursor::new(TONE.to_vec()),
        stop: Some(0),
        denied: Some(SeekFrom::Current(0)),
    };
    let WaveProbe::Other(untouched) = WaveProbe::open(pipe, false).expect("unseekable") else {
        panic!("pipe cannot be probed");
    };
    assert_eq!(untouched.input.position(), 0);
    let cancelled = Fragments {
        input: Cursor::new(TONE.to_vec()),
        stop: Some(1),
        denied: None,
    };
    let Err(read) = WaveProbe::open(cancelled, true) else {
        panic!("cancellation disappeared");
    };
    assert_eq!(read.kind(), ErrorKind::WouldBlock);
    let broken = Fragments {
        input: Cursor::new(b"another format".to_vec()),
        stop: None,
        denied: Some(SeekFrom::Start(0)),
    };
    let Err(seek) = WaveProbe::open(broken, true) else {
        panic!("rewind failure disappeared");
    };
    assert_eq!(seek.kind(), ErrorKind::PermissionDenied);
}

/// A held player must not traverse metadata after data to deliver a first sample.
#[test]
fn metadata_after_audio_is_not_a_second_source_of_samples() {
    let footer = wave(&[
        (b"fmt ", &prefix(PCM, 8, 1)),
        (b"data", &[0]),
        (b"LIST", b"INFO"),
    ]);
    let WaveProbe::Ready(mut file) =
        WaveProbe::open(Cursor::new(footer), true).expect("probe with footer")
    else {
        panic!("PCM with tags")
    };
    assert_eq!(file.next_chunk().expect("only sample"), [-1.0]);
    assert!(file.next_chunk().expect("end of data").is_empty());
}

/// Retain complete PCM when the recording stops partway through the final frame.
#[test]
fn a_partial_final_frame_never_crosses_a_channel_boundary() {
    let samples = [0, 0, 0, 64, 0x80];
    let bytes = wave(&[(b"fmt ", &prefix(PCM, 16, 2)), (b"data", &samples)]);
    let WaveProbe::Ready(mut file) =
        WaveProbe::open(Cursor::new(bytes), true).expect("partial footer")
    else {
        panic!("whole preceding stereo frame")
    };
    assert_eq!(file.next_chunk().expect("one frame"), [0.0, 0.5]);
    assert!(file.next_chunk().expect("no split frame").is_empty());
    file.seek_seconds(0.0).expect("rewind");
    assert_eq!(file.next_chunk().expect("one replayed frame"), [0.0, 0.5]);
}
