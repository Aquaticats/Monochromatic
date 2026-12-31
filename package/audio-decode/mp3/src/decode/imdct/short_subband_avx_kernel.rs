//! What:
//!     One short subband to the end of its transform in AVX registers:
//!     three 12-point inverse MDCTs,
//!     each windowed by the 12-sample short window,
//!     then overlapped at 6-sample spacing and added to the previous granule's tail,
//!     with frequency inversion for odd subbands.
//! Why:
//!     A short block trades frequency precision for time precision around transients.
//!     The scalar path in `granule_transform.rs` runs the same three transforms in a loop;
//!     this AVX kernel computes the six first-half outputs of all three windows in parallel and
//!     mirrors the other six in registers,
//!     which is why it is bit-identical to the scalar arm.
//!
//! What the sound gets:
//!     A short subband's 18 lines are split across three transforms by taking every third line:
//!     window 0 reads lines 0,
//!     3,
//!     6,
//!     9,
//!     12 and 15,
//!     window 1 reads lines 1,
//!     4,
//!     7,
//!     10,
//!     13 and 16,
//!     and window 2 reads lines 2,
//!     5,
//!     8,
//!     11,
//!     14 and 17.
//!     Each transform gives 12 windowed samples,
//!     and the three are placed 6 samples apart;
//!     so the first window's samples 6..11 add to the second window's samples 0..5,
//!     and the second window's samples 6..11 add to the third window's samples 0..5.
//!     With all 18 lines zero the result is all positive zero,
//!     and with a single line `1` in transform 0,
//!     the middle sample `n = 5` is `cos(17 * pi/24) * sin(11 * pi/24)`,
//!     about `-0.6036`,
//!     placed at subband sample 11 before overlap-add.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function shortSubbandAvx(lines: Float32Array, t: Kernels, overlap: Float32Array, out: Float32Array, odd: boolean): void;
//! ```

/// What:
///     `use super::cosine_and_window_tables::Kernels;` imports the table bundle that owns the
///     x86-64 short cosine lanes and window rows.
///     `Kernels` is a struct borrowed by reference here as `t: &Kernels`;
///     its siblings are copying the tables or borrowing only their two arrays,
///     and borrowing the bundle keeps one argument while the fields stay fixed at compile time.
/// Why:
///     The kernel reads `t.cos12_t` for the six frequency lines of all three transforms,
///     and `t.win_short_t` for the two six-lane halves of the short window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Kernels } from './cosine_and_window_tables.ts';
/// ```
use super::cosine_and_window_tables::Kernels;

/// What:
///     `short_subband_avx` computes one short subband's 18 output samples and new overlap from its 18 frequency lines,
///     its previous 18-sample overlap,
///     and whether the subband index is odd.
///     `lines` is a borrowed 18-float slice,
///     `t` the shared tables,
///     `overlap` the previous granule's tail that is read and replaced with the new tail,
///     `out` the caller's 18-sample output array,
///     and `odd` selects frequency inversion for odd subbands.
///     Its sibling is the scalar short branch of `hybrid_impl`.
/// Why:
///     A short block uses three 12-point transforms whose outputs overlap by 6 samples;
///     doing all three in one pass through AVX registers fills the 18 output samples without
///     writing the intermediate 36-sample array to memory.
///     The six sums each transform needs are one register accumulated over the six lines in scalar order;
///     the other six outputs are the same sums mirrored,
///     and the kernel multiplies them by the window rows whose signs already include the mirror minus.
///     The scalar arm adds every windowed short sample into a zeroed buffer;
///     because `0 + x` turns a negative zero product into positive zero,
///     this kernel adds the same zero before storing so the sign bits match exactly.
///     The tests `hybrid_matches_reference_bitwise` and `hybrid_matches_reference_hostile` pin that.
///
/// # Safety
///     The caller must have checked that the CPU supports AVX before calling this function.
///     All loads and stores are inside the fixed-size arrays:
///     table rows are 8 floats,
///     and `lines`,
///     `overlap` and `out` are 18 floats,
///     read and written 8 at offsets 0 and 6,
///     then 4 at offset 12 and 2 at offset 16.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortSubbandAvx(
///   lines: Float32Array, t: Kernels, overlap: Float32Array, out: Float32Array, odd: boolean,
/// ): void {
///   const zero = vec8(0);
///   // ...three 12-point windowed transforms, overlapped by 6 samples...
/// }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
pub(super) unsafe fn short_subband_avx(
    lines: &[f32; 18],
    t: &Kernels,
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    /// What:
    ///     `use std::arch::x86_64::*;` imports the x86-64 intrinsic functions and types,
    ///     including `_mm256_setzero_ps`,
    ///     `_mm256_loadu_ps`,
    ///     `_mm256_permutevar_ps`,
    ///     `_mm256_add_ps`,
    ///     `_mm256_mul_ps`,
    ///     `_mm256_storeu_ps`,
    ///     and their 128-bit and scalar helpers.
    ///     Its siblings are the x86-64 AVX2 module and the AArch64 or wasm intrinsic modules;
    ///     this file compiles only on x86-64.
    /// Why:
    ///     The short kernel is written in explicit AVX operations so the order of multiplies and
    ///     additions matches the scalar arm and can be tested bit for bit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in, using an x86-64 AVX SIMD library that maps to these intrinsics.
    /// ```
    use std::arch::x86_64::*;
    // What:
    //     The `unsafe { ... }` block below contains the raw pointer loads and stores and the AVX
    //     intrinsics.
    //     The comment above it records the SAFETY contract: AVX is present and every load or store
    //     stays inside the fixed arrays.
    // Why:
    //     This one block covers the whole kernel body so every raw pointer offset is next to the
    //     lengths that justify it.
    //
    // SAFETY: AVX per this fn's contract. The tables' rows are 8 floats; `overlap` and
    // `out` are 18, and are read and written 8 at 0 and 6, then 4 at 12 and 2 at 16.
    // In TS you'd write (pseudocode):
    // ```ts
    // // All following vector and pointer operations are in this unsafe block.
    // ```
    unsafe {
        // What:
        //     `let zero = _mm256_setzero_ps();` makes one all-zero 8-lane vector used as the
        //     starting accumulator and as the additive identity later.
        // Why:
        //     Starting every sum from positive zero and adding zero to stored values reproduces the
        //     scalar arm's zero sign,
        //     and reusing one zero vector saves a load.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const zero = vec8(0);
        // ```
        let zero = _mm256_setzero_ps();
        // What:
        //     `let [w0_row, w1_row] = &t.win_short_t;` destructures a borrowed two-element array of
        //     8-float rows into two borrowed row references.
        //     `w0_row` is the first row with the mirrored minus signs in lanes 3..5,
        //     and `w1_row` is the second row with window samples 6..11.
        // Why:
        //     The destructuring names the two window halves so the loads below can use them without
        //     indexing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [w0Row, w1Row] = t.winShortT;
        // ```
        let [w0_row, w1_row] = &t.win_short_t;
        // What:
        //     `let (w0, w1) = (...)` loads `w0_row` and `w1_row` into two 8-lane vectors:
        //     `_mm256_loadu_ps(w0_row.as_ptr())` reads the first row's 8 floats,
        //     and the same on `w1_row.as_ptr()` reads the second row;
        //     the tuple groups both loads into `(w0, w1)`.
        //     `.as_ptr()` borrows the row as a raw pointer for the load,
        //     which is safe because the row is exactly 8 floats and `unsafe` already promises AVX.
        // Why:
        //     These two vectors are the only window values the three windows need,
        //     so loading them once outside the loop saves six repeated loads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const w0 = load8(w0Row);
        // const w1 = load8(w1Row);
        // ```
        let (w0, w1) = (
            _mm256_loadu_ps(w0_row.as_ptr()),
            _mm256_loadu_ps(w1_row.as_ptr()),
        );
        // What:
        //     `let mirror = _mm256_setr_epi32(0, 1, 2, 2, 1, 0, 0, 0);` builds an 8-lane integer
        //     index vector.
        //     `_mm256_setr_epi32` takes the lane values in order from first to last;
        //     the index pattern `[0, 1, 2, 2, 1, 0, 0, 0]` describes how one four-lane half of a
        //     transform is expanded into its eight windowed outputs:
        //     lanes 0, 1, 2 repeat the three computed sums and lanes 3, 4, 5 read them in reverse
        //     order.
        //     The last two indices are unreachable padding.
        // Why:
        //     The transform's first three sums `acc0, acc1, acc2` produce windowed outputs
        //     `y0, y1, y2` and their mirrors `y3, y4, y5` with a minus;
        //     one permutation builds both halves at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mirror = [0, 1, 2, 2, 1, 0, 0, 0];
        // ```
        let mirror = _mm256_setr_epi32(0, 1, 2, 2, 1, 0, 0, 0);
        // What:
        //     `let mut halves = [[zero; 2]; 3];` creates a three-element array,
        //     one element per short transform,
        //     each holding two 8-lane vectors:
        //     the windowed first six samples and the windowed second six samples.
        //     The initial value repeats `[zero, zero]` three times with `[zero; 2]` and `[..; 3]`;
        //     the copies are vector values, not references.
        // Why:
        //     The kernel needs all three transforms' results before it can add their 6-sample
        //     overlaps.
        //     Keeping the twelve windowed outputs of each transform in this array avoids writing any
        //     intermediate time samples to memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const halves: [Vec8, Vec8][] = [[zero, zero], [zero, zero], [zero, zero]];
        // ```
        let mut halves = [[zero; 2]; 3];
        // What:
        //     `for (w, half) in halves.iter_mut().enumerate()` walks the three short transform
        //     slots,
        //     with `w` their index `0, 1, 2` and `half` a mutable reference to the pair of vectors to
        //     fill.
        //     `let mut acc = zero;` copies the all-zero vector into a mutable accumulator for this
        //     transform.
        // Why:
        //     Transform `w` reads frequency lines `w, w + 3, w + 6, w + 9, w + 12, w + 15`;
        //     the accumulator sums those six line contributions in scalar order before windowing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let w = 0; w < 3; w++) {
        //   let acc = zero;
        // ```
        for (w, half) in halves.iter_mut().enumerate() {
            // What:
            //     `let mut acc = zero;` starts this transform's six-line sum at positive zero.
            // Why:
            //     Every short line multiplies into one of the three stored cosine results,
            //     and starting from positive zero reproduces the scalar `acc = 0f32` sign for a zero
            //     result.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   let acc = zero;
            // ```
            let mut acc = zero;
            // What:
            //     `for (k, row) in t.cos12_t.iter().enumerate()` walks the six rows of the transposed
            //     short cosine table with frequency index `k = 0..5`.
            // Why:
            //     Row `k` holds the eight lane values for output indices `[0, 1, 2, 2, 6, 7, 8, 8]`,
            //     so one load per frequency line feeds all parts of the transform.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   for (let k = 0; k < 6; k++) {
            //     const row = t.cos12T[k];
            // ```
            for (k, row) in t.cos12_t.iter().enumerate() {
                // What:
                //     `let x = _mm256_set1_ps(lines[w + 3 * k]);` broadcasts frequency line
                //     `w + 3 * k` into all eight lanes of `x`.
                //     `_mm256_loadu_ps(row.as_ptr())` loads the row's eight cosine values;
                //     `_mm256_mul_ps(x, ...)` multiplies lane by lane,
                //     and `_mm256_add_ps(acc, ...)` adds into the transform's accumulator.
                //     The scalar `x * c` order is preserved because AVX multiply is commutative and
                //     exact for floats,
                //     and the separate multiply then add rounds exactly as scalar Rust does.
                // Why:
                //     This is the 6-term dot product of one short frequency line set,
                //     producing the three sums needed for outputs 0..2 and the three sums needed for
                //     outputs 6..8 in the same register.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     const x = splat8(lines[w + 3 * k]);
                //     acc = add8(acc, mul8(x, load8(row)));
                //   }
                // ```
                let x = _mm256_set1_ps(lines[w + 3 * k]);
                acc = _mm256_add_ps(acc, _mm256_mul_ps(x, _mm256_loadu_ps(row.as_ptr())));
            }
            // What:
            //     `let first = _mm256_permutevar_ps(_mm256_permute2f128_ps(acc, acc, 0x00), mirror);`
            //     duplicates the low four lanes of `acc` into both 128-bit halves and reorders them
            //     by `mirror`, giving the eight lane values needed for the first six windowed
            //     outputs.
            //     `_mm256_permute2f128_ps(acc, acc, 0x00)` selects the low 128 bits twice,
            //     and `_mm256_permutevar_ps(..., mirror)` shuffles within each 128-bit half by the
            //     index vector.
            //     `let second = ... 0x11 ...` does the same with the high four lanes,
            //     which hold the three sums for outputs 6..8.
            // Why:
            //     The short transform's first three outputs mirror to outputs 3..5 with a minus,
            //     and outputs 6..8 mirror to outputs 9..11 with the same sign;
            //     these two permutations arrange the sums in the lane order the window rows expect.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   const first = permute(duplicateLow(acc), mirror);
            //   const second = permute(duplicateHigh(acc), mirror);
            // ```
            let first = _mm256_permutevar_ps(_mm256_permute2f128_ps(acc, acc, 0x00), mirror);
            let second = _mm256_permutevar_ps(_mm256_permute2f128_ps(acc, acc, 0x11), mirror);
            // What:
            //     `*half = [_mm256_mul_ps(first, w0), _mm256_mul_ps(second, w1)];` multiplies the
            //     first six outputs by `w0` (whose lane 3..5 negations supply the mirror minus) and
            //     the second six by `w1`,
            //     then stores the pair into this transform's slot in `halves`.
            // Why:
            //     These are the 12 windowed samples of one short transform,
            //     ready to be overlapped with the neighboring transforms.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   half = [mul8(first, w0), mul8(second, w1)];
            // }
            // ```
            *half = [_mm256_mul_ps(first, w0), _mm256_mul_ps(second, w1)];
        }
        // What:
        //     `let [[a0, a1], [b0, b1], [c0, c1]] = halves;` destructures the three windowed
        //     transform results into six named vectors:
        //     `a0` and `a1` are window 0's first and second six samples,
        //     `b0` and `b1` window 1's,
        //     and `c0` and `c1` window 2's.
        // Why:
        //     Naming each half makes the overlap sums below readable:
        //     samples 6..12 are `a0`,
        //     samples 12..18 are `a1 + b0`,
        //     samples 18..24 are `b1 + c0`,
        //     and samples 24..30 are `c1`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [[a0, a1], [b0, b1], [c0, c1]] = halves;
        // ```
        let [[a0, a1], [b0, b1], [c0, c1]] = halves;
        // What:
        //     `let s6 = _mm256_add_ps(zero, a0);` adds positive zero to the first six samples of
        //     window 0,
        //     `s12 = zero + a1 + b0` forms the overlap sum for samples 12..18,
        //     `s18 = zero + b1 + c0` forms samples 18..24,
        //     and `s24 = zero + c1` forms samples 24..30.
        //     Each sum is in the scalar arm's addition order:
        //     the zeroed sample buffer plus the first window's contribution then the next window's.
        // Why:
        //     The three short windows overlap by 6 samples,
        //     so these four vectors hold the entire nonzero portion of the 36-sample `samp` buffer:
        //     samples 0..6 and 30..36 stay zero.
        //     The leading `zero` additions are load-bearing for the sign of a `-0.0` result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s6 = add8(zero, a0);
        // const s12 = add8(add8(zero, a1), b0);
        // const s18 = add8(add8(zero, b1), c0);
        // const s24 = add8(zero, c1);
        // ```
        let s6 = _mm256_add_ps(zero, a0);
        let s12 = _mm256_add_ps(_mm256_add_ps(zero, a1), b0);
        let s18 = _mm256_add_ps(_mm256_add_ps(zero, b1), c0);
        let s24 = _mm256_add_ps(zero, c1);
        // What:
        //     `let flip = if odd { ... } else { zero };` chooses the sign mask for frequency
        //     inversion:
        //     for an odd subband it builds the vector `[0, -0, 0, -0, 0, -0, 0, -0]`,
        //     whose negative-zero lanes flip the sign bit of odd lanes when XORed;
        //     for an even subband it uses `zero`,
        //     which leaves every lane unchanged.
        //     `if ... else ...` in a `let` is an expression returning one of the two vectors.
        // Why:
        //     Every odd subband negates its odd-indexed time samples after overlap-add,
        //     and XOR with `-0.0` is the exact sign-bit negation the scalar code performs with unary
        //     minus.
        //     The lanes in this 8-wide vector line up with the 8-wide store positions,
        //     which start at even sample indices 0 and 6,
        //     so lanes 1, 3, 5, 7 are the odd samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const flip = odd ? [0, -0, 0, -0, 0, -0, 0, -0] : zero;
        // ```
        let flip = if odd {
            _mm256_setr_ps(0.0, -0.0, 0.0, -0.0, 0.0, -0.0, 0.0, -0.0)
        } else {
            zero
        };
        // What:
        //     `let ov = overlap.as_mut_ptr();` and `let o = out.as_mut_ptr();` take raw mutable
        //     pointers to the start of the 18-float overlap and output arrays.
        //     In the next lines:
        //     `o0 = zero + loadu(ov)` reads overlap samples 0..7 and adds zero;
        //     `o6 = s6 + loadu(ov.add(6))` adds overlap samples 6..13 to `s6`;
        //     `o12 = low128(s12) + loadu(ov.add(12))` adds the low four lanes of `s12` to overlap
        //     samples 12..15;
        //     `last = load_sd(ov.add(16))` loads the final two overlap samples 16 and 17 into a
        //     128-bit register padded with zeros;
        //     `o16 = high128(s12) + last` adds the high four lanes of `s12` (only its first two are
        //     meaningful) to overlap samples 16..17.
        // Why:
        //     The first 18 output samples are `samp[0..18] + overlap[0..18]`,
        //     and the overlapping vector windows cover `0..8`,
        //     `6..14`,
        //     `12..16`,
        //     and `16..18`;
        //     later stores overwrite the spare lanes of earlier ones.
        //     Adding zero to `o0` reproduces the scalar `samp[0..6] + overlap` where `samp` is zero.
        //
        // SAFETY: the loads and stores stay inside the 18-float arrays at the offsets stated in
        // the function contract.
        // In TS you'd write (pseudocode):
        // ```ts
        // const ov = overlap;
        // const o0 = add8(zero, load8(ov, 0));
        // const o6 = add8(s6, load8(ov, 6));
        // const o12 = add4(low4(s12), load4(ov, 12));
        // const o16 = add4(high4(s12), load2(ov, 16));
        // ```
        let ov = overlap.as_mut_ptr();
        let o0 = _mm256_add_ps(zero, _mm256_loadu_ps(ov));
        let o6 = _mm256_add_ps(s6, _mm256_loadu_ps(ov.add(6)));
        let o12 = _mm_add_ps(_mm256_castps256_ps128(s12), _mm_loadu_ps(ov.add(12)));
        let last = _mm_castpd_ps(_mm_load_sd(ov.add(16).cast()));
        let o16 = _mm_add_ps(_mm256_extractf128_ps(s12, 1), last);
        // What:
        //     `let o = out.as_mut_ptr();` takes the output pointer,
        //     and `let half = _mm256_castps256_ps128(flip);` takes the low four lanes of `flip`
        //     for the two 4-lane or 2-lane stores.
        //     The four stores below write:
        //     lanes 0..8 (with the spare lanes 6..8 overwritten next),
        //     lanes 6..14 (spare lanes 12..14 overwritten next),
        //     lanes 12..16,
        //     and lanes 16..18;
        //     each outgoing value is XORed with the odd-sample mask first.
        // Why:
        //     The overlapping stores cover all 18 output samples with the frequency inversion
        //     applied at each sample's final position,
        //     and the spare lanes are harmless because the next store overwrites them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const o = out;
        // const half = low4(flip);
        // store8(o, 0, xor8(o0, flip));
        // store8(o, 6, xor8(o6, flip));
        // store4(o, 12, xor4(o12, half));
        // store2(o, 16, xor2(o16, half));
        // ```
        let o = out.as_mut_ptr();
        let half = _mm256_castps256_ps128(flip);
        _mm256_storeu_ps(o, _mm256_xor_ps(o0, flip));
        _mm256_storeu_ps(o.add(6), _mm256_xor_ps(o6, flip));
        _mm_storeu_ps(o.add(12), _mm_xor_ps(o12, half));
        _mm_store_sd(o.add(16).cast(), _mm_castps_pd(_mm_xor_ps(o16, half)));
        // What:
        //     The last four stores write the new 18-sample overlap for the next granule:
        //     `ov[0..8]` gets `s18` (samples 18..24 of the short window sum),
        //     `ov[6..14]` gets `s24` (samples 24..30, with spare lanes overwritten next),
        //     `ov[12..16]` gets four zeros,
        //     and `ov[16..18]` gets two zeros.
        //     The stores cover indices 0..6 from `s18`,
        //     6..12 from `s24`,
        //     and 12..18 with zeros,
        //     so the next granule's first half adds the 18-sample tail `samp[18..36]`.
        // Why:
        //     Only the second 18 samples of the 36-sample short window sum become the next overlap;
        //     the first 18 were just output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // store8(ov, 0, s18);
        // store8(ov, 6, s24);
        // store4(ov, 12, vec4(0));
        // store2(ov, 16, vec2(0));
        // ```
        _mm256_storeu_ps(ov, s18);
        _mm256_storeu_ps(ov.add(6), s24);
        _mm_storeu_ps(ov.add(12), _mm_setzero_ps());
        _mm_store_sd(ov.add(16).cast(), _mm_setzero_pd());
    }
}
