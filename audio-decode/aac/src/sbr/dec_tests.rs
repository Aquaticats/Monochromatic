//! What:
//!     Tests for the SBR decoder modules in `dec/`:
//!     `hf_sums_avx_matches_scalar` checks that the x86-64 AVX window-sum kernel yields the same
//!     bits as the scalar oracle on rows that mix magnitudes across a wide exponent range,
//!     and `sbr_books_are_prefix_complete` checks that each of the ten Huffman books satisfies
//!     the Kraft equality with total weight 1,
//!     which proves no bit pattern of a codeword is also the start of another and the code tree is full.
//!     A worked example of the Kraft check:
//!     a one-bit code contributes 0.5 and two two-bit codes contribute 0.25 each,
//!     giving 1.0;
//!     a one-bit code plus one two-bit code gives 0.75,
//!     so the table would be reported incomplete.
//! Why:
//!     The AVX kernel is the one unsafe SIMD path in the SBR decoder,
//!     so a bit-exact oracle test is what makes its unchecked loads and lane arithmetic safe to use;
//!     the Kraft check catches a corrupted or mistyped Huffman table at test time rather than as an audio glitch.
//!     The file is a sidecar (`#[path = "dec_tests.rs"]`) so production code stays free of test helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test('hfSumsAvxMatchesScalar', ...) and test('sbrBooksArePrefixComplete', ...)
//! ```

/// What:
///     `Cpx` is the parent module's complex-number type `[f32; 2]`,
///     the element type of the random rows the AVX test builds.
/// Why:
///     The kernel's input is `&[[Cpx; 40]]`,
///     the same rows the decoder uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Cpx } from './dec.ts';
/// ```
#[cfg(target_arch = "x86_64")]
use super::Cpx;

/// What:
///     `books` returns the ten process-wide Huffman books from `dec/huffman.rs`.
/// Why:
///     The Kraft test reads every book's `entries` code lengths to sum their weights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { books } from './dec/huffman.ts';
/// ```
use super::huffman::books;

/// What:
///     `hf_sums_scalar` is the scalar window-sum oracle from `dec/inverse_filter.rs`.
/// Why:
///     The AVX test compares every band's AVX sums against this scalar implementation bit for bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hfSumsScalar } from './dec/inverse_filter.ts';
/// ```
#[cfg(target_arch = "x86_64")]
use super::inverse_filter::hf_sums_scalar;

/// What:
///     `hf_sums_avx` is the AVX kernel from `dec/inverse_filter_avx.rs`,
///     imported only on x86-64 builds with the `simd` feature.
///     `#[cfg(all(feature = "simd", target_arch = "x86_64"))]` keeps the import (and the test below)
///     out of other builds,
///     where the module does not exist.
/// Why:
///     This test is the oracle check that lets the unsafe kernel ship on x86-64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Only on x86-64 with SIMD: import { hfSumsAvx } from './dec/inverse_filter_avx.ts';
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
use super::inverse_filter_avx::hf_sums_avx;

/// What:
///     `hf_sums_avx_matches_scalar` builds 200 random eight-band blocks whose magnitudes span a wide exponent range,
///     runs the AVX kernel and the scalar oracle on each,
///     and compares the five sums per band as raw `f32` bits (`f32::to_bits`),
///     so even a one-bit rounding difference fails.
///     It returns early when the CPU has no AVX,
///     so the test passes on x86-64 machines without it.
///     The `#[cfg(...)]` attribute compiles the test only where the AVX module exists,
///     and `#[test]` registers it with the test runner.
/// Why:
///     The unsafe kernel must be bit-identical to its scalar oracle;
///     this test proves it on inputs
///     that exercise rounding and exponent changes,
///     not just quiet numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cfg(x86-64 && simd) test
/// function hfSumsAvxMatchesScalar(): void
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[test]
fn hf_sums_avx_matches_scalar() {
    // What:     `if !std::is_x86_feature_detected!("avx") { return; }` skips the test body when the
    //           running CPU lacks AVX; the macro checks the CPU flags at run time.
    // Why:      Calling the AVX kernel without the feature would be unsound, and the test is
    //           compiled for every x86-64 CPU, including ones without AVX.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!cpuHasAvx()) return;
    // ```
    if !std::is_x86_feature_detected!("avx") {
        return;
    }
    // What:     `seed` is the 32-bit linear-congruential random generator state, starting at the
    //           constant `0x6a09_e667u32`.
    // Why:      A deterministic seed makes a failing case reproducible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seed = 0x6a09e667;
    // ```
    let mut seed = 0x6a09_e667u32;
    // What:     `rnd` is a closure capturing `seed` mutably; each call multiplies it by
    //           `1_664_525` and adds `1_013_904_223` with wrap-around (`wrapping_mul` and
    //           `wrapping_add`), takes the top byte `(seed >> 24) as i32`, subtracts 128 to make an
    //           exponent code in -128 to 127, and returns the signed 32-bit seed as float times
    //           `2f32.powi(e / 10 - 31)`.
    //           The closure lets one generator supply both real and imaginary values in `from_fn`
    //           below; `|...|` is Rust's closure syntax.
    // Why:      The test wants values spanning many orders of magnitude, because the AVX and scalar
    //           sums could differ only when exponents change within a lane.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rnd = () => {
    //   seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    //   const e = (seed >>> 24) - 128;
    //   return (seed | 0) * Math.pow(2, Math.trunc(e / 10) - 31);
    // };
    // ```
    let mut rnd = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let e = (seed >> 24) as i32 - 128;
        return (seed as i32 as f32) * 2f32.powi(e / 10 - 31);
    };
    // What:     `for _ in 0..200` runs 200 independent random cases; `_` discards the loop index.
    // Why:      Many randomized cases make an accidental bit-level mismatch very likely to surface.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let round = 0; round < 200; round++) {
    // ```
    for _ in 0..200 {
        // What:     `rows` is a `Vec<[Cpx; 40]>` of eight band rows: `(0..8)` makes eight indices,
        //           `.map(|_| std::array::from_fn(|_| return [rnd(), rnd()]))` builds 40 complex pairs
        //           per row using `from_fn` with a closure calling `rnd`, and `.collect()` gathers
        //           the mapped values into the vector.
        //           `std::array::from_fn` creates a fixed `[Cpx; 40]` by calling its function once
        //           per index.
        // Why:      The kernel processes eight bands at once and expects fixed 40-slot rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = Array.from({ length: 8 }, () =>
        //   Array.from({ length: 40 }, () => [rnd(), rnd()]));
        // ```
        let rows: Vec<[Cpx; 40]> = (0..8)
            .map(|_| return std::array::from_fn(|_| return [rnd(), rnd()]))
            .collect();
        // What:     `got` is the output array of eight five-number sum rows, zero-initialized.
        // Why:      The AVX kernel writes its result into this array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const got = Array.from({ length: 8 }, () => [0, 0, 0, 0, 0]);
        // ```
        let mut got = [[0f32; 5]; 8];
        // What:     `unsafe { hf_sums_avx(&rows, &mut got) }` calls the kernel inside an `unsafe`
        //           block; the `// SAFETY:` comment above it states the two checked facts:
        //           AVX was detected just before, and there are exactly eight rows and eight outputs.
        //           `&rows` and `&mut got` borrow the inputs shared and the output exclusively.
        // Why:      The intrinsic kernel requires an `unsafe` block and the feature check makes it
        //           sound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hfSumsAvx(rows, got);
        // ```
        // SAFETY: AVX checked above; eight rows and eight outputs.
        unsafe { hf_sums_avx(&rows, &mut got) };
        // What:     `for (r, g) in rows.iter().zip(&got)` walks each input row with its output row;
        //           `want = hf_sums_scalar(r)` computes the oracle sums;
        //           `assert_eq!(g.map(f32::to_bits), want.map(f32::to_bits))` compares both
        //           five-element arrays after mapping each `f32` to its raw bit pattern.
        // Why:      Comparing bits catches even the last mantissa bit difference, not just an
        //           approximate floating-point match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 8; i++) {
        //   const want = hfSumsScalar(rows[i]);
        //   assert.deepEqual(got[i].map(f32Bits), want.map(f32Bits));
        // }
        // ```
        for (r, g) in rows.iter().zip(&got) {
            let want = hf_sums_scalar(r);
            assert_eq!(g.map(f32::to_bits), want.map(f32::to_bits));
        }
    }
}

/// What:
///     `sbr_books_are_prefix_complete` checks each of the ten Huffman books for the Kraft equality:
///     summing `2^(-length)` over every codeword gives exactly 1 (within `1e-9`).
///     It loops over an array of references to the ten fields of `books()`,
///     computes the sum from each book's `entries` code lengths (`e.1`),
///     and asserts the sum.
///     A complete binary prefix code has total weight 1;
///     less means some bit patterns decode to nothing,
///     more is impossible for a prefix code.
/// Why:
///     The tables come from the standard and a mistyped length would silently make some envelope
///     or noise levels decode to an error or wrong value at play time;
///     this test catches such a table defect before a listener hears it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test
/// function sbrBooksArePrefixComplete(): void
/// ```
#[test]
fn sbr_books_are_prefix_complete() {
    // What:     `b` borrows the process-wide `Books`; `for book in [ &b.env_1_5_t, ... ]` loops over
    //           an inline array of ten shared references to its books.
    // Why:      All ten books must satisfy the same completeness property.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const b = books();
    // for (const book of [b.env15T, ..., b.noiseBalT]) {
    // ```
    let b = books();
    for book in [
        &b.env_1_5_t,
        &b.env_1_5_f,
        &b.bal_1_5_t,
        &b.bal_1_5_f,
        &b.env_3_0_t,
        &b.env_3_0_f,
        &b.bal_3_0_t,
        &b.bal_3_0_f,
        &b.noise_t,
        &b.noise_bal_t,
    ] {
        // What:     `kraft` is the sum over `book.entries` of `0.5f64.powi(i32::from(e.1))`:
        //           `entries` holds `(code, length, value)` triples, `e.1` is the `u8` code length,
        //           `i32::from` widens it, `0.5f64.powi(length)` computes `2^(-length)` in double
        //           precision, and `.sum()` adds the iterator; `f64` is a 64-bit float (siblings
        //           `f32`), used so the tiny weights and tolerance stay accurate.
        // Why:      The Kraft sum is the standard test that a prefix code is complete.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kraft = book.entries
        //   .map(([, len]) => Math.pow(0.5, len))
        //   .reduce((a, b) => a + b, 0);
        // ```
        let kraft: f64 = book
            .entries
            .iter()
            .map(|e| return 0.5f64.powi(i32::from(e.1)))
            .sum();
        // What:     `assert!((kraft - 1.0).abs() < 1e-9, "kraft {kraft}")` asserts the absolute
        //           difference from 1.0 is below `1e-9` (one billionth), and on failure prints the
        //           measured value through the inline format string `"kraft {kraft}"`.
        // Why:      The tolerance absorbs floating-point representation error while still catching
        //           any missing or extra codeword, whose weight would differ by at least `2^-24`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert(Math.abs(kraft - 1.0) < 1e-9, `kraft ${kraft}`);
        // ```
        assert!((kraft - 1.0).abs() < 1e-9, "kraft {kraft}");
    }
}
