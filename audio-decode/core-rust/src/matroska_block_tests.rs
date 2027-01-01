//! Matroska Block and SimpleBlock byte fixtures from the wire layout in RFC 9559 section 10.
//! Deliberately encode flag values independently of the implementation.

use super::{
    parse_block,
    read_vint,
};
use std::hint::black_box;
use std::io::ErrorKind;
use std::ptr;
use std::time::Instant;

/// One-byte track number with the width marker and the low bit set.
const TRACK_ONE: u8 = 0x81;
/// Each two-frame lacing example stores the count minus one.
const TWO_FRAMES: u8 = 1;
/// Flag bits specified for Xiph,
/// fixed-size and EBML lacing,
/// respectively.
const XIPH: u8 = 0x02;
const FIXED: u8 = 0x04;
const EBML: u8 = 0x06;

/// What:
/// Every malformed payload must reach the bad-data branch of the reader.
/// Why:
/// A truncated block payload must not masquerade as an I/O failure or clean EOF.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.throws(() => parseBlock(payload), {kind: "InvalidData"});
/// ```
fn rejects(payload: &[u8]) {
    let error = parse_block(payload).expect_err("invalid block must not yield frames");
    assert_eq!(error.kind(), ErrorKind::InvalidData, "{payload:?}");
}

/// What:
/// `#[test]` registers a check with the Rust test runner.
/// Why:
/// Decoding the marker should strip it without eating the next field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("all integer widths leave the next field alone", () => { /* ... */ });
/// ```
#[test]
fn all_integer_widths_preserve_data_bits_and_leave_the_next_byte() {
    // Widths from one to eight are possible with a marker in the first byte.
    for additional in 0..u8::BITS {
        let width = additional + 1;
        let mut data = vec![u8::MAX; width as usize];
        data[0] >>= additional;
        let next_field = b'!';
        data.push(next_field);
        let mut cursor = data.as_slice();
        let expected = (1u64 << ((u8::BITS - 1) * width)) - 1;
        // All ones has a special meaning only to a caller reading an element size.
        assert_eq!(
            read_vint(&mut cursor).expect("complete integer"),
            (expected, width)
        );
        assert_eq!(cursor, [next_field]);
    }
}

#[test]
fn truncated_or_markerless_integers_leave_input_untouched() {
    // A marker in the last bit of the first byte announces an eight-byte value.
    let longest = [1u8; u8::BITS as usize];
    for prefix in 0..longest.len() {
        let mut cursor = &longest[..prefix];
        let original = cursor;
        let error = read_vint(&mut cursor).expect_err("truncated integer");
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert!(ptr::eq(cursor, original));
    }
    let mut missing_marker: &[u8] = &[0, 0xff];
    assert!(read_vint(&mut missing_marker).is_err());
    assert_eq!(missing_marker, [0, 0xff]);
}

#[test]
fn unlaced_frame_borrows_the_tail_after_a_multibyte_track_and_negative_timestamp() {
    // Two-byte track 0x123. Big-endian i16::MIN. Keyframe, invisible and discardable.
    let flags = 0x89;
    let payload = [0x41, 0x23, 0x80, 0, flags, b'a', b'b'];
    let block = parse_block(&payload).expect("complete SimpleBlock");
    assert_eq!(block.track, 0x123);
    assert_eq!(block.relative_time, i16::MIN);
    assert_eq!(block.flags, flags);
    assert_eq!(block.frames, [b"ab"]);
    // ptr::eq compares the addresses and lengths of both borrowed views.
    assert!(ptr::eq(block.frames[0], &payload[payload.len() - 2..]));
}

#[test]
fn rejects_missing_track_zero_track_and_partial_headers() {
    let header = [TRACK_ONE, 0, 0, 0];
    for end in 0..header.len() {
        rejects(&header[..end]);
    }
    rejects(&[0x80, 0, 0, 0, b'a']);
    rejects(&[0, 0, 0, 0, b'a']);
}

#[test]
fn rejects_missing_lace_counts_or_lacing_a_single_frame() {
    // Lacing requires a count and multiple frames even with no audio data.
    for flags in [XIPH, FIXED, EBML] {
        rejects(&[TRACK_ONE, 0, 0, flags]);
        rejects(&[TRACK_ONE, 0, 0, flags, 0, b'a']);
    }
}

#[test]
fn empty_frame_views_are_valid_in_every_mode() {
    let single = [TRACK_ONE, 0, 0, 0];
    let unlaced = parse_block(&single).expect("empty single frame");
    assert_eq!(unlaced.frames, [b""]);
    let fixed = [TRACK_ONE, 0, 0, FIXED, TWO_FRAMES];
    let xiph = [TRACK_ONE, 0, 0, XIPH, TWO_FRAMES, 0];
    let ebml = [TRACK_ONE, 0, 0, EBML, TWO_FRAMES, 0x80];
    for data in [fixed.as_slice(), &xiph, &ebml] {
        let laced = parse_block(data).expect("two empty frames");
        assert_eq!(laced.frames, [b"", b""]);
    }
}

#[test]
fn fixed_lace_returns_equal_views_and_allows_the_largest_count() {
    // Positive tick offset i16::MAX with two equal frames.
    let pair = [TRACK_ONE, 0x7f, 0xff, FIXED, TWO_FRAMES, 1, 2, 3, 4];
    let block = parse_block(&pair).expect("equal lengths");
    assert_eq!(block.relative_time, i16::MAX);
    assert_eq!(block.frames, [&[1, 2], &[3, 4]]);
    // Count byte 255 represents 256 frames. The addition must happen after widening.
    let mut maximal = vec![TRACK_ONE, 0, 0, FIXED, u8::MAX];
    maximal.extend(0..=u8::MAX);
    let full = parse_block(&maximal).expect("maximum count");
    assert_eq!(full.frames.len(), usize::from(u8::MAX) + 1);
    for (frame, byte) in full.frames.iter().zip(0..=u8::MAX) {
        assert_eq!(*frame, &[byte]);
    }
}

#[test]
fn fixed_lace_rejects_a_partial_frame() {
    rejects(&[TRACK_ONE, 0, 0, FIXED, TWO_FRAMES, b'a', b'b', b'c']);
}

#[test]
fn xiph_consumes_the_zero_terminator_and_borrows_the_implicit_last_frame() {
    // The first size is exactly 255, the second is one, the third is implicit.
    let mut packet = vec![TRACK_ONE, 0, 0, XIPH, 2, u8::MAX, 0, 1];
    let start = packet.len();
    packet.extend(0..u8::MAX);
    let end = packet.len();
    packet.extend(b"xyz");
    let block = parse_block(&packet).expect("complete Xiph lace");
    assert_eq!(block.frames.len(), 3);
    assert!(ptr::eq(block.frames[0], &packet[start..end]));
    assert_eq!(block.frames[1], b"x");
    assert!(ptr::eq(block.frames[2], &packet[end + 1..]));
}

#[test]
fn xiph_rejects_truncation_and_aggregate_lengths_exceeding_the_body() {
    rejects(&[TRACK_ONE, 0, 0, XIPH, TWO_FRAMES]);
    rejects(&[TRACK_ONE, 0, 0, XIPH, TWO_FRAMES, u8::MAX]);
    // Either requested length fits separately, but both cannot fit together.
    rejects(&[TRACK_ONE, 0, 0, XIPH, 2, 2, 2, b'a', b'b', b'c']);
}

#[test]
fn ebml_adds_signed_differences_before_assigning_the_remainder() {
    // First length 3, then -1 and +2 with a one-byte bias of 63.
    let mut data = vec![TRACK_ONE, 0, 0, EBML, 3, 0x83, 0xbe, 0xc1];
    data.extend(b"aaabbccccd");
    let block = parse_block(&data).expect("signed EBML sizes");
    let expected: [&[u8]; 4] = [b"aaa", b"bb", b"cccc", b"d"];
    assert_eq!(block.frames, expected);
}

#[test]
fn ebml_uses_the_encoded_width_to_compute_the_signed_bias() {
    // First length 130, then -64 (8191 minus 64, with the two-byte marker).
    let mut data = vec![TRACK_ONE, 0, 0, EBML, 2, 0x40, 0x82, 0x5f, 0xbf];
    let first = [b'a'; 130];
    let second = [b'b'; 130 - 64];
    data.extend(first);
    data.extend(second);
    data.extend(b"end");
    let block = parse_block(&data).expect("two-byte EBML sizes");
    let expected: [&[u8]; 3] = [&first, &second, b"end"];
    assert_eq!(block.frames, expected);
}

#[test]
fn ebml_rejects_truncation_negative_lengths_oversized_lengths_and_short_bodies() {
    rejects(&[TRACK_ONE, 0, 0, EBML, TWO_FRAMES]);
    rejects(&[TRACK_ONE, 0, 0, EBML, TWO_FRAMES, 0x40]);
    rejects(&[TRACK_ONE, 0, 0, EBML, 2, 0x81, 0]);
    // An initial size of one plus a delta of minus two is negative.
    rejects(&[TRACK_ONE, 0, 0, EBML, 2, 0x81, 0xbd, b'a']);
    // The largest possible VINT is wider than FFmpeg's signed packet size.
    let mut huge = vec![TRACK_ONE, 0, 0, EBML, TWO_FRAMES, 1];
    huge.extend([u8::MAX; u8::BITS as usize - 1]);
    rejects(&huge);
    // The explicit frame needs two bytes, only one is available.
    rejects(&[TRACK_ONE, 0, 0, EBML, TWO_FRAMES, 0x82, b'a']);
}

/// What:
/// Exercise the two variable-length examples in RFC 9559 tables 36 and 38.
/// Why:
/// Both must yield the very same frame bytes.
/// Measure the cost of reading
/// many such blocks without counting fixture generation or imposing a machine-specific limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = performance.now();
/// for (const block of blocks) parseBlock(block);
/// console.log(performance.now() - start);
/// ```
#[test]
fn measure_xiph_and_ebml_splitting_the_same_rfc_frames() {
    // Each table gives a count of two plus one implicit frame.
    let mut xiph = vec![TRACK_ONE, 0, 0, XIPH, 2, 0xff, 0xff, 0xff, 0x23, 0xff, 0xf5];
    let mut ebml = vec![TRACK_ONE, 0, 0, EBML, 2, 0x43, 0x20, 0x5e, 0xd3];
    // The example specifies the lengths. Distinct byte values expose an off-by-one split.
    let expected: [&[u8]; 3] = [&[b'a'; 800], &[b'b'; 500], &[b'c'; 1000]];
    for frame in expected {
        xiph.extend_from_slice(frame);
        ebml.extend_from_slice(frame);
    }
    for packet in [&xiph, &ebml] {
        let parsed = parse_block(packet).expect("complete RFC example");
        assert_eq!(parsed.frames, expected);
    }
    // A block per comparison pair makes both header encodings contribute equally.
    const PAIRS: usize = 10_000;
    let mut frames = 0;
    let start = Instant::now();
    for _ in 0..PAIRS {
        for packet in [&xiph, &ebml] {
            // black_box keeps the optimizer from precomputing the answer.
            let parsed = parse_block(black_box(packet)).expect("complete RFC example");
            frames += black_box(parsed.frames).len();
        }
    }
    let elapsed = start.elapsed();
    let blocks = PAIRS * 2;
    assert_eq!(frames, blocks * expected.len());
    eprintln!("Matroska Xiph/EBML: {blocks} blocks ({frames} frames) in {elapsed:?}");
}
