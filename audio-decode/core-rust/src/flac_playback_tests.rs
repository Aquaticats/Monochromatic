//! Native FLAC playback over the player's recordings,
//! including short reads,
//! seek and corruption.

/// What:
/// probe a source exactly as the player does and retain its concrete playback type.
/// Why:
/// verify when a FLAC reader claims the source and when it returns it unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FlacProbe, type FlacPlayback } from "./flac";
/// ```
use super::{
    FlacPlayback,
    FlacProbe,
};
/// What:
/// in-memory I/O lets tests constrain each underlying read and seek.
/// Why:
/// a source that always returns full buffers misses storage boundaries and cancellation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// The cover image exercises a metadata type not needed for audio playback.
const COVER: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone-cover.flac");
/// The audio in this file is identical to COVER.
const TONE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
/// First audio offset and first packet size measured by FFprobe on the tone.
const FIRST: usize = 8288;
/// Two initial frames have the same byte length.
const LENGTH: usize = 1282;

/// Keep each test's source type,
/// including the partial-read wrapper.
fn open<R: Read + Seek>(input: R) -> FlacPlayback<R> {
    let FlacProbe::Ready(source) = FlacProbe::open(input, true).expect("probe") else {
        panic!("the native reader must claim this fixture");
    };
    return source;
}

/// Decode from the current position to the first empty block.
fn rest<R: Read + Seek>(source: &mut FlacPlayback<R>) -> Vec<f32> {
    let mut samples = Vec::new();
    loop {
        let block = source.next_chunk().expect("read checked FLAC frame");
        if block.is_empty() {
            return samples;
        }
        samples.extend(block);
    }
}

/// Verify whole-stream playback,
/// exact seek samples,
/// a short last block and a fresh start after EOF.
#[test]
fn native_playback_seeks_to_the_same_sample_as_sequential_decoding() {
    // Decoded interleaved sample counts come from the FFmpeg f32le reference.
    let recordings: &[(&[u8], u32, u16, usize)] = &[
        (TONE, 48_000, 2, 28_800),
        (COVER, 48_000, 2, 28_800),
        (
            include_bytes!("../../../music-player/desktop-app/fixture/seek.flac"),
            22_050,
            1,
            26_460,
        ),
        (
            include_bytes!("../../../music-player/desktop-app/fixture/loud-32-bit-mid-side.flac"),
            48_000,
            2,
            24_000,
        ),
        (
            include_bytes!("../../../music-player/desktop-app/fixture/invented-flac-768khz.flac"),
            768_000,
            2,
            76_800,
        ),
    ];
    for &(recording, rate, channels, count) in recordings {
        let mut source = open(Cursor::new(recording));
        assert_eq!((source.rate(), source.channels()), (rate, channels));
        let frames = count / usize::from(channels);
        assert_eq!(source.duration_secs(), frames as f64 / f64::from(rate));
        assert!(source.largest_packet_bytes() > 0);
        let samples = rest(&mut source);
        assert_eq!(samples.len(), count);
        assert!(source.next_chunk().expect("second EOF").is_empty());
        // Non-monotonic seeks exercise both the lower and upper bounds of byte search.
        for target in [frames / 2, 1, frames - 1, frames, frames + 1, 0] {
            source
                .seek_seconds(target as f64 / f64::from(rate))
                .expect("seek");
            let replay = rest(&mut source);
            let offset = target.min(frames) * usize::from(channels);
            assert_eq!(replay.len(), count - offset);
            assert!(replay == samples[offset..], "rate {rate}, sample {target}");
        }
        // A seek immediately after open must replace the primed first packet.
        let mut pending = open(Cursor::new(recording));
        pending
            .seek_seconds(1.0 / f64::from(rate))
            .expect("seek before playback");
        assert!(rest(&mut pending) == samples[usize::from(channels)..]);
    }
}

/// Simulate an interrupted drive and short reads,
/// with file length queries unavailable.
struct Partial<'a> {
    /// Bytes already available to this test reader.
    inner: Cursor<&'a [u8]>,
    /// Maximum number of bytes that one read will return.
    piece: usize,
    /// At this absolute address a held file reports an interrupted read.
    blocked: u64,
}

/// The same read can end at the piece boundary or at the interruption.
impl Read for Partial<'_> {
    /// Propagate a held-reader interruption without turning it into a bad format.
    fn read(
        &mut self,
        out: &mut [u8],
    ) -> io::Result<usize> {
        let available = self.blocked.saturating_sub(self.inner.position());
        if available == 0 {
            return Err(io::Error::from(ErrorKind::WouldBlock));
        }
        let size = out.len().min(self.piece).min(available as usize);
        return self.inner.read(&mut out[..size]);
    }
}

/// Deliberately lack a usable file length,
/// as on a reader exposing one view of the data.
impl Seek for Partial<'_> {
    /// An absolute seek still works for skipping pictures and selecting indexed frames.
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> io::Result<u64> {
        if matches!(position, SeekFrom::End(_)) {
            return Err(io::Error::from(ErrorKind::Unsupported));
        }
        return self.inner.seek(position);
    }
}

/// The first packet may be the only bytes of sound currently available.
#[test]
fn native_probe_primes_one_frame_and_propagates_a_drive_interruption() {
    let held = Partial {
        inner: Cursor::new(TONE),
        piece: 3,
        blocked: (FIRST + LENGTH) as u64,
    };
    let mut source = open(held);
    assert_eq!(source.next_chunk().expect("primed packet").len(), 4608 * 2);
    let error = source.next_chunk().expect_err("read interrupted");
    assert_eq!(error.kind(), ErrorKind::WouldBlock);
    // The same error before playback begins must not trigger a different decoder.
    let blocked = Partial {
        inner: Cursor::new(TONE),
        piece: 1,
        blocked: (FIRST + LENGTH - 1) as u64,
    };
    assert!(
        matches!(FlacProbe::open(blocked, true), Err(open_error) if open_error.kind() == ErrorKind::WouldBlock)
    );
}

/// Probe declines preserve offsets and leave nonseekable input untouched.
#[test]
fn unsupported_metadata_and_damaged_first_frames_rewind_for_fallback() {
    let mut input = Cursor::new(TONE);
    input.set_position(1);
    let FlacProbe::Other(returned) = FlacProbe::open(input, true).expect("other format") else {
        panic!("a partial marker is not a recording");
    };
    assert_eq!(returned.position(), 1);
    let untouched = Partial {
        inner: Cursor::new(TONE),
        piece: 1,
        blocked: 0,
    };
    assert!(matches!(
        FlacProbe::open(untouched, false),
        Ok(FlacProbe::Other(_))
    ));
    for location in [4, 7, FIRST, FIRST + LENGTH - 1] {
        let mut bytes = TONE.to_vec();
        bytes[location] ^= 1;
        let FlacProbe::Other(file) =
            FlacProbe::open(Cursor::new(bytes), true).expect("unrecognized input")
        else {
            panic!("corrupt field {location} accepted");
        };
        assert_eq!(file.position(), 0);
    }
    assert!(matches!(
        FlacProbe::open(Cursor::new(&TONE[..FIRST]), true),
        Ok(FlacProbe::Other(_))
    ));
}

/// A later corrupt block,
/// a truncated footer,
/// and a missing final block are all playback errors.
#[test]
fn a_damaged_recording_never_ends_cleanly_before_its_sample_count() {
    let mut corrupt = TONE.to_vec();
    corrupt[FIRST + LENGTH * 2 - 1] ^= 1;
    for bytes in [
        &corrupt[..],
        &TONE[..FIRST + LENGTH + LENGTH - 1],
        &TONE[..FIRST + LENGTH],
    ] {
        let mut source = open(Cursor::new(bytes));
        assert!(!source.next_chunk().expect("intact first block").is_empty());
        assert!(source.next_chunk().is_err());
    }
}

/// A sparse index is relative to the first audio frame,
/// regardless of the initial file offset.
#[test]
fn sparse_table_placeholder_and_nonzero_origin_preserve_exact_seek_positions() {
    let reference = rest(&mut open(Cursor::new(TONE)));
    // Four bytes of unrelated data precede the FLAC stream.
    let prefix = b"test";
    let mut file = prefix.to_vec();
    file.extend_from_slice(&TONE[..42]);
    // Last metadata block is a seek table with a real entry and a placeholder.
    file.extend([0x83, 0, 0, 36]);
    let block = 4608_u64;
    file.extend(block.to_be_bytes());
    file.extend((LENGTH as u64).to_be_bytes());
    file.extend((block as u16).to_be_bytes());
    file.extend([0xff; 18]);
    file.extend_from_slice(&TONE[FIRST..]);
    let mut inner = Cursor::new(file.as_slice());
    inner.set_position(prefix.len() as u64);
    let mut source = open(Partial {
        inner,
        piece: 2,
        blocked: u64::MAX,
    });
    for sample in [block, block + 1, 0] {
        source
            .seek_seconds(sample as f64 / 48_000.0)
            .expect("indexed seek");
        assert!(rest(&mut source) == reference[sample as usize * 2..]);
    }
}

/// Unknown size and duration use physical boundaries,
/// including a trailing ID3v1 tag.
#[test]
fn uncounted_stream_grows_a_short_window_and_stops_before_the_trailing_tag() {
    let mut data = TONE.to_vec();
    // Clear the maximum frame size and only the low 36 bits of the sample-count word.
    data[15..18].fill(0);
    data[21] &= 0xf0;
    data[22..26].fill(0);
    data.extend_from_slice(b"TAG");
    data.extend([0; 125]);
    let mut source = open(Cursor::new(data));
    assert_eq!(source.duration_secs(), 0.0);
    assert_eq!(source.largest_packet_bytes(), 0);
    assert!(rest(&mut source) == rest(&mut open(Cursor::new(TONE))));
    assert_eq!(
        source.duration_secs(),
        open(Cursor::new(TONE)).duration_secs()
    );
    source.seek_seconds(-1.0).expect("negative seek");
    assert!(!source.next_chunk().expect("replay").is_empty());
}

/// A nonseekable encoder cannot update STREAMINFO.
/// A complete file can
/// recover the missing total without losing the first buffered audio block.
#[test]
fn missing_total_uses_the_short_last_frame_and_preserves_the_primed_cursor() {
    use crate::playback::{
        Access,
        Opened,
    };
    let mut bytes = TONE.to_vec();
    bytes[21] &= 0xf0;
    bytes[22..26].fill(0);
    bytes.extend(b"TAG");
    bytes.extend([0; 125]);
    let mut control = open(Cursor::new(TONE));
    let seconds = control.duration_secs();
    let first = control.next_chunk().expect("reference start");
    for access in [Access::Complete, Access::Held] {
        let Opened::Ready(mut source) = Opened::open(Cursor::new(&bytes), access).expect("probe")
        else {
            panic!("missing total rejected");
        };
        assert_eq!(
            source.duration_secs(),
            if access == Access::Held { 0.0 } else { seconds }
        );
        assert_eq!(source.next_chunk().expect("primed block"), first);
        while !source.next_chunk().expect("play through").is_empty() {}
        assert_eq!(source.duration_secs(), seconds);
        source.seek_seconds(0.0).expect("rewind");
        assert_eq!(source.next_chunk().expect("first again"), first);
    }
    let mut partial = open(Partial {
        inner: Cursor::new(&bytes),
        piece: 3,
        blocked: (FIRST + LENGTH) as u64,
    });
    partial.recover_duration().expect("unsupported end seek");
    assert_eq!(partial.duration_secs(), 0.0);
    assert_eq!(partial.next_chunk().expect("still ready"), first);
}

#[test]
fn a_corrupt_final_frame_cannot_establish_a_duration() {
    let mut bytes = TONE.to_vec();
    bytes[21] &= 0xf0;
    bytes[22..26].fill(0);
    *bytes.last_mut().expect("frame checksum") ^= 1;
    let mut source = open(Cursor::new(bytes));
    source.recover_duration().expect("tail inspected");
    assert_eq!(source.duration_secs(), 0.0);
    while let Ok(samples) = source.next_chunk() {
        assert!(!samples.is_empty(), "damaged frame looked like clean EOF");
    }
}
