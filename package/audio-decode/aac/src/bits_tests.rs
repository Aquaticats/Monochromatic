//! What:
//!     The unit tests for `src/bits.rs` in their own sidecar file.
//! Why:
//!     The linter asks tests to live in a sidecar so the reader sees only the bit reader in the source file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { describe, expect, it } from 'vitest';
//! describe('bits', () => { /* tests */ });
//! ```
/// What:
///     `use super::*` imports every public name of `bits.rs`,
/// including `BitReader` and `Result`,
/// into the test module.
/// Why:
///      The tests call the reader exactly as the decoder does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bits from './bits.ts';
/// ```
use super::*;

/// What:
///     Reads 4,
///     4,
///     3,
///     1 and 4 bits from a fixed two-byte fixture and checks each value and that no bits remain.
/// Why:
///     The fixture pins most-significant-first order across byte boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads bits msb first', () => { /* 0xB2 0xC1 */ });
/// ```
#[test]
fn reads_bits_msb_first() {
    // 0b1011_0010, 0b1100_0001
    // What:     `&[0xB2, 0xC1]` borrows the two fixture bytes, and `BitReader::new` starts a cursor at bit 0.
    // Why:      The test needs a readable stream.
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = new BitReader(new Uint8Array([0xB2, 0xC1]));
    // ```
    let mut r = BitReader::new(&[0xB2, 0xC1]);
    assert_eq!(r.read_bits(4).expect("fixture bits are readable"), 0b1011);
    assert_eq!(r.read_bits(4).expect("fixture bits are readable"), 0b0010);
    assert_eq!(r.read_bits(3).expect("fixture bits are readable"), 0b110);
    assert_eq!(r.read_bit().expect("fixture bit is readable"), 0);
    assert_eq!(r.read_bits(4).expect("fixture bits are readable"), 0b0001);
    assert_eq!(r.bits_left(), 0);
}

/// What:
///     Skips four bits,
///     aligns to the next byte and checks the following two nibbles.
/// Why:
///     It checks that `byte_align` moves from bit 4 to bit 8 and no further.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('skip and align', () => { /* 0xFF 0x0F */ });
/// ```
#[test]
fn skip_and_align() {
    let mut r = BitReader::new(&[0xFF, 0x0F]);
    r.skip(4).expect("fixture has four bits");
    r.byte_align(); // jump to bit 8
    assert_eq!(r.read_bits(4).expect("fixture bits are readable"), 0x0);
    assert_eq!(r.read_bits(4).expect("fixture bits are readable"), 0xF);
}

/// What:
///     A randomized loop reads widths from 1 to 32 from two readers over the same bytes,
///     one fast and one bit-at-a-time,
///     and checks they agree
///     until both reach the end.
/// Why:
///     The fast window load and shift must agree with the simple loop on every alignment,
///     including the last bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('fast read matches bit loop', () => { /* seeded random widths */ });
/// ```
#[test]
fn fast_read_matches_bit_loop() {
    // What:     `Vec<u8>` owns the generated 37-byte test input; `.map(...).collect()` builds it from a formula so the bytes are stable and varied.
    // Why:      The test needs enough bytes for several reads and a known pattern.
    // In TS you'd write (pseudocode):
    // ```ts
    // const data = Uint8Array.from({ length: 37 }, (_, i) => (i * 97 ^ 0x5a) & 0xff);
    // ```
    let data: Vec<u8> = (0..37u32)
        .map(|i| return (i.wrapping_mul(97) ^ 0x5A) as u8)
        .collect();
    let mut seed = 12345u32;
    let mut a = BitReader::new(&data);
    let mut b = BitReader::new(&data);
    loop {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = (seed >> 27) + 1; // 1..=32
        let fast = a.read_bits(n);
        let slow = b.read_bits_slow(n);
        match (fast, slow) {
            (Ok(got), Ok(want)) => assert_eq!(got, want, "n={n} pos={}", a.position()),
            (Err(_), Err(_)) => break,
            (fast_result, slow_result) => {
                panic!("disagree at end: {fast_result:?} vs {slow_result:?}")
            }
        }
    }
}

/// What:
///     Reads the only byte and checks that a further read bit is an error.
/// Why:
///     Reading past the end must fail instead of returning a zero bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('errors past end', () => { /* one byte */ });
/// ```
#[test]
fn errors_past_end() {
    let mut r = BitReader::new(&[0x00]);
    assert!(r.read_bits(8).is_ok());
    assert!(r.read_bit().is_err());
}
