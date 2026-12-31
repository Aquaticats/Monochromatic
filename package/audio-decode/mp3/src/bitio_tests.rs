//! What:
//!     The sidecar tests for the bit reader and the test-only bit writer.
//!     They check the writer against a bit-at-a-time oracle,
//!     check the word-loading `peek` against the original bit-at-a-time reference at every bit
//!     offset and width,
//!     and check that an empty buffer reads as zero without panicking.
//! Why:
//!     The reader's fast eight-byte load must produce exactly the bits the simple loop produces,
//!     including zero-fill past the end of the buffer,
//!     because the Huffman and scalefactor stages depend on those positions.
//!     The writer is only a test tool,
//!     so its accumulator form is checked against the same kind of simple loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe("bitio", () => {
//!   test("write matches bit loop");
//!   test("peek matches bitwise reference");
//!   test("peek on empty buffer is zero");
//! });
//! ```

/// What:
///     `use super::*;` imports everything the parent `bitio` module exports into this child
///     test module:
///     `BitReader` and the test-only `BitWriter`.
///     `super` means the parent module,
///     and the glob `*` brings its public names into scope.
/// Why:
///     These tests exercise both types by their public methods and also construct `BitReader`
///     directly to test arbitrary bit positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bitio from './bitio.ts';
/// ```
use super::*;

/// The bit-at-a-time `write`,
/// kept as the oracle for the accumulator version:
/// any sequence of fields of 0 to 32 bits must give the same bytes,
/// the same
/// bit length at every step,
/// and the same final padding.
#[test]
fn write_matches_bit_loop() {
    fn write_bitwise(
        bytes: &mut Vec<u8>,
        cur: &mut u8,
        nbits: &mut u8,
        v: u32,
        n: u32,
    ) {
        for i in (0..n).rev() {
            *cur = (*cur << 1) | ((v >> i) & 1) as u8;
            *nbits += 1;
            if *nbits == 8 {
                bytes.push(*cur);
                *cur = 0;
                *nbits = 0;
            }
        }
    }
    let mut st = 0xDEAD_BEEFu32;
    let mut rng = || {
        st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        return st;
    };
    for _ in 0..200 {
        let mut w = BitWriter::new();
        let (mut bytes, mut cur, mut nbits) = (Vec::new(), 0u8, 0u8);
        for _ in 0..rng() % 300 {
            let n = rng() % 33;
            let v = rng(); // bits above `n` must be ignored
            w.write(v, n);
            write_bitwise(&mut bytes, &mut cur, &mut nbits, v, n);
            assert_eq!(w.bit_len(), bytes.len() * 8 + nbits as usize);
        }
        if nbits > 0 {
            bytes.push(cur << (8 - nbits));
        }
        assert_eq!(w.finish(), bytes);
    }
}

/// The original bit-at-a-time implementation,
/// kept forever as the oracle the
/// word-load `peek` is gated against (codec-optimize:
/// the slow version stays
/// in the tree as the correctness reference).
fn peek_bitwise(
    data: &[u8],
    pos: usize,
    n: u32,
) -> u32 {
    let mut v = 0u32;
    for p in pos..pos + n as usize {
        let byte = data.get(p >> 3).copied().unwrap_or(0);
        let bit = (byte >> (7 - (p & 7))) & 1;
        v = (v << 1) | u32::from(bit);
    }
    return v;
}

/// Every bit offset x every width,
/// including n=0,
/// widths up to 32,
/// and
/// positions that run off the end of the buffer (where both must zero-fill).
#[test]
fn peek_matches_bitwise_reference() {
    let mut s = 0x2545_F491u32;
    let data: Vec<u8> = (0..64)
        .map(|_| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            return (s >> 24) as u8;
        })
        .collect();
    // Walk past the end so the zero-fill tail path is covered too.
    for pos in 0..(data.len() * 8 + 40) {
        for n in 0..=32u32 {
            let r = BitReader {
                data: &data,
                pos,
            };
            assert_eq!(
                r.peek(n),
                peek_bitwise(&data, pos, n),
                "mismatch at pos={pos} n={n}"
            );
        }
    }
}

/// An empty buffer must not panic and must read as all-zero.
#[test]
fn peek_on_empty_buffer_is_zero() {
    let r = BitReader {
        data: &[],
        pos: 0,
    };
    for n in 0..=32u32 {
        assert_eq!(r.peek(n), 0);
    }
}
