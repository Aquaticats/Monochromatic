//! What:
//!     The unit tests for `src/lib.rs`,
//!     in their own sidecar file.
//! Why:
//!     The linter asks tests to live in a sidecar so the source file stays the decoder code alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { describe, expect, it } from 'vitest';
//! describe('lib', () => { /* tests */ });
//! ```
/// What:
///     `use super::*` imports every name of the crate root into the tests.
// Why:      The tests call the public API exactly as a caller would.
// In TS you'd write (pseudocode):
// ```ts
// import * as aac from './lib.ts';
// ```
use super::*;

/// Fuzz finding (2026-10-04):
/// a fill element with `count = 15` and an escape
/// byte of 0 computed `esc as usize - 1` and underflowed — a panic in any
/// build with overflow checks (this test profile has them on).
/// Must decode to an `Ok` or a typed error.
/// What:
///     Checks a fuzz finding:
/// a fill element with count 15 and zero escape bytes must decode to an Ok or typed error without an overflow panic.
/// Why:
///     Underflow in a checked build is a crash in the player,
/// so this fixture pins the fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: call the function and assert the result.
/// ```
#[test]
fn fill_element_zero_escape_does_not_underflow() {
    // ID_FIL (110), count 15 (1111), esc_count 0, then 14 zero fill bytes
    // and ID_END (111); zero-padded to a byte boundary.
    let mut bits = String::from("110111100000000");
    bits.push_str(&"0".repeat(14 * 8));
    bits.push_str("111");
    while bits.len() % 8 != 0 {
        bits.push('0');
    }
    let au: Vec<u8> = bits
        .as_bytes()
        .chunks(8)
        .map(|c| {
            return u8::from_str_radix(std::str::from_utf8(c).expect("fixture bits are ASCII"), 2)
                .expect("fixture bits are binary");
        })
        .collect();
    let mut dec = AacDecoder::with_config_bytes(&[0x12, 0x10]).expect("fixture config parses");
    let _ = dec.decode(&au, None);
}

/// What:
///     Parses the two-byte config 0x12 0x10 and checks AAC-LC at 44100 Hz with two channels.
/// Why:
///     The bytes are the standard stereo 44.1 kHz example and check every field of the simple parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: call the function and assert the result.
/// ```
#[test]
fn asc_stereo_44100_aac_lc() {
    // object_type=2 (00010), sf_index=4 (0100)=44100, channels=2 (0010).
    // 00010 0100 0010 → 0001 0010  0001 0000 = 0x12 0x10 (trailing pad).
    let cfg = parse_audio_specific_config(&[0x12, 0x10]).expect("fixture config parses");
    assert_eq!(cfg.object_type, 2);
    assert_eq!(cfg.sample_rate, 44_100);
    assert_eq!(cfg.channels, 2);
}

/// What:
///     Parses 0x11 0x88 and checks AAC-LC mono at 48000 Hz.
/// Why:
///     It checks a second index and channel count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: call the function and assert the result.
/// ```
#[test]
fn asc_mono_48000() {
    // object_type=2 (00010), sf_index=3 (0011)=48000, channels=1 (0001).
    // 00010 0011 0001 → 0001 0001 1000 1... = 0x11 0x88.
    let cfg = parse_audio_specific_config(&[0x11, 0x88]).expect("fixture config parses");
    assert_eq!(cfg.sample_rate, 48_000);
    assert_eq!(cfg.channels, 1);
}

/// What:
///     Parses a seven-byte ADTS header and checks profile,
///     rate,
///     channels,
///     length and header size.
/// Why:
///     The header fields are packed bit by bit,
///     and this fixture checks each offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: call the function and assert the result.
/// ```
#[test]
fn adts_header_parses() {
    // 7-byte ADTS header (no CRC): sync 0xFFF, MPEG-4, layer 0,
    // protection_absent=1, profile 1 (AAC-LC), sf_index 4 (44100),
    // channel_config 2, frame_length 100. Layout verified bit-by-bit.
    let h = [0xFFu8, 0xF1, 0x50, 0x80, 0x0C, 0x9F, 0xFC];
    let hdr = parse_adts(&h).expect("fixture ADTS header parses");
    assert_eq!(hdr.object_type, 2); // profile 1 + 1
    assert_eq!(hdr.sample_rate, 44_100);
    assert_eq!(hdr.channels, 2);
    assert_eq!(hdr.frame_length, 100);
    assert_eq!(hdr.header_len, 7);
}

/// What:
///     Checks that the sync test accepts two valid sync patterns and rejects two non-sync packets.
/// Why:
///     Bare MP4 access units must not be mistaken for ADTS frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: call the function and assert the result.
/// ```
#[test]
fn is_adts_detects_syncword() {
    assert!(is_adts(&[0xFF, 0xF1, 0x00]));
    assert!(is_adts(&[0xFF, 0xF0, 0x00]));
    assert!(!is_adts(&[0xFF, 0x00]));
    assert!(!is_adts(&[0x00, 0xF1]));
}

/// What:
///     Checks four lookups in the standard sample-rate table,
///     including the escape index returning 0.
/// Why:
///     A wrong table entry would decode at the wrong rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: call the function and assert the result.
/// ```
#[test]
fn sample_rate_table() {
    assert_eq!(sample_rate_for_index(3), 48_000);
    assert_eq!(sample_rate_for_index(4), 44_100);
    assert_eq!(sample_rate_for_index(8), 16_000);
    assert_eq!(sample_rate_for_index(15), 0); // escape value
}

/// The stream-level decoder learns its config from ADTS and decodes to interleaved PCM (encoder round-trip;
/// the full-pipeline gates live in `encode`'s tests).
/// What:
///     Encodes a 440 Hz test tone with the upstream encoder,
/// wraps it in ADTS frames and checks the stream decoder returns samples at the right rate and channel count.
/// Why:
///     This is the full path the player uses for an `.aac` elementary stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: call the function and assert the result.
/// ```
#[test]
#[cfg_attr(miri, ignore = "too slow to interpret: over 2 minutes under Miri")]
fn adts_stream_decodes_via_stream_decoder() {
    let sr = 44100u32;
    let n = 4096usize;
    let pcm: Vec<f32> = (0..n)
        .map(|i| {
            return ((i as f64 * 2.0 * std::f64::consts::PI * 440.0 / f64::from(sr)).sin() * 0.5)
                as f32;
        })
        .collect();
    let mut enc = AacEncoder::new(AacEncoderConfig::default());
    enc.push_pcm(&pcm, 1, sr).expect("fixture tone encodes");
    enc.finish();
    let mut adts = Vec::new();
    while let Ok(p) = enc.next_packet() {
        let hdr = rusty_aac::AdtsHeader {
            object_type: 2,
            sample_rate: sr,
            channels: 1,
            frame_length: 7 + p.data.len(),
            header_len: 7,
        };
        adts.extend_from_slice(&rusty_aac::write_adts_header(&hdr));
        adts.extend_from_slice(&p.data);
    }

    let mut dec = AacDecoder::new();
    let mut decoded = 0usize;
    let mut pos = 0usize;
    while pos + 7 <= adts.len() {
        let hdr = parse_adts(&adts[pos..]).expect("fixture ADTS header parses");
        let out = dec
            .decode(&adts[pos..pos + hdr.frame_length], None)
            .expect("fixture ADTS frame decodes");
        assert_eq!(out.sample_rate, sr);
        assert_eq!(out.channels, 1);
        decoded += out.frames();
        pos += hdr.frame_length;
    }
    assert!(decoded >= n, "decoded fewer samples than encoded");
}
