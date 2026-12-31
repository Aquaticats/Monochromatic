// SPDX-License-Identifier: LGPL-2.1-or-later
//! What:
//!     Four 32-point type-II cosine transforms in parallel,
//!     one per vector lane.
//!     A type-II cosine transform turns 32 values into 32 sums weighted by cosines:
//!     bin `m` is `sum over k from 0 to 31 of x[k] * cos(m * (2k + 1) * pi / 64)`.
//!     Here the 32 inputs are one pass's 32 band values,
//!     so the 32 bins are the
//!     distinct matrixing sums `G[m]` that the synthesis filter bank expands to 64 history values.
//!     This file holds the transform's five stages (`dct2`,
//!     `dct4`,
//!     `dct8`,
//!     `dct16`,
//!     `dct32`),
//!     its two gather entry points (`four` for the aarch64
//!     batched driver and `layer1` for Layer I) and the transposition into pass-major rows.
//! Why:
//!     Computing the 32 sums directly from the definition costs 32 times 32 = 1,024 multiplications per pass;
//!     this grouped transform costs five stages of 16 multiplications (80 per
//!     pass) and is the fast matrixing on AArch64 and for Layer I.
//!     It is adapted 2026-12-31 for Monochromatic from FFmpeg n9.1 `libavcodec/dct32_template.c`,
//!     copyright (c) 2001,
//!     2002 Fabrice Bellard.
//!     Its multiplication and addition grouping differs from the direct dot
//!     products of `scalar.rs` (`matrixing_fast`),
//!     so it produces the same sums with different rounding:
//!     at most one signed 16-bit sample step of difference,
//!     checked by `dct32_playback_tests.rs` on AArch64 and `dct32_tests.rs` against the double-precision definition.
//!     Each vector lane is a distinct time sample or pass,
//!     so no reduction crosses channels or time.
//!
//! # A worked example in numbers
//!     With 1.0 in band 0 and 0 in the other 31 bands,
//!     bin `m` is `cos(m * pi / 64)`:
//!     bin 0 is 1,
//!     bin 16 is `cos(pi / 4) = 0.7071`,
//!     and bin 31 is `cos(31 * pi / 64) = 0.0491`.
//!     The smallest stage shows the recursion on four inputs `[1, 0, 0, 0]`:
//!     the pair sums `[x0 + x3, x1 + x2] = [1, 0]` go through `dct2` to
//!     `[1, 0.7071]`,
//!     the scaled pair differences `[(x0 - x3) * 0.5412, (x1 - x2) * 1.3066]`
//!     go through `dct2` to `[0.5412, 0.3827]`,
//!     and interleaving even bins with adjacent odd sums gives
//!     `[1, 0.5412 + 0.3827, 0.7071, 0.3827] = [1, 0.9239, 0.7071, 0.3827]`,
//!     which is `cos(m * pi / 8)` for `m` 0 to 3.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function four(time: Float32Array, start: number, output: Float32Array[]): void;
//! export function layer1(time: Float32Array[], output: Float32Array[]): void;
//! ```

/// What:
///     `GRANULE_LINES` (576) and `SUBBAND_LINES` (18) are the compile-time
///     sizes of one Layer III granule and its passes per subband.
///     Their siblings are other integer types (`u32`,
///     `i32`);
///     array lengths need `usize` constants,
///     so these are that type.
/// Why:
///     `four` reads `time[i * 18 + start .. + 4]` and asserts `start <= 14`;
///     the two constants name the dimensions of the decoder's time array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRANULE_LINES, SUBBAND_LINES } from "../../frame.ts";
/// ```
#[cfg(any(test, target_arch = "aarch64"))]
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
};

/// What:
///     `Four` is the crate's trait for a four-lane float vector:
///     `load`,
///     `store`,
///     `all`,
///     `add`,
///     `sub`,
///     `mul`,
///     `max`,
///     `reversed` and `transpose`.
///     Its siblings are the eight-lane `Lanes` trait used by other kernels and a plain `[f32; 4]` array;
///     the cosine transform here runs four lanes at a time,
///     so the four-lane trait gives it one generic implementation for x86-64's SSE,
///     AArch64's NEON
///     and the tests' plain arrays.
/// Why:
///     The stage functions below are written once over `F: Four` and compiled for
///     whichever register type the caller passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The trait's methods are four-lane arithmetic; TypeScript has no such built-in.
/// import type { Four } from "../../lanes.ts";
/// ```
use crate::lanes::Four;

/// What:
///     `dct2` is the base two-point stage of the cosine transform:
///     it returns `[x[0] + x[1], (x[0] - x[1]) * 1/sqrt(2)]`.
/// Why:
///     Two inputs need one sum and one scaled difference;
///     the two-point transform is the recursion's leaves and is called 16 times per 32-point transform,
///     which is the sixteen multiplications of its stage.
///
/// # An example in numbers
///     For `x = [1, 0]` it returns `[1, 0.7071]`:
///     the sum is 1 and the difference times `1/sqrt(2)` is 0.7071.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dct2<F>(x: [F, F]): [F, F] {
///   return [add(x[0], x[1]), mul(sub(x[0], x[1]), all(0.70710678))];
/// }
/// ```
#[inline(always)]
fn dct2<F: Four>(x: [F; 2]) -> [F; 2] {
    // What:
    //     Return the two results: the sum of the pair and the difference scaled by
    //     `FRAC_1_SQRT_2` (about 0.70710678).
    // Why:
    //     These are the even and odd coefficients of a two-point transform;
    //     `F::all` broadcasts the constant to every lane, and `add`/`sub`/`mul`
    //     work on all four lanes at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [add(x[0], x[1]), mul(sub(x[0], x[1]), all(Math.SQRT1_2))];
    // ```
    return [
        x[0].add(x[1]),
        x[0].sub(x[1]).mul(F::all(std::f32::consts::FRAC_1_SQRT_2)),
    ];
}

// Materialize each fixed stage as a function so the compiler fully unrolls
// these bounded arrays, including the transposition into the next stage.
// What:
//     `stage!` writes one fixed-size transform stage as its own function: it folds
//     the inputs into `x[i] + x[N - 1 - i]` for the even half-transform and
//     `(x[i] - x[N - 1 - i]) * SCALE[i]` for the odd half-transform,
//     recursively runs the smaller stage `$next` on both,
//     then interleaves the even outputs with adjacent odd sums.
// Why:
//     Writing each stage as a named function with literal sizes lets the compiler
//     fully unroll every bounded array and the transposition into the next stage;
//     the folding is the reflection identity that turns one N-point transform into
//     two N/2-point transforms, so the recursion costs N/2 multiplications per
//     stage.
//
// In TS you'd write (pseudocode):
// ```ts
// // macro-generated per stage: name, nextStage, N, scale[]
// ```
macro_rules! stage {
    // What:
    //     The pattern binds the generated function name, the next smaller stage,
    //     the literal size and the scale array;
    //     the expansion computes `HALF = N / 2` and the typed `SCALE: [f32; HALF]`.
    // Why:
    //     The macro takes literal sizes so array lengths are compile-time constants
    //     and every stage is identical in shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // A code-generation helper writing one stage function per N.
    // ```
    ($name:ident, $next:ident, $n:literal, $scale:expr) => {
        // What:
        //     The generated `#[inline(always)] fn $name<F: Four>(x: [F; N]) -> [F; N]`
        //     is the whole stage for one vector type.
        // Why:
        //     Inline always keeps the stage inside its caller so the whole transform
        //     unrolls into register arithmetic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // function stage<F>(x: F[]): F[] { ... }
        // ```
        #[inline(always)]
        fn $name<F: Four>(x: [F; $n]) -> [F; $n] {
            // What:
            //     `HALF` is the half length of this stage and `SCALE` its pair
            //     scaling constants `1 / (2 * cos(pi * (2k + 1) / (2N)))`.
            // Why:
            //     The even and odd half-transforms have length `N / 2`;
            //     the scaling constants undo the factor that the difference fold
            //     introduces so the odd bins come out with the right weights.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const HALF = N / 2, SCALE = scale;
            // ```
            const HALF: usize = $n / 2;
            const SCALE: [f32; HALF] = $scale;
            // What:
            //     `even` runs the next smaller stage on the folded pair sums
            //     `x[i] + x[N - 1 - i]` for `i` in 0..HALF.
            // Why:
            //     For a type-II cosine transform, the even bins of the N-point
            //     transform are the HALF-point transform of the reflected input's
            //     sums.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const even = next(x.map((_, i) => add(x[i], x[N - 1 - i])));
            // ```
            // What:
            //     `even_input` and `odd_input` are the two HALF-length arrays the
            //     next stages receive: pair sums for even bins and scaled pair
            //     differences for odd bins.
            // Why:
            //     A const-bound loop fills both without a closure and is unrolled by
            //     the compiler into the same register operations as an array builder;
            //     the initial value copies `x[0]` only to give the array a value
            //     before every slot is assigned.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const evenInput = new Array(HALF), oddInput = new Array(HALF);
            // ```
            let mut even_input = [x[0]; HALF];
            let mut odd_input = [x[0]; HALF];
            // What:
            //     For each `i` in 0..HALF, `even_input[i]` is the folded pair sum
            //     `x[i] + x[N - 1 - i]` and `odd_input[i]` is
            //     `(x[i] - x[N - 1 - i]) * SCALE[i]`.
            // Why:
            //     The reflection fold turns one N-point transform into two
            //     N/2-point transforms; the odd half's differences need the scale
            //     table to undo the fold's factor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < HALF; i++) {
            //   evenInput[i] = add(x[i], x[N - 1 - i]);
            //   oddInput[i] = mul(sub(x[i], x[N - 1 - i]), all(SCALE[i]));
            // }
            // ```
            for i in 0..HALF {
                even_input[i] = x[i].add(x[$n - 1 - i]);
                odd_input[i] = x[i].sub(x[$n - 1 - i]).mul(F::all(SCALE[i]));
            }
            // What:
            //     `even` and `odd` are the next smaller stage run on the two folded
            //     input arrays.
            // Why:
            //     Recursing on HALF-length arrays is what reduces the cost of the
            //     transform stage by stage down to `dct2`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const even = next(evenInput), odd = next(oddInput);
            // ```
            let even = $next(even_input);
            let odd = $next(odd_input);
            // What:
            //     `result` is the N-output array; its chunks of two hold bin `2i`
            //     from `even[i]` and bin `2i + 1` from `odd[i] + odd[i + 1]`
            //     (or just `odd[i]` for the last chunk, where `odd[i + 1]` does not
            //     exist).
            // Why:
            //     This interleaves the half-length transforms into the N-point
            //     cosine transform: the even bins come straight from `even`, and
            //     each odd bin is the sum of two neighbouring odd half-transform
            //     outputs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const result: F[] = new Array(N);
            // for (let i = 0; i < HALF; i++) {
            //   result[2 * i] = even[i];
            //   result[2 * i + 1] = i + 1 === HALF ? odd[i] : add(odd[i], odd[i + 1]);
            // }
            // ```
            let mut result = [even[0]; $n];
            for (i, slot) in result.chunks_mut(2).enumerate() {
                // What:
                //     `slot[0]` receives `even[i]` (an even bin).
                // Why:
                //     Even bins do not mix with their neighbours.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // slot[0] = even[i];
                // ```
                slot[0] = even[i];
                // What:
                //     `slot[1]` receives `odd[i]` when this is the last chunk, and
                //     `odd[i] + odd[i + 1]` otherwise.
                // Why:
                //     Each odd bin of the N-point transform is the sum of two
                //     adjacent odd half-transform outputs; the last one has no
                //     neighbour to add.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // slot[1] = i + 1 === HALF ? odd[i] : add(odd[i], odd[i + 1]);
                // ```
                slot[1] = if i + 1 == HALF {
                    odd[i]
                } else {
                    odd[i].add(odd[i + 1])
                };
            }
            // What:
            //     Return the completed N-point stage result.
            // Why:
            //     The caller (another stage or the top-level transform) consumes it
            //     as the next transform's input.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return result;
            // ```
            return result;
        }
    };
}

// 1/(2*cos(pi*(2*k+1)/(2*N))) rounded once to binary32, for k in 0..N/2.
// What:
//     These four `stage!` calls define `dct4` (N = 4),
//     `dct8` (N = 8),
//     `dct16` (N = 16) and `dct32` (N = 32),
//     each with its scale table of `1 / (2 cos(pi (2k + 1) / (2N)))` rounded to
//     `f32`.
// Why:
//     The tables are the fixed constants the recursion needs at each size;
//     the 32-point transform is the one the synthesis filter bank calls `dct32`.
//
// In TS you'd write (pseudocode):
// ```ts
// // Four stage definitions with their scale arrays.
// ```
stage!(dct4, dct2, 4, [0.5411961, 1.306563]);
stage!(
    dct8,
    dct4,
    8,
    [0.5097956, 0.6013449, 0.8999762, 2.562_915_6]
);
stage!(
    dct16,
    dct8,
    16,
    [
        0.5024193,
        0.5224986,
        0.566_944_06,
        0.6468218,
        0.7881546,
        1.0606777,
        1.7224471,
        5.1011486
    ]
);
stage!(
    dct32,
    dct16,
    32,
    [
        0.500603, 0.50547096, 0.5154473, 0.5310426, 0.5531039, 0.582935, 0.6225041, 0.6748083,
        0.7445363, 0.8393496, 0.9725682, 1.1694399, 1.4841646, 2.057781, 3.4076084, 10.190008
    ]
);

/// What:
///     `four` runs the 32-point cosine transform for four consecutive passes
///     `start..start + 4` of one channel and writes four pass rows of 32 bins to `output`.
///     `time` is subband-major (18 passes per band),
///     so each band's four consecutive passes are one contiguous four-lane load;
///     the target supplies the four-lane register type `F` (NEON on AArch64,
///     plain arrays in tests).
/// Why:
///     The AArch64 batched driver in `batched_passes.rs` calls this for each group of four passes:
///     it lets one cosine row serve four passes while every bin still adds its terms in the definition's order;
///     the transform's grouping matches the double-precision definition within one
///     signed 16-bit sample step (pinned by `dct32_tests.rs`).
///
/// # Safety
///     The caller supplies a four-lane type whose `load` accepts a four-float
///     slice; `start <= SUBBAND_LINES - 4` is asserted inside so every time read
///     stays inside the 576-sample granule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function four<F>(time: Float32Array, start: number, output: Float32Array[]): void {
///   const input = Array.from({ length: 32 }, (_, i) => load4(time, i * 18 + start));
///   transformedRows(input, output);
/// }
/// ```
#[inline]
#[cfg(any(test, target_arch = "aarch64"))]
pub(super) fn four<F: Four>(
    time: &[f32; GRANULE_LINES],
    start: usize,
    output: &mut [[f32; 32]; 4],
) {
    // What:
    //     `assert!(start <= SUBBAND_LINES - 4)` checks the four-pass group starts
    //     inside the 18 passes.
    // Why:
    //     The last band read is at `31 * 18 + start + 4`; only `start <= 14` keeps
    //     it at or below 576, so the assertion panics early and proves the bounds
    //     to the optimizer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(start <= 14)) throw new Error("pass group out of range");
    // ```
    assert!(start <= SUBBAND_LINES - 4);
    // What:
    //     `input` is the 32 four-lane vectors for the 32 bands at passes
    //     `start..start + 4`: band `i` loads `time[i * 18 + start .. + 4]`.
    // Why:
    //     This gathers the four consecutive passes of each band into one vector,
    //     which is the transform's input across bands;
    //     `first_chunk` turns the 4-float slice into a fixed-length reference with
    //     an `expect` naming the assert's guarantee.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = Array.from({ length: 32 }, (_, i) => load4(time, i * 18 + start));
    // ```
    // What:
    //     `input` is first filled with band 0's four-lane load, then the loop
    //     below fills bands 1 to 31.
    // Why:
    //     The array needs an initial value before its slots are assigned;
    //     band 0 is the value the skipped index 0 would have loaded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = new Array(32).fill(load4(time, start));
    // ```
    let mut input = [F::load(
        time[start..]
            .first_chunk()
            .expect("four time samples per band"),
    ); 32];
    // What:
    //     For each band `i` from 1 to 31, assign `input[i]` the four passes
    //     `time[i * 18 + start .. + 4]`.
    // Why:
    //     This is the gather of the four consecutive passes of every band;
    //     `enumerate().skip(1)` keeps band 0 from being loaded twice and lets the
    //     fixed 32-slot array be overwritten in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 1; i < 32; i++) {
    //   const offset = i * 18 + start;
    //   input[i] = load4(time, offset);
    // }
    // ```
    for (i, slot) in input.iter_mut().enumerate().skip(1) {
        let offset = i * SUBBAND_LINES + start;
        *slot = F::load(
            time[offset..]
                .first_chunk()
                .expect("four time samples per band"),
        );
    }
    // What:
    //     Run the transform and transposition, writing four pass rows into
    //     `output`.
    // Why:
    //     The transform produces 32 four-lane bin vectors; `transformed_rows`
    //     transposes each group of four into per-pass rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // transformedRows(input, output);
    // ```
    transformed_rows(input, output);
}

/// What:
///     `layer1` runs the same 32-point cosine transform for Layer I's four time-major blocks:
///     `time[phase][band]` is block `phase`'s value in subband `band`,
///     and each transform vector gathers one subband across the four blocks
///     before transforming and writing four block rows into `output`.
/// Why:
///     Layer I gets four blocks at a time from `layer12.rs`'s `synthesize_blocks`
///     through `layer_one.rs`'s `layer1_blocks`;
///     the values are time-major rather than subband-major,
///     so this entry gathers each subband's four time positions instead of loading four contiguous passes,
///     then runs the identical transform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layer1<F>(time: Float32Array[], output: Float32Array[]): void {
///   const input = Array.from({ length: 32 }, (_, i) => load4([time[0][i], time[1][i], time[2][i], time[3][i]]));
///   transformedRows(input, output);
/// }
/// ```
#[inline]
pub(super) fn layer1<F: Four>(
    time: &[[f32; 32]; 4],
    output: &mut [[f32; 32]; 4],
) {
    // What:
    //     `input[i]` loads the four blocks' values of subband `i` into one
    //     four-lane vector.
    // Why:
    //     Layer I supplies time-major blocks, so this transposes four blocks into
    //     the transform's four lanes;
    //     the rest of the transform is identical to `four`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = Array.from({ length: 32 }, (_, i) => load4([time[0][i], time[1][i], time[2][i], time[3][i]]));
    // ```
    // What:
    //     `input` starts with subband 0's four blocks loaded into one vector, then
    //     the loop below fills subbands 1 to 31 the same way.
    // Why:
    //     The array needs an initial value before its slots are assigned, and
    //     subband 0 is the value the skipped index 0 would have loaded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = new Array(32).fill(load4([time[0][0], time[1][0], time[2][0], time[3][0]]));
    // ```
    let mut input = [F::load(&[time[0][0], time[1][0], time[2][0], time[3][0]]); 32];
    // What:
    //     For each subband `i` from 1 to 31, assign `input[i]` the load of the
    //     four blocks' values `time[0..4][i]`.
    // Why:
    //     The time-major blocks are transposed into the transform's four lanes one
    //     subband at a time, exactly as `four` gathers subband-major passes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 1; i < 32; i++) input[i] = load4([time[0][i], time[1][i], time[2][i], time[3][i]]);
    // ```
    for (i, slot) in input.iter_mut().enumerate().skip(1) {
        *slot = F::load(&[time[0][i], time[1][i], time[2][i], time[3][i]]);
    }
    // What:
    //     Run the transform and transposition into `output`.
    // Why:
    //     Same call as `four`; it turns 32 four-lane bin vectors into four rows of
    //     32 bins, one per Layer I block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // transformedRows(input, output);
    // ```
    transformed_rows(input, output);
}

/// What:
///     `transformed_rows` runs the 32-point transform on `input` (one four-lane
///     vector per band) and transposes each group of four bin vectors so the output is pass-major rows of 32 bins.
/// Why:
///     The transform keeps bins in separate four-lane vectors (one lane per pass);
///     the filter bank's next step (the expansion to 64 history values and the
///     window) wants each pass's 32 bins contiguous.
///     `F::transpose` turns four bin vectors of four passes into four pass vectors of four bins,
///     and the stores write each pass's four bins into its row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function transformedRows<F>(input: F[], output: Float32Array[]): void {
///   const coefficients = dct32(input);
///   for (let group = 0; group < 8; group++) {
///     const rows = transpose4(coefficients.slice(group * 4, group * 4 + 4));
///     for (let pass = 0; pass < 4; pass++) store4(output[pass], group * 4, rows[pass]);
///   }
/// }
/// ```
#[inline]
fn transformed_rows<F: Four>(
    input: [F; 32],
    output: &mut [[f32; 32]; 4],
) {
    // What:
    //     `coefficients` holds the 32 bins of the transform, each a four-lane
    //     vector whose lanes are the four passes.
    // Why:
    //     This is the whole DCT32 computation for the four passes at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const coefficients = dct32(input);
    // ```
    let coefficients = dct32(input);
    // What:
    //     Walk the 32 bin vectors in groups of four `column`s, with `index` 0 to
    //     7 naming the group's position in the output rows.
    // Why:
    //     The transpose works on a 4-by-4 block: four bins by four passes;
    //     eight groups cover all 32 bins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 8; index++) { const column = coefficients.slice(index * 4, index * 4 + 4); ... }
    // ```
    for (index, column) in coefficients.as_chunks::<4>().0.iter().enumerate() {
        // What:
        //     `rows` is the transposed 4-by-4 block: one four-bin vector per pass.
        // Why:
        //     `F::transpose` is the target's four-lane matrix transpose;
        //     its output is four rows addressed by pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = transpose4(column);
        // ```
        let rows = F::transpose(*column);
        // What:
        //     For each pass row `row`, store its four bins into `output[pass]` at
        //     offset `4 * index`.
        // Why:
        //     `target[4 * index..]` with `first_chunk_mut` gives a fixed 4-float
        //     slot with an `expect` naming the eight groups;
        //     `row.store` writes the four lanes there, filling all 32 bins of
        //     every pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let pass = 0;
        // for (let target of output) { store4(target, index * 4, rows[pass++]); }
        // ```
        for (target, row) in output.iter_mut().zip(rows) {
            row.store(
                target[4 * index..]
                    .first_chunk_mut()
                    .expect("eight groups of four"),
            );
        }
    }
}

/// What:
///     `tests` is the sidecar test module `dct32_tests.rs` beside this file.
///     It checks `four` against the double-precision cosine definition on basis and dense inputs.
/// Why:
///     The tests stay out of this module so the transform reads without fixtures,
///     and the repository's sidecar rule requires them in their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./dct32_tests.ts"; // only in the test runner
/// ```
#[cfg(test)]
#[path = "dct32_tests.rs"]
mod tests;

/// What:
///     `playback_tests` is the sidecar test module `dct32_playback_tests.rs` beside this file,
///     compiled only on AArch64 tests.
///     It checks the factored synthesis against the direct matrix for mono and stereo over many granules.
/// Why:
///     The grouped transform is the AArch64 synthesis fast path;
///     its rounding may differ by at most one signed 16-bit sample step from the direct matrix,
///     and that comparison needs the AArch64 machine's own NEON path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./dct32_playback_tests.ts"; // only in the arm64 test runner
/// ```
#[cfg(all(test, target_arch = "aarch64"))]
#[path = "dct32_playback_tests.rs"]
mod playback_tests;
