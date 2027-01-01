// SPDX-License-Identifier: LGPL-3.0-or-later
//! Read the player's fixture files and exercise other wire layouts with small byte arrays.
//! These examples build RIFF headers independently of the production reader.

/// The public interface exercised by both desktop and Android.
use super::WaveReader;
/// Prevent the compiler from replacing a measured read with its precomputed answer.
use std::hint::black_box;
/// What:
///     A cursor adds reading and seeking to an in-memory byte sequence.
/// Why:
///     Test the same path as a file with full control of byte offsets and short reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cursor, ErrorKind } from "io";
/// ```
use std::io::{
    Cursor,
    ErrorKind,
};
/// Measure the decode loop separately from loading or rendering samples.
use std::time::Instant;

/// The player's ordinary stereo PCM file has a LIST chunk between format and audio.
const TONE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.wav");
/// The player's mono seek test uses a different rate and channel count.
const SEEK: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek.wav");
/// A native IMA recording whose width field disagrees with its four-bit block geometry.
const ADPCM: &[u8] =
    include_bytes!("../../../music-player/desktop-app/fixture/invented-ima-adpcm-3bits.wav");

/// Format tags from the WAVE on-disk layout.
const PCM: u16 = 1;
const FLOAT: u16 = 3;
const EXTENSIBLE: u16 = 0xfffe;

/// What:
///     Assemble RIFF chunks with a padding byte outside each odd payload's declared size.
/// Why:
///     The byte after the payload must never turn into a sample or part of the next tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wave(chunks: [string, Uint8Array][]): Uint8Array
/// ```
fn wave(chunks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut body = b"WAVE".to_vec();
    for (id, bytes) in chunks {
        body.extend_from_slice(*id);
        body.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        body.extend_from_slice(bytes);
        if !bytes.len().is_multiple_of(2) {
            body.push(0);
        }
    }
    let mut file = b"RIFF".to_vec();
    file.extend_from_slice(&(body.len() as u32).to_le_bytes());
    file.extend_from_slice(&body);
    return file;
}

/// Construct a format prefix from independent channel,
/// rate and sample-width fields.
fn prefix(
    tag: u16,
    bits: u16,
    channels: u16,
) -> Vec<u8> {
    let rate = 48_000_u32;
    let block = channels * bits / u8::BITS as u16;
    let mut bytes = tag.to_le_bytes().to_vec();
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&(rate * u32::from(block)).to_le_bytes());
    bytes.extend_from_slice(&block.to_le_bytes());
    bytes.extend_from_slice(&bits.to_le_bytes());
    return bytes;
}

/// Build a stereo extensible header using the standard subtype identifier and speaker mask.
fn extensible(
    subtype: u16,
    bits: u16,
    precision: u16,
) -> Vec<u8> {
    let mut bytes = prefix(EXTENSIBLE, bits, 2);
    let mut extra = precision.to_le_bytes().to_vec();
    // Front left and front right.
    extra.extend_from_slice(&0b11_u32.to_le_bytes());
    extra.extend_from_slice(&u32::from(subtype).to_le_bytes());
    // Tail of the Microsoft media subtype GUID.
    extra.extend_from_slice(&[0, 0, 0x10, 0, 0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71]);
    bytes.extend_from_slice(&(extra.len() as u16).to_le_bytes());
    bytes.extend_from_slice(&extra);
    return bytes;
}

/// Decode a complete test block with a caller request larger than any legal RIFF file.
fn decode(
    format: &[u8],
    bytes: &[u8],
) -> Vec<f32> {
    let file = wave(&[(b"fmt ", format), (b"data", bytes)]);
    let mut reader = WaveReader::open(Cursor::new(file)).expect("supported WAVE format");
    let samples = reader.read_frames(usize::MAX).expect("whole block");
    assert!(reader.read_frames(1).expect("clean EOF").is_empty());
    return samples;
}

/// Require an explicit failure,
/// preserving the caller's ability to choose a fallback.
fn rejects(
    file: &[u8],
    expected: ErrorKind,
) {
    let Err(error) = WaveReader::open(Cursor::new(file)) else {
        panic!("unexpectedly opened malformed or unsupported WAVE");
    };
    assert_eq!(error.kind(), expected, "{error}");
}

/// What:
///     A test registered with Rust's test harness reads the real desktop fixtures.
/// Why:
///     Compare every sample and verify seeking against the same bytes on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("the player's files decode and seek exactly", () => { /* ... */ });
/// ```
#[test]
fn player_files_match_every_signed_sample_and_seek_by_whole_frame() {
    for (file, rate, channels, frames) in [(TONE, 48_000, 2, 14_400), (SEEK, 22_050, 1, 26_460)] {
        let mut reader = WaveReader::open(Cursor::new(file)).expect("player fixture");
        assert_eq!(
            (reader.rate(), reader.channels(), reader.frames()),
            (rate, channels, frames)
        );
        let width = usize::from(channels);
        let start = file.len() - frames as usize * width * size_of::<i16>();
        assert_eq!(reader.get_ref().position(), start as u64);
        let samples = reader.read_frames(usize::MAX).expect("all fixture frames");
        assert_eq!(samples.len(), frames as usize * width);
        // An exact power-of-two scale makes the original integers recoverable without rounding.
        let (integers, remainder) = file[start..].as_chunks::<{ size_of::<i16>() }>();
        assert!(remainder.is_empty());
        for (sample, &bytes) in samples.iter().zip(integers) {
            let recorded = i16::from_le_bytes(bytes);
            assert_eq!(*sample * -f32::from(i16::MIN), f32::from(recorded));
        }
        let target = frames / 2;
        reader.seek_to_frame(target).expect("rewind partway");
        let at = target as usize * width;
        assert_eq!(
            reader.read_frames(1).expect("single frame"),
            samples[at..at + width]
        );
        reader.seek_to_frame(frames - 1).expect("last frame");
        assert_eq!(
            reader.read_frames(2).expect("last frame only"),
            samples[samples.len() - width..]
        );
        reader.seek_to_frame(u64::MAX).expect("clamp");
        assert!(reader.read_frames(1).expect("end").is_empty());
        assert_eq!(
            reader.read_frames(0).expect_err("zero limit").kind(),
            ErrorKind::InvalidInput
        );
    }
}

#[test]
fn odd_chunks_and_footer_are_never_audio_even_at_a_nonzero_origin() {
    let format = prefix(PCM, 8, 1);
    let file = wave(&[
        (b"JUNK", &[9]),
        (b"fmt ", &format),
        (b"data", &[0, 128, 255]),
        (b"LIST", b"INFO"),
    ]);
    let mut source = Cursor::new([b"x".as_slice(), &file].concat());
    source.set_position(1);
    let mut reader = WaveReader::open(source).expect("embedded WAVE");
    assert_eq!(reader.frames(), 3);
    assert_eq!(
        reader.read_frames(4).expect("u8"),
        [-1.0, 0.0, 127.0 / 128.0]
    );
    assert!(reader.read_frames(1).expect("clean end").is_empty());
    // Legacy WAVEFORMAT omits the last field, and defaults to 8 bits.
    let legacy = &format[..format.len() - size_of::<u16>()];
    assert_eq!(decode(legacy, &[128]), [0.0]);
    assert!(decode(&format, &[]).is_empty());
}

#[test]
fn short_outer_riff_size_requires_all_declared_data_to_exist() {
    // Match the 12-byte discrepancy in the divertimenti case recorded in the compatibility study.
    let samples = [0; 4 * 2 * 3];
    let mut file = wave(&[(b"fmt ", &extensible(PCM, 24, 24)), (b"data", &samples)]);
    let short = (file.len() - b"RIFF".len() - size_of::<u32>() - 12) as u32;
    file[4..8].copy_from_slice(&short.to_le_bytes());
    let mut reader = WaveReader::open(Cursor::new(&file)).expect("complete audio");
    assert_eq!(reader.read_frames(4).expect("all four frames"), [0.0; 8]);
    file.pop();
    rejects(&file, ErrorKind::InvalidData);
}

#[test]
fn unsupported_codec_rewinds_for_another_reader_without_reopening() {
    let prefix_bytes = b"embedded";
    // Layer III in a WAVE container requires a different packet reader.
    let unsupported = unsupported_wave();
    let mut source = Cursor::new([prefix_bytes.as_slice(), unsupported.as_slice()].concat());
    source.set_position(prefix_bytes.len() as u64);
    let Err((recovered, error)) = WaveReader::try_open(source) else {
        panic!("unsupported WAVE codec was claimed");
    };
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(recovered.position(), prefix_bytes.len() as u64);
    assert_eq!(&recovered.get_ref()[prefix_bytes.len()..], unsupported);
}

/// WAVE_FORMAT_MPEGLAYER3 is independent of native MPEG audio with a frame sync prefix.
fn unsupported_wave() -> Vec<u8> {
    const MPEG_LAYER_III: u16 = 0x0055;
    return wave(&[
        (b"fmt ", &prefix(MPEG_LAYER_III, 16, 1)),
        (b"data", &[0; 4]),
    ]);
}

#[test]
fn failed_block_does_not_turn_a_short_read_into_eof_or_shift_the_next_sample() {
    let mut file = wave(&[(b"fmt ", &prefix(PCM, 16, 1)), (b"data", &[0, 0x40, 0, 0])]);
    file.pop();
    let mut reader = WaveReader::open(Cursor::new(file)).expect("complete header");
    assert_eq!(
        reader.read_frames(2).expect_err("short audio").kind(),
        ErrorKind::UnexpectedEof
    );
    assert_eq!(
        reader.read_frames(1).expect("retry from first frame"),
        [0.5]
    );
    assert_eq!(
        reader.read_frames(1).expect_err("partial frame").kind(),
        ErrorKind::UnexpectedEof
    );
}

#[test]
fn oversized_request_reads_only_a_bounded_whole_number_of_frames() {
    let width = 3 * 2;
    let data = vec![0; usize::from(u16::MAX) * width];
    let file = wave(&[(b"fmt ", &prefix(PCM, 24, 2)), (b"data", &data)]);
    let mut reader = WaveReader::open(Cursor::new(file)).expect("long WAV");
    let start = reader.get_ref().position();
    let samples = reader.read_frames(usize::MAX).expect("one bounded block");
    let limit = usize::from(u16::MAX) / width;
    assert_eq!(samples.len(), limit * 2);
    assert_eq!(reader.get_ref().position() - start, (limit * width) as u64);
    assert_eq!(reader.read_frames(1).expect("more remains").len(), 2);
}

#[test]
fn measure_pcm_decode_for_the_player_fixtures() {
    for file in [TONE, SEEK] {
        let mut reader = WaveReader::open(Cursor::new(file)).expect("player fixture");
        let start = Instant::now();
        let samples = black_box(reader.read_frames(usize::MAX).expect("decode fixture"));
        let elapsed = start.elapsed();
        assert_eq!(
            samples.len(),
            reader.frames() as usize * usize::from(reader.channels())
        );
        eprintln!("WAVE decoded {} samples in {elapsed:?}", samples.len());
    }
}

/// Sample formats and incompatible layouts.
#[path = "wave_format_tests.rs"]
mod formats;

/// Player selection,
/// reads,
/// errors and seeking.
#[path = "wave_playback_tests.rs"]
mod playback;

/// Check compressed blocks against the previous player and independent FFmpeg samples.
#[path = "adpcm_tests.rs"]
mod adpcm_tests;
