//! What:
//!     Tests that the SIMD overlap window agrees bit for bit with the plain scalar oracle.
//!     The oracle is `fmul_window_reference` in the sibling file;
//!     this module calls it on synthetic
//!     sine and cosine inputs at many lengths and compares every output's bit pattern with `to_bits()`.
//! Why:
//!     The x86-64 and aarch64 SIMD twins are only safe to use in the decoder because they produce exactly
//!     the scalar result,
//!     including the last rounding bit,
//!     on every length the filterbank passes.
//!     A test that compared rounded values could let a one-bit drift through that becomes an audible difference.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('fmul_window matches the scalar reference', () => { ... });
//! ```
#![allow(clippy::cast_possible_truncation, reason = "test data generators")]

/// What:
///     `crate::decode::synth::fmul_window` is the production overlap function under test;
///     `fmul_window_reference` is the cfg(test) scalar oracle in the overlap file.
/// Why:
///     The test calls both on the same inputs and compares their outputs bit for bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fmulWindow } from './synth.ts';
/// import { fmulWindowReference } from './synth_window_overlap.ts';
/// ```
use super::fmul_window;
use super::synth_window_overlap::fmul_window_reference;

/// What:
///     `fmul_window_matches_reference` runs both overlap implementations for each length in a list
///     that includes odd values,
///     powers of two and the real filterbank half lengths 60,
///     64,
///     120,
///     128,
///     240,
///     480 and 512.
///     `src0` and `src1` hold sine and cosine values scaled to roughly ±1000,
///     and `win` holds a rising sine curve of length `2 * len`.
///     The test asserts every `f32` value's bit pattern equals between the two outputs.
/// Why:
///     Lengths under four exercise the scalar tail of the SIMD twins alone,
///     lengths over four exercise the vector loop plus a remainder,
///     and the real filterbank lengths match what every AAC frame actually calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const len of [1, 2, 3, 7, 32, 60, 64, 120, 128, 240, 480, 512]) {
///   const src0 = new Float32Array(len), src1 = new Float32Array(len), win = new Float32Array(2 * len);
///   fmulWindow(got, src0, src1, win, len);
///   fmulWindowReference(want, src0, src1, win, len);
///   assert(got.every((v, i) => Object.is(v, want[i])));
/// }
/// ```
#[test]
fn fmul_window_matches_reference() {
    // What:
    //     `for len in [...]` iterates over the twelve test lengths as an array of `usize` values.
    // Why:
    //     Each length creates its own input arrays and checks both implementations from scratch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const len of lengths) { ... }
    // ```
    for len in [1usize, 2, 3, 7, 32, 60, 64, 120, 128, 240, 480, 512] {
        // What:
        //     `src0: Vec<f32> = (0..len).map(|i| return (i as f32 * 0.7).sin() * 1000.0).collect()`
        //     builds an owned vector of `len` sine values;
        //     `src1` builds cosine values and `win` a rising sine curve of `2 * len` entries.
        //     `i as f32` casts the loop index to a float, `.sin()` calls the sine function,
        //     and `.collect()` gathers the closure's values into the vector.
        // Why:
        //     The values differ in magnitude and phase so the two halves of the overlap see non-symmetric inputs,
        //     which catches a swapped lane or a wrong mirror index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const src0 = Array.from({ length: len }, (_, i) => Math.sin(i * 0.7) * 1000);
        // const src1 = Array.from({ length: len }, (_, i) => Math.cos(i * 1.3) * 900);
        // const win = Array.from({ length: 2 * len }, (_, i) => Math.sin(i * 0.01));
        // ```
        let src0: Vec<f32> = (0..len)
            .map(|i| return (i as f32 * 0.7).sin() * 1000.0)
            .collect();
        let src1: Vec<f32> = (0..len)
            .map(|i| return (i as f32 * 1.3).cos() * 900.0)
            .collect();
        let win: Vec<f32> = (0..2 * len)
            .map(|i| return (i as f32 * 0.01).sin())
            .collect();
        // What:
        //     `let (mut got, mut want) = (vec![0f32; 2 * len], vec![0f32; 2 * len])`
        //     creates two zero-filled output buffers of the full window length,
        //     one for the production function and one for the oracle.
        // Why:
        //     Both functions write the full `2 * len` samples, so comparing them over the same shape is direct.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const got = new Float32Array(2 * len), want = new Float32Array(2 * len);
        // ```
        let (mut got, mut want) = (vec![0f32; 2 * len], vec![0f32; 2 * len]);
        // What:
        //     `fmul_window(&mut got, &src0, &src1, &win, len)` runs the production overlap;
        //     `fmul_window_reference(&mut want, ...)` runs the oracle on the same inputs.
        // Why:
        //     Calling them in the same test case with separate output buffers lets the following assertion
        //     find which sample diverged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fmulWindow(got, src0, src1, win, len);
        // fmulWindowReference(want, src0, src1, win, len);
        // ```
        fmul_window(&mut got, &src0, &src1, &win, len);
        fmul_window_reference(&mut want, &src0, &src1, &win, len);
        // What:
        //     `got.iter().zip(&want).all(...)` checks that every pair of `f32` values has equal `to_bits()`,
        //     and `assert!(..., "len={len}")` fails with the length when one differs.
        //     `a.to_bits()` reinterprets an `f32` as its raw 32-bit pattern, which also catches -0.0 against 0.0.
        // Why:
        //     Bit equality is the promise the SIMD twins make; comparing with `==` would miss signed zero differences.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sameBits = (a, b) => new Uint32Array(new Float32Array([a]).buffer)[0] === new Uint32Array(new Float32Array([b]).buffer)[0];
        // assert(got.every((v, i) => sameBits(v, want[i])), `len=${len}`);
        // ```
        assert!(
            got.iter()
                .zip(&want)
                .all(|(a, b)| return a.to_bits() == b.to_bits()),
            "len={len}"
        );
    }
}
